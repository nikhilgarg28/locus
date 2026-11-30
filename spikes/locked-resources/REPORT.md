# I16: mutex-protected resources

Prepared 29 November 2026. Base: `b257a54` on `codex/cell-wrapper-spike`.

## Result

The tested protocol works with ordinary Rust Mutex, existing resource
validation, and a payload whose own invariant is restored by `edit!`. It needs
no additional invariant-opening construct. This supports starting I16 with
packaged state. It does **not** establish a verified concurrent resource core,
blanket Send/Sync for permissions, or arbitrary shared invariants.

The experiment includes real threads and failure paths, alongside actual
[Locus candidate programs](../../studies/locked-resources/PROGRAMS.md). Rust
tests passed; the Locus programs have not been compiled or proved.

## The program

A grow-only buffer holds an authoritative length inside `Mutex<BufferState<T>>`.
An external client holds a lower-bound fragment. The protected invariant says
that authority describes the actual buffer length. After locking, validating
the live authority against the client's live fragment justifies a bound for
reading the buffer. Possession of the fragment alone grants no memory access.

Append updates the buffer and authority in one protected edit, then issues a
fragment. The Locus workload spells this as a frame-preserving update followed
by split. The Rust mirror stores descriptions and checks their relationship;
it is not the implementation of the resource primitive.

The algebra is `Defined { exact: Option<Nat>, lower: Nat }` plus one absorbing
Conflict. Joining two authorities conflicts. Lower bounds combine by maximum;
an authoritative piece is valid when its lower component is at most its exact
length. Empty is the zero lower bound. This preserves the unit law even for an
authority combined with a fragment. Resource laws and update proofs remain open
over the unbounded logical domain.

## Findings

### 1. Mutex sharing needs Send on the protected state, not Sync

`Arc<Mutex<BufferState<Cell<u32>>>>` works: the payload can move between
threads, while the lock serializes access to the Cell. Directly sharing the
state or the guard's Cell across threads is rejected. Rc payloads are rejected,
and std MutexGuard remains non-Send.

The experiment's zero-sized `MemoryPermit<T>` retains `PhantomData<T>` ownership
constraints: Send requires T: Send; Sync requires T: Sync. This is a concrete
ownership-shaped encoding, not the rule for every `Perm<R>`. A physical capability
must retain the restrictions of the access it grants even when its logical
description is erased. A counter fragment with no payload access is a different
case from an owning memory permission or thread-affine IO authority.

The declaration and base methods impose no snapshot or model bound. A scoped
thread also accepts a buffer containing a closure borrowing non-static data.
That establishes a Rust encoding possibility, not Locus observation support
for that closure.

### 2. External fragments do not all need joint mutation under the lock

Authority can grow while existing fragments remain valid. A client can weaken
its own lower bound without the lock. In contrast, shrinking authority can
invalidate an unseen fragment, even while the mutex is held. Exclusive access
to the protected object does not waive resource frame preservation.

Shared validation must keep the compatibility-or-sameness disjunction: passing
one exclusive authority twice cannot prove the two descriptions join validly.
In the intended authority/fragment call, their distinct descriptions eliminate
the sameness branch and validity yields the bound.

Frozen facts remain true after unlocking. What is lost is their automatic
identification with the current state. A retained fragment constrains a future
live matching authority; it does not keep the buffer alive or permit reading
after its destruction. The test allows a fragment to outlive its owner and
still weaken itself, with no memory access API available.

A generic mutex also permits replacing its entire payload. Another thread can
install a new valid BufferState with the same length but a different resource
instance. The replacement test rejects the old fragment with WrongInstance.
An API promising persistent arena identity across acquisitions must encapsulate
the mutex and prevent replacement, or require fresh same-instance evidence.
The append-only methods alone do not establish that stronger promise.

### 3. Poison is not the invariant mechanism

A panic after a completed edit poisons the mutex, and recovery observes valid
state. A panic in argument evaluation occurs before the edit boundary and also
leaves valid state. A panic caught while a guard stays live need not poison the
mutex at all. The negative control demonstrates that ordinary Rust can recover
a poisoned tuple whose cross-field relation was broken.

The proposed certified guarantee instead depends on every mutation respecting
the payload invariant. An escaping unwind inside the edit aborts before that
incomplete payload can become observable. The subprocess deliberately breaks
the materialized invariant, panics, and confirms SIGABRT rather than catch-and-
recover. That is evidence for one hand-lowered boundary, not a complete test of
the compiler's edit elaboration or all cleanup orderings.

### 4. Forgetting a guard does not make the state inaccessible by every route

After forget, `try_lock` reports WouldBlock. Exclusive access to the Mutex still
supports `get_mut`, and consuming it supports `into_inner`; these do not acquire
the lock. The test exercises both. Safety cannot rest on an assumption that a
forgotten guard makes an invalid payload permanently unreachable.

