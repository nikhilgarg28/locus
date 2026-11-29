# Destructor cleanup and in-place permissions: spike report

Prepared 2026-11-29. First-round baseline `9e32a8d`, RFC 0009 on PR 30.

This is the first-round record at `f7bf5ed`. The [shape/content follow-up](SHAPE-CONTENT.md)
updates the candidate interfaces, test counts and one-word owner layout.

## Judgment

The combined destruction architecture works in the exercised Rust encoding.
It drops elements in place, continues element cleanup after one panic, and frees
the allocation before the unwind leaves the primitive. It handles zero-sized
values, empty allocations and capacity different from length. In-place ZST
operations also fit Rust's ownership machinery.

That supports continuing with the proposed physical primitive and terminal
checking context. It does **not** settle the language rule: a substantial generic
Drop gate remains. Destruction must work without a Snapshot bound on the runtime
container, and conditional evidence cannot discharge native resource obligations.
The recommended next step is to separate base allocation/initialization
contracts from Snapshot-dependent content certificates.

No Locus source was compiled or kernel-checked. The core authority theorem,
physical correspondence, exceptional verification semantics and consuming
`dismantle` construct remain unimplemented. Passing Miri checks the executed
Rust paths, not those theorems.

## What was built

| Part | Implementation | What its evidence means |
|---|---|---|
| Combined destruction | Private Rust `destroy_in_place`, slice drop glue, prefix-finished and allocation-release guards | Real cleanup/deallocation behavior on executed paths |
| Allocation descriptor | Runtime pointer and capacity, plus PhantomData<T> | Deallocation uses allocation capacity; ownership retains T's lifetime/drop-check obligations |
| Owners | Box-like Owned<T> and fixed-capacity vector-like Buffer<T> | Safe Rust wrappers exercising normal, consuming and pinned use |
| Partial operations | drop_at, drop_prefix_at, free_in_place; Rust clear/drop_last/pop | Runtime behavior only; Locus nonterminal invariant/unwind policy remains separate |
| In-place permissions | Non-Copy ZST stubs for update/split/join/abandon | Ownership/type shape, not valid resource transitions |
| Resource model | Finite counting algebra and cleanup traces | Checks of the modeled transitions, not a generic proof |
| ArenaState | Rust diagnostic mirror plus Locus helper source | Grouping compiles and restores the audited relation; I01's guard is still necessary |
| Terminal context | Hand-authored abstract IR and 18 candidate Locus fixtures | The intended transfer rules, not source elaboration or proof checking |

[PROGRAMS.md](PROGRAMS.md) contains all annotated Locus modules and candidate
fixtures. [REVIEW_PACKET.md](REVIEW_PACKET.md) additionally includes the Rust
implementation. `locus/Cargo.toml` preserves a future crate layout; it is marked
candidate-unchecked and is not fed to Cargo's Rust compiler.

## Results

| Check | Result |
|---|---|
| Rust unit tests, debug | 25 passed |
| Rust unit tests, release | 25 passed |
| Miri, default | 25 passed |
| Miri, explicit Tree Borrows | 25 passed |
| Rust compile fixtures | 15/15 expected outcomes: 3 accept, 12 reject |
| Subprocess probes | 4/4 expected outcomes |
| Finite in-place transition checks | 667 assertions |
| Finite cleanup traces | 364: 6 normal, 15 exiting unwind, 82 abort, 261 divergence outcomes |
| Candidate terminal-phase IR | 18 cases: 5 predicted accepts, 13 predicted rejects |
| Locus compilation / kernel proof checking | Not available; not performed |

Stable rustc: `1.100.0 (0ef1bc386 2026-11-09)`.
Nightly rustc: `1.102.0-nightly (739adecd4 2026-11-24)`.
Raw commands, logs and result JSON are in [validation](validation/).

Two routine first-run fixes were made before the final runs: an explicit type
annotation for Allocation<T>, and a nonzero-sized field in a nested-drop test
that initially expected a deallocation for an entirely zero-sized value.
These were implementation/test corrections, not changes to the proposed rules.