This experiment avoids testing deadlock by indefinitely blocking. Reentrant
`try_lock` is used instead. It proves no liveness, fairness or eventual release.

### 5. Condvar wait is a release and a fresh acquisition

The incoming guard is consumed. Existing payload reborrows must end before
waiting. Another thread can update the state while the waiter has released it,
so reacquisition supplies current valid state rather than equality with the old
snapshot. The predicate must be checked again.

A handshake test deliberately notifies once while ready is false and again
after making it true. It observes at least two returns from wait. This is a
false-predicate notification test, not an induced OS-spurious-wakeup experiment.
A second test checks poison on reacquisition: the error carries a guard over
valid state after the other thread completed its edit and panicked.

No condition-variable signal itself proves the predicate, transfers an element
observation, or promises termination. Association with the appropriate mutex
and mutex memory visibility remain explicit library obligations.

## What ran

| Check | Observed result |
|---|---|
| Rust debug and release | 24 tests passed in each: 19 protocol tests, 5 finite-algebra tests |
| Compile boundary probes | 10 expected rejections, 2 accepted programs compiled and ran |
| Protected edit subprocess | SIGABRT; recovery marker absent |
| Default Miri | All 24 tests passed |
| Tree Borrows, seed 17 | All 24 tests passed |
| Rust formatting and warning-free compilation | Passed |
| Future crate wiring | 7 layouts, 54 declared modules; paths only |
| Repository check and site | Passed: 178 rules, 791 examples; two existing coverage warnings |
| Locus programs | Not compiled; open proof and bridge obligations retained |

Stable Rust was 1.100.0 (`0ef1bc386`, 2026-11-09). Miri used
1.102.0-nightly (`739adecd4`, 2026-11-24). Full commands, outcomes and diagnostics
are in [validation/results.json](validation/results.json), the two Miri JSON
records, and adjacent logs. Both Miri runs cover the normal test suite; they do
not execute the abort subprocess. They sample executions and do not exhaust
concurrent schedules or prove resource adequacy.

The finite algebra includes 31 descriptions and tests all 29,791 associativity
triples, plus unit, commutativity, validity projection and sampled-frame updates.
It also checks a concrete frame forbidding shrink. These checks are not kernel
proofs of quantified resource laws over Nat.

Compile rejections cover Rc transfer, Cell sharing without the mutex, guard
transfer, using a moved wait guard, waiting with a live reborrow, fragment
construction and cloning. The two positive probes exercise Send-but-not-Sync
state under a mutex and short-lived payload data.

A fresh adversarial review independently reran all 24 debug tests. It prompted
the whole-state replacement test, an explicit instance-preservation postcondition
on append, and tightening the candidate source's proof-dependent export boundary.
No remaining blocker was reported. Clippy is not installed on the selected
stable toolchain; warning-free `cargo check --all-targets` ran instead.

## Representation and remaining work

There is no unsafe code in this crate. Native Vec and Mutex provide the actual
allocation and locking; this is not a permissioned raw-pointer implementation.
Only MemoryPermit is zero-sized. Authority and Fragment retain an Arc identity
and integer description at runtime for instrumentation. This does not measure
or establish end-to-end erasure or overhead. The edit mirror also asserts its
invariant at runtime; actual Locus proofs would be erased.

Arc identity distinguishes live instances in the experiment. It does not prove
the resource core's freshness over all past creations. The mirror checks
same-instance preconditions dynamically; the Locus source instead supplies an
explicit proof. Proof-dependent Rust exports must still prevent invalid calls.

Before claiming verified library support:

1. Check the algebra and the payload proof in the kernel; complete Buffer's
   base shape and optional typed-content contracts. Index facts alone do not
   prove element contents.
2. Specify and justify lock acquisition/release, guards, poison, Condvar and
   exclusive recovery, including their observations and all supported failure
   paths. No mutable global observation oracle is introduced.
3. Prove the mapping of physical authority and generic holdings across threads,
   with explicit Send/Sync conditions and memory visibility. Mutual exclusion
   makes critical sections sequential; it does not eliminate this proof.
4. Complete conditional evidence, edit lowering and proof-dependent exports;
   provide closure/spawn/join contracts for the threaded Locus workload.

I recommend the packaged-state approach as I16's first architecture. Keep the
general lock-invariant and finer-grained concurrency mechanisms deferred until
a concrete program needs them. The [issue](../../issues/shared-lock-invariants.md)
remains open for review of this result and the threading boundary. RFC 0009
remains proposed, TRUST.md is unchanged, and this experiment does not activate
the concurrency work VISION currently calls later.