## 1. Element cleanup and allocation release both hold in the combined path

The bridge has two nested responsibilities:

1. Rust slice drop glue destroys the initialized prefix, in place. After a
   single destructor panic, it still drops the remaining elements.
2. A private release guard runs after that cleanup, on return or exiting unwind,
   and deallocates using the original allocation's capacity and alignment.

A separate prefix-finished guard records the proposed end of slot ownership.
Its audit event is not a runtime representation of a logical permission or a
proof of correspondence. No public operation is exposed that can free arbitrary
live pinned values. The allocation guard is justified by its private sequencing.

Tests cover a two-element owner, panic at the first/middle/last of three
address-sensitive elements, and a panicking element whose own field destructor
must run before deallocation. The checks distinguish element-drop events,
prefix completion, allocation release and binding-retirement audit events.

The negative control calls drop_prefix_at then free_in_place sequentially.
After a panic, all elements have been dropped but one allocation remains live.
The test harness then explicitly recovers that allocation; the broken sequence
itself does not. Recovery avoids an intentional leak in Miri and does not mask
which operation was missing.

The combined API should therefore be the whole-owner operation. Partial drop
and free primitives remain useful, but composing their normal-return contracts
does not establish unwind cleanup.

An empty token is also not a logical certificate of physical release: abandonment
can produce the same instance/piece snapshot without freeing anything. The target
interface therefore states retirement as the bridge's operational guarantee,
not as a pure `retired(descriptor_snapshot, empty_permission_snapshot)` predicate.
A logical receipt or world-indexed release fact would require a separate design.

## 2. Runtime layout and zero-sized cases matter

A pointer and erased permission do not supply the runtime capacity. The descriptor
retains it explicitly. A buffer of length 2 and capacity 64 deallocates with the
64-element layout, and an empty buffer with nonzero capacity still deallocates.

Zero-capacity and zero-sized allocations use aligned dangling pointers and make
no allocator call. Four zero-sized elements still run four destructors, including
when one panics. The over-aligned case uses the original alignment. Layout
overflow is rejected before allocation. Actual allocator exhaustion was not
injected; the null-allocation path is implemented but untested.

The runtime size checks find Perm is zero bytes and Buffer<u32> has three words.
Owned<u32> has two words in this probe because it reuses the descriptor's capacity
word even though its capacity is statically one. This is not a demonstration of
a one-word Box replacement or a performance benchmark.

## 3. Pinning survives; consuming extraction remains distinct

Owned and Buffer expose safe Pin-producing methods over their stable heap
storage. Address-sensitive !Unpin elements check their actual address in Drop;
normal and single-panic destruction pass. Safe extraction or mutable access to
those pinned pointees is rejected by rustc.

Owned::into_inner uses ManuallyDrop to suppress the owner's outer destructor,
reads out T exactly once and releases its allocation. The test observes no outer
Drop and one eventual element Drop. This is an executable encoding of consuming
dismantling, not a Locus implementation of the proposed construct. It does not
license moving fields out of a borrowed Drop owner or bypassing Pin.

No general pinned field-projection API, self-referential container protocol,
custom allocator, DST owner or asynchronous destructor is implemented here.

## 4. Aborts, divergence and argument boundaries

The subprocesses show:

- One element panic is caught only after all three element destructors run.
  Unit tests separately verify allocation release on that path.
- A second panic during cleanup terminates with SIGABRT. No normal-return or
  exiting-unwind guarantee is claimed for that aborted execution.
- A panic inside the grouped arena acquisition also terminates with SIGABRT,
  matching I01, rather than exposing its intermediate relation.
- A spinning destructor is killed by the harness after two seconds, with no
  later element or completed outcome observed. The timeout is not a proof of
  divergence.

Tests use the normal unwinding panic configuration. With panic=abort there is
no exiting unwind to which the exceptional cleanup guarantee applies; this
spike did not separately execute that build mode.

Token stubs contain no runtime work or user callbacks. Any adopted no-unwind
fact must be restricted to designated primitive bodies, excluding argument
computation. The combined physical primitive is NOT no-unwind: it propagates
an element panic after cleanup and retains user-destructor effects.

## 5. Terminal suspension needs a real flow-sensitive Locus check

Rust accepts a destructor that mutates a field and then calls a method on the
whole owner. Locus must add the proposed observation restriction itself.

The candidate trigger is granting destructive access, including an explicit or
implicit mutable field borrow. The phase follows resolved places and aliases.
After a control-flow join, terminal status wins if either incoming path may have
started cleanup. A loop backedge must feed that status into the next iteration.

The workload includes attempted snap!(self), model!(self), final!(self), current
type-invariant evidence, whole-owner calls, whole-owner aliases and closure
captures. It also covers the deliberate precision cost: even changing a cache
field unrelated to the proof starts cleanup under the proposed any-field rule.

Frozen entry proofs remain usable. New facts from cleanup operations and
snapshots of independently valid fields remain usable. The parent's suspension
does not suspend a nested field's invariant. A free while a slot may still be
initialized is a rejected candidate.

The Python interpreter checks these rules on manually supplied IR and links
that IR to each example. It does not establish that a real frontend will find
all aliases, captures, implicit drops, model captures or type-derived facts.
Those are explicit implementation and soundness obligations.

## 6. Arena grouping works, with the existing acquisition policy

The Locus client groups items and root in ArenaState, which has no proof field
relating those two members. Arena holds the relation as its own proof field.
One named acquisition lends the whole state to a helper whose pre/postconditions
state the relation. Inside, it pushes, updates the root and splits out a handle.
The caller establishes preservation immediately when that one call returns.

The Rust mirror stores exact length as explicit audit data and checks successful
restoration over 20 allocations. It is not the erased implementation of the
resource description. A negative control catches an unguarded helper panic
between push and root update and observes the broken relation; the guarded
subprocess aborts instead. The helper pattern does not relax I01 or settle the
unwind behavior of unrelated collection operations.

## 7. New gate: unconditional native Drop and conditional observations

The naive target declaration is rejected by Rust:

```rust
struct Owner<T>(T);
impl<T: Snapshot> Drop for Owner<T> { /* ... */ }
```

The extra bound is E0367. Moving certification to a separate conditional trait
while keeping runtime Drop unconditional compiles, but this is only a type
encoding test, not a complete answer.

The [native-validity decision](../../design/meta-results-and-refinement.md#conditional-evidence-and-native-validity)
requires resource preconditions to hold under the original native assumptions.
Conditional evidence cannot rescue them. The candidate memory signatures in
memory.lc currently require Snapshot to express their contents, so the candidate
Drop bodies remain blocked even after the simple trait encoding is repaired.

Recommended direction: allocation ownership, initialization state and destruction
must have a base contract available for every native T. Snapshot-dependent
certificates describe the stored values when observation is supported. That
keeps Snapshot bounds off ordinary containers and avoids asking for a model
merely to destroy a closure or foreign value.

[resource-native-drop-evidence](../../issues/resource-native-drop-evidence.md)
records the alternatives. This spike does not settle the source spelling,
conditional proof-field storage, base permission algebra, or its verification.

## Recommendations and remaining work

1. Keep the non-Copy ZST baseline and the proposed in-place API. Abandonment is a
   derived update to the unit; the finite model checks that property.
2. Use the combined destruction bridge with real allocation metadata. Keep its
   exceptional behavior separate from normal-return proof delivery.
3. Keep consuming dismantling separate from borrowed destructor cleanup.
4. Continue with terminal suspension as a candidate, with explicit alias,
   branch, loop and proof-dependency checks. Do not classify the Locus fixtures
   as compiler-confirmed acceptance/rejection.
5. Resolve unconditional native destruction versus conditional observations
   before claiming the owner library works for all Rust element types.
6. Mechanize resource/physical correspondence and implement the logical checks.
   Neither finite models, Rust compilation nor Miri closes those obligations.

No new rule, expectation change or active trust entry is made by this spike.
The existing destructor, physical-bridge and resource issues remain open.
