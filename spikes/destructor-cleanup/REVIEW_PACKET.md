# Shape/content follow-up: results and recommendation

Prepared 2026-11-29, extending the first destructor spike at `f7bf5ed` on PR 31.
The owner authorized the corrected split and its adversarial tests with “Go for
it.” This is an exploratory workload, not an accepted memory specification.

## Judgment

The shape/content separation works as a direction: base destruction does not
need Snapshot, and the tested native owner handles non-observable elements.
However, **the proposed generic global `stored<T>` plus write certificate is
inconsistent for higher-order logical contents**, even with fresh stamps,
Maybe-valued lookup and StableSnapshot. Do not designate it for every T.

A payload can hold a stable pure logical function `f: Version -> Nat`. Define
`diagonal(v)` to return 0 if stored<Payload>(v) is None, and otherwise return
`stored_payload.f(v) + 1`. The definition contains no syntactic recursion.
Write Payload{f:diagonal}. At the fresh returned version k, the content contract
then establishes:

```text
stored<Payload>(k) = Some(Payload{f:diagonal})
diagonal(k) = diagonal(k) + 1
```

Natural arithmetic gives False. This is not the early-final-value attack: no
mutable loan or early future stamp is used. The function was defined at every
Version. Nor does this require function extensionality. The bridge's generic
recording guarantee, not the user's function type, breaks the totality model.
See [the annotated counterexample](locus/content-cases/higher_order_diagonal.lc).

The new diagnostic model reproduces recursive evaluation if it accepts this
recording. That runtime mirror is impure and its RecursionError is not a kernel
proof; the immutable logical equations above are the soundness argument. Locus
elaboration and kernel checking of the complete source are not available.

This extension therefore supports the base API and the first-order u32 workload,
while **refuting the unrestricted generic content interpretation**. The source
keeps that interpretation clearly marked as the rejected candidate under test.
No accepted rule or trust entry is changed.

## Tested candidate API, in ordinary terms

| Layer | Description | Bound needed on element T |
|---|---|---|
| Base shape | Allocation generation/provenance/layout/type binding, initialized slots, access authority | None beyond the native sized-T interface |
| Slot label | Uninit or Init(version); fresh version on writes and completed mutable loans | None |
| Historical content | `stored<T>(version) -> Maybe<Snap<T>>` | StableSnapshot |
| Readiness | Each initialized stamp has Some(s) with T::valid(s) | StableSnapshot plus actual physical correspondence |
| Content observer | Decode the prefix's versions into Seq<Snap<T>> | Readiness and shape proofs |
| Model | An abstraction of the observation | Separate Model contract; not needed to destroy anything |

The allocation's pointer and layout remain runtime data. Versions, descriptions
and proofs erase. Allocation<T>'s designated capture observes its pointer and
metadata, never T, so an owner's shape can be captured without capturing its
elements. This is a proposed bridge capture recipe, not permission for users to
implement Snapshot. Its concrete lowering remains unimplemented.

In the first-order candidate, the owner stores no second contents sequence.
`elements` is computed from slot labels under a readiness proof. The sample conditional observer obtains that
proof from `certify_contents`, a proposed read-only certificate of the same
physical correspondence invariant. It can apply to an owner created through the
base interface. Its proof/runtime body erases; it does not walk memory at runtime.
Its justification still must be proved or explicitly designated with the bridge.

For that restricted workload this avoids conditional proof-field storage for the
minimal owner/observer. The generic higher-order counterexample prevents treating
this as a universal solution to the storage gate.
It does NOT solve every need for conditional storage elsewhere, nor construct a
total pure Model of arbitrary hypothetical owner snapshots. The latter cannot
call a runtime certifier or assume every fabricated Init(v) has contents.

The candidate ContentOps trait refines MemoryOps, certifying the same primitive
implementation. It adds postconditions without adding a resource precondition.
The concrete u32 round-trip client consumes those certificates. The Rust compile
fixture checks an unbounded owner plus a conditional observer; it is not a test
of Locus's refinement elaborator. Implementation-level certificate spelling and
generic refined loop annotations are still the existing gates.

## What the tests establish

| Check | Current result |
|---|---|
| Rust debug / release | 30 tests passed in each |
| Miri default / explicit Tree Borrows | 30 tests passed in each |
| Rust compile fixtures | 23 expected outcomes: 7 accept, 16 reject |
| Existing subprocess probes | 4 expected outcomes |
| Shape/content diagnostic scenarios | 6 passed |
| Bounded content histories | 2,401 traces, 4,770 successful transitions |
| Adversarial controls | 4, including the higher-order totality failure |
| Pending-term abstract IR | 6 expected outcomes: 3 permitted, 3 rejected |
| Prior terminal-phase abstract IR | 18 expected outcomes |
| Prior resource/cleanup finite models | 667 transition assertions; 364 traces |
| New target Locus fixtures | 9 annotated, not compiled |

The actual Rust tests construct a closure capturing a destructor-bearing value,
store it in Buffer, invoke it and destroy it. The captured value is dropped once
and the buffer allocation is released. An unbounded native helper is instantiated
with both a closure and u32. A foreign Mutex value and a zero-length buffer of an
empty enum are also destroyed without any observation trait bound.

The Rust Option<Empty> encoding compiles. A purported total function returning
Empty with no input evidence fails with E0004. Calling a content observer on an
unobserved closure fails with E0277. A Snapshot-bound Drop still fails E0367,
confirming why the base-contract split is necessary.

The content model checks actual value/record agreement after each modeled
successful write/take/mutable-loan transition and keeps every historical equation
unchanged. It models protected authority separately from client descriptions.
It rejects forged stamp changes, fabricated uninitialization, freeing live or
borrowed storage, cross-instance access and stale authority after address reuse.
A same-type mutable loan changes only its slot's version on completion; unrelated
versions remain fixed. The first interface suspends the WHOLE permission while
the loan lives, so it does not claim simultaneous disjoint loans are solved.

The model uses a runtime table for diagnostics. This is not proposed executable
Locus storage. Its type labels are diagnostic strings, not Rust TypeId; the proposed API must
not acquire a T:'static bound (a borrowed-element encoding also compiles).
It checks compatibility with the actual protected frame; it does
not prove frame preservation for every possible frame or enforce all Rust
aliasing/linearity rules. The existing Rust and algebra checks cover different
parts of that boundary; their conjunction is not a soundness theorem.

## Necessary conditions, insufficient for higher-order contents

### Optional contents, including empty and wrong types

A Version is not evidence that a T exists. `stored<T>` returns Maybe rather than
Snap<T>. Only a matched recorded value justifies Some(s); arbitrary or wrongly
typed stamps do not justify extraction. Decode's None branch must eliminate a
contradiction from an existence proof, never invent a default T snapshot.

The diagnostic model returns None for an already-issued stamp associated with
a different type, and it has no records producing an empty-type snapshot. These
are tests of one conservative interpretation; the public contracts need only
promise the established Some equations and their validity, not a complete
classification of every stamp.

### No early access to mutable-loan results

A replacement stamp occurs in the parent's final description, not as an ordinary
meta-result witness returned at acquisition. Applying `version` or `stored` does
not erase the pending-final dependency. It remains legal inside proofs and
illegal as independent logical data until completion. Reborrows delay completion;
parent current observations are unavailable while the original loan lives.

The abstract IR checks direct terms, helper/alias propagation, proof contexts,
completed current observations and old historical observations. It is manually
specified IR, not a parser/dataflow implementation for the .lc files.

An early stamp API could expose a ghost Nat's final value and let the program
assign that Nat to its predicted final value plus one. The negative control
checks nonexistence of a fixed point over a bounded range; the mathematical
contradiction is n = n+1 over Nat. It is not a kernel-checked proof here.

Restoration during unwinding or forgotten references is a logical loan-completion
obligation. It cannot depend on a Rust guard's destructor running. This extension
models explicit completion only; the prior destruction tests do not prove this
restoration rule for all Rust control flow.

### Protected authority and immutable historical interpretation

Client generic resource updates must be compatible with protected authoritative
state. They cannot replace the version for actual bytes 3 with a stamp recording
7, or clear a live slot to justify free. Generic create produces another instance;
it cannot attach a fresh abstract token to an existing allocation. Full resource
algebra construction and the correspondence proof remain open.

Freshness must cover creation history, including retirement; ordinary mint is
not sufficient. Old snapshots may survive freeing and address reuse without
resurrecting access. Abandonment can still leak memory, so token emptiness is not
a deallocation receipt.

A subtle additional constraint: `stored` is one immutable logical function.
An unissued version must NOT be known to map to None and later map to Some. The
model's `Unknown` is epistemic lack of an equation, NOT a third Maybe constructor.
Its growing table records established equations, not mutations to the logical
function. The trusted/mechanized interpretation must justify that all equations
can coexist and cannot reveal future content through existing observable names.
The test table alone does not construct that interpretation. In fact, the
higher-order diagonal proves that the unrestricted proposed interpretation
cannot satisfy all the claimed write certificates.

## One-word Owned and niche

Owned<T> now stores NonNull<T>, ownership PhantomData<T> and its ZST permission.
Capacity 1 is implicit; destruction builds a temporary descriptor for the existing
private bridge. On this target, Owned<u32>, Option<Owned<u32>>, Owned<Zst> and
Option<Owned<Zst>> are each one machine word. Buffer<u32> remains three words.

All earlier pinning/panic/consuming-extraction tests passed after this change.
An over-aligned single owner retains its original deallocation layout, and a
borrowed pointee cannot escape its source lifetime. These measurements apply to
sized T and the default allocator on the tested toolchain, not to DSTs, custom
allocators or a stable Rust ABI promise.

## Remaining gates and recommendation

Keep the unconditional base ownership/initialization/destruction layer. Keep
non-Copy ZST tokens and the tested combined cleanup path. **Do not adopt the
generic global historical lookup interface in this form.**

The best next direction is explicit frozen, typed content observations, with
shape available independently for all T. Their type dependencies must be visible
to normal positivity and termination checking. A logical function may close over
an earlier frozen observation, but there is no universal pure lookup into future
content. This may bring back conditional content storage/certificates; that is
preferable to hiding the problem in an inconsistent global accessor.

A universal opaque World argument alone is not a repair: a payload function can
be diagonal over World and Version together. Typed stamps with suitable dependency
restrictions are another candidate worth evaluating, not an established fix.
An interim first-order observation restriction could support u32-like content,
but must be specified precisely; StableSnapshot by itself does not express it.

Remaining work:

1. Choose a content representation that blocks the diagonal while supporting
   ordinary first-order elements and higher-order ghost values where possible.
2. Prove protected authority/physical correspondence, including type/lifetime
   indexing and generativity, for that representation.
3. Implement descriptor capture/lowering for all native T and registration of
   conditional certificates without rescuing native resource obligations.
4. Establish loan-end restoration through unwind, reborrows, reference replacement
   and forgotten handles, without exposing future data or relying on Drop guards.
5. Settle readiness/public Model signatures and conditional storage as needed,
   then elaborate and kernel-check the Locus workloads.

No normative rules, decided litmus outcomes or active trust entries change.
The issue records stay open. The higher-order counterexample is the most important
new finding; the successful finite first-order tests do not override it.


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


# Target Locus programs and candidate fixtures

These are annotated, unchecked design workloads. They are not rustc inputs.

## locus/cases/alias_access_starts_cleanup.lc

```locus
// Candidate: reject
// Independent fixture. Candidate outcome only: no Locus compiler exists.
#[derive(Logical)]
struct PairView { left:Nat, right:Nat }
struct Pair { left:u32, right:u32, sum:@(left+right === 100) }
impl Model for Pair {
    type Model=PairView;
    logic fn model(s:Snap<Self>)->PairView {
        PairView{left:s.left.as_nat(),right:s.right.as_nat()}
    }
}
impl Pair { fn observe(&self)->u32 { self.left } }
impl Drop for Pair { fn drop(&mut self) {
    let p=&mut self.left; *p=0; self.observe(); // terminal starts when &mut is granted, not only at the write through p
} }
```

## locus/cases/branch_join.lc

```locus
// Candidate: reject
// Independent fixture. Candidate outcome only: no Locus compiler exists.
#[derive(Logical)]
struct PairView { left:Nat, right:Nat }
struct Pair { left:u32, right:u32, sum:@(left+right === 100) }
impl Model for Pair {
    type Model=PairView;
    logic fn model(s:Snap<Self>)->PairView {
        PairView{left:s.left.as_nat(),right:s.right.as_nat()}
    }
}
impl Pair { fn observe(&self)->u32 { self.left } }
impl Drop for Pair { fn drop(&mut self) {
    if self.left>0 {self.left=0;} self.observe(); // one incoming path is terminal
} }
```

## locus/cases/captured_reference.lc

```locus
// Candidate: reject
// Independent fixture. Candidate outcome only: no Locus compiler exists.
#[derive(Logical)]
struct PairView { left:Nat, right:Nat }
struct Pair { left:u32, right:u32, sum:@(left+right === 100) }
impl Model for Pair {
    type Model=PairView;
    logic fn model(s:Snap<Self>)->PairView {
        PairView{left:s.left.as_nat(),right:s.right.as_nat()}
    }
}
impl Pair { fn observe(&self)->u32 { self.left } }
impl Drop for Pair {fn drop(&mut self){self.left=0; let callback=||self.observe(); callback(); // whole-owner capture is forbidden after terminal entry
}}
```

## locus/cases/entry_fact_after_cleanup.lc

```locus
// Candidate: accept
// Independent fixture. Candidate outcome only: no Locus compiler exists.
#[derive(Logical)]
struct PairView { left:Nat, right:Nat }
struct Pair { left:u32, right:u32, sum:@(left+right === 100) }
impl Model for Pair {
    type Model=PairView;
    logic fn model(s:Snap<Self>)->PairView {
        PairView{left:s.left.as_nat(),right:s.right.as_nat()}
    }
}
impl Pair { fn observe(&self)->u32 { self.left } }
impl Drop for Pair { fn drop(&mut self) {
    let old=snap!(self); let entry=self.sum; self.left=0; let saved:@(old.left.as_nat()+old.right.as_nat() === 100)=entry;
} }
```

## locus/cases/final_parent_after_cleanup.lc

```locus
// Candidate: reject
// Independent fixture. Candidate outcome only: no Locus compiler exists.
#[derive(Logical)]
struct PairView { left:Nat, right:Nat }
struct Pair { left:u32, right:u32, sum:@(left+right === 100) }
impl Model for Pair {
    type Model=PairView;
    logic fn model(s:Snap<Self>)->PairView {
        PairView{left:s.left.as_nat(),right:s.right.as_nat()}
    }
}
impl Pair { fn observe(&self)->u32 { self.left } }
impl Drop for Pair { fn drop(&mut self) {
    self.left=0; let bad:@(final!(self).left+final!(self).right === 100)=_; // final parent is not a valid whole-owner observation
} }
```

## locus/cases/free_initialized.lc

```locus
// Candidate: reject. No proof that initialized storage is empty.
use crate::core::*;
use crate::memory::*;
struct Bad {
    allocation:Allocation<u32>, permission:Perm<Heap>,
    owns:@whole(snap!(allocation),snap!(permission)),
    initialized:@prefix(snap!(permission),1),
}
impl Drop for Bad { fn drop(&mut self) {
    let owns=self.owns;
    free_in_place(&self.allocation,&mut self.permission,owns,_);
    // The missing all_empty proof cannot follow from an initialized prefix of 1.
} }
```

## locus/cases/loop_backedge.lc

```locus
// Candidate: reject
// Independent fixture. Candidate outcome only: no Locus compiler exists.
#[derive(Logical)]
struct PairView { left:Nat, right:Nat }
struct Pair { left:u32, right:u32, sum:@(left+right === 100) }
impl Model for Pair {
    type Model=PairView;
    logic fn model(s:Snap<Self>)->PairView {
        PairView{left:s.left.as_nat(),right:s.right.as_nat()}
    }
}
impl Pair { fn observe(&self)->u32 { self.left } }
impl Drop for Pair { fn drop(&mut self) {
    for _ in 0..2 { self.observe(); self.left=0; } // second iteration may be terminal
} }
```

## locus/cases/loop_fields.lc

```locus
// Candidate: accept
// Independent fixture. Candidate outcome only: no Locus compiler exists.
#[derive(Logical)]
struct PairView { left:Nat, right:Nat }
struct Pair { left:u32, right:u32, sum:@(left+right === 100) }
impl Model for Pair {
    type Model=PairView;
    logic fn model(s:Snap<Self>)->PairView {
        PairView{left:s.left.as_nat(),right:s.right.as_nat()}
    }
}
impl Pair { fn observe(&self)->u32 { self.left } }
impl Drop for Pair { fn drop(&mut self) {
    for _ in 0..2 {self.left=0; let x=snap!(self.right);}
} }
```

## locus/cases/model_after_cleanup.lc

```locus
// Candidate: reject
// Independent fixture. Candidate outcome only: no Locus compiler exists.
#[derive(Logical)]
struct PairView { left:Nat, right:Nat }
struct Pair { left:u32, right:u32, sum:@(left+right === 100) }
impl Model for Pair {
    type Model=PairView;
    logic fn model(s:Snap<Self>)->PairView {
        PairView{left:s.left.as_nat(),right:s.right.as_nat()}
    }
}
impl Pair { fn observe(&self)->u32 { self.left } }
impl Drop for Pair { fn drop(&mut self) {
    self.left=0; let bad=model!(self); // whole-parent model after terminal entry
} }
```

## locus/cases/nested_field_invariant.lc

```locus
// Candidate: reject. Parent suspension does not suspend the child's invariant.
struct Child { x:u32, nonzero:@(x>0) }
struct Parent { child:Child, marker:u32, p:@(marker === 1) }
impl Drop for Parent { fn drop(&mut self) {
    self.marker=0;
    self.child.x=0; // reject: child.nonzero remains an obligation on Child
} }
```

## locus/cases/new_cleanup_fact.lc

```locus
// Candidate: accept
// Independent fixture. Candidate outcome only: no Locus compiler exists.
#[derive(Logical)]
struct PairView { left:Nat, right:Nat }
struct Pair { left:u32, right:u32, sum:@(left+right === 100) }
impl Model for Pair {
    type Model=PairView;
    logic fn model(s:Snap<Self>)->PairView {
        PairView{left:s.left.as_nat(),right:s.right.as_nat()}
    }
}
impl Pair { fn observe(&self)->u32 { self.left } }
impl Drop for Pair { fn drop(&mut self) {
    self.left=0; let now:@(snap!(self.left).as_nat() === 0)=_;
} }
```

## locus/cases/ordinary_snapshot_of_field.lc

```locus
// Candidate: accept
// Independent fixture. Candidate outcome only: no Locus compiler exists.
#[derive(Logical)]
struct PairView { left:Nat, right:Nat }
struct Pair { left:u32, right:u32, sum:@(left+right === 100) }
impl Model for Pair {
    type Model=PairView;
    logic fn model(s:Snap<Self>)->PairView {
        PairView{left:s.left.as_nat(),right:s.right.as_nat()}
    }
}
impl Pair { fn observe(&self)->u32 { self.left } }
impl Drop for Pair { fn drop(&mut self) {
    self.left=0; let field=snap!(self.right); // structural field capture, no parent capture
} }
```

## locus/cases/pass_whole_after_cleanup.lc

```locus
// Candidate: reject
// Independent fixture. Candidate outcome only: no Locus compiler exists.
#[derive(Logical)]
struct PairView { left:Nat, right:Nat }
struct Pair { left:u32, right:u32, sum:@(left+right === 100) }
impl Model for Pair {
    type Model=PairView;
    logic fn model(s:Snap<Self>)->PairView {
        PairView{left:s.left.as_nat(),right:s.right.as_nat()}
    }
}
impl Pair { fn observe(&self)->u32 { self.left } }
impl Drop for Pair { fn drop(&mut self) {
    self.left=0; self.observe(); // implicit whole-owner shared receiver
} }
```

## locus/cases/snapshot_after_cleanup.lc

```locus
// Candidate: reject
// Independent fixture. Candidate outcome only: no Locus compiler exists.
#[derive(Logical)]
struct PairView { left:Nat, right:Nat }
struct Pair { left:u32, right:u32, sum:@(left+right === 100) }
impl Model for Pair {
    type Model=PairView;
    logic fn model(s:Snap<Self>)->PairView {
        PairView{left:s.left.as_nat(),right:s.right.as_nat()}
    }
}
impl Pair { fn observe(&self)->u32 { self.left } }
impl Drop for Pair { fn drop(&mut self) {
    self.left=0; let bad=snap!(self); // whole-parent snapshot after terminal entry
} }
```

## locus/cases/type_fact_after_cleanup.lc

```locus
// Candidate: reject
// Independent fixture. Candidate outcome only: no Locus compiler exists.
#[derive(Logical)]
struct PairView { left:Nat, right:Nat }
struct Pair { left:u32, right:u32, sum:@(left+right === 100) }
impl Model for Pair {
    type Model=PairView;
    logic fn model(s:Snap<Self>)->PairView {
        PairView{left:s.left.as_nat(),right:s.right.as_nat()}
    }
}
impl Pair { fn observe(&self)->u32 { self.left } }
impl Drop for Pair { fn drop(&mut self) {
    self.left=0; let bad:@(self.left+self.right === 100)=_; // current type invariant is unavailable; implicit model capture is whole
} }
```

## locus/cases/unrelated_field_starts_cleanup.lc

```locus
// Candidate: reject under the deliberately conservative any-field trigger.
struct Pair {left:u32,right:u32,cache:u32,sum:@(left+right === 100)}
impl Pair {fn observe(&self)->u32{self.left}}
impl Drop for Pair {fn drop(&mut self){
    self.cache=0; // not read by the proof field, but still destructive field access
    self.observe(); // parent use is unavailable under this candidate rule
}}
```

## locus/cases/whole_alias_after_cleanup.lc

```locus
// Candidate: reject
// Independent fixture. Candidate outcome only: no Locus compiler exists.
#[derive(Logical)]
struct PairView { left:Nat, right:Nat }
struct Pair { left:u32, right:u32, sum:@(left+right === 100) }
impl Model for Pair {
    type Model=PairView;
    logic fn model(s:Snap<Self>)->PairView {
        PairView{left:s.left.as_nat(),right:s.right.as_nat()}
    }
}
impl Pair { fn observe(&self)->u32 { self.left } }
impl Drop for Pair {fn drop(&mut self){let this=&mut *self; this.left=0; let bad=snap!(this); // alias still names the terminal parent
}}
```

## locus/cases/whole_before_cleanup.lc

```locus
// Candidate: accept
// Independent fixture. Candidate outcome only: no Locus compiler exists.
#[derive(Logical)]
struct PairView { left:Nat, right:Nat }
struct Pair { left:u32, right:u32, sum:@(left+right === 100) }
impl Model for Pair {
    type Model=PairView;
    logic fn model(s:Snap<Self>)->PairView {
        PairView{left:s.left.as_nat(),right:s.right.as_nat()}
    }
}
impl Pair { fn observe(&self)->u32 { self.left } }
impl Drop for Pair { fn drop(&mut self) {
    let old=self.observe(); self.left=0; let field=snap!(self.right);
} }
```

## locus/content-cases/base_destroy_any.lc

```locus
// Candidate accept: destruction uses no content observation capability.
use crate::owners::NativeVec;
fn discard<T>(buffer:NativeVec<T>) { drop(buffer); }
fn discard_callbacks<F:Fn()->u32>(callbacks:NativeVec<F>) { discard(callbacks); }
// F has no Snapshot or Model bound. Its captured values still run their actual
// destructors. Rust executable tests construct such a closure and check cleanup.
```

## locus/content-cases/empty_type_no_content.lc

```locus
// Candidate reject: Version does not supply a value of every observed type.
use locus::logic::Maybe;
use crate::{memory::*,content::*};
#[derive(Logical)] enum Empty {}
logic fn impossible(v:Version) -> Empty {
    // Even if Empty has its identity snapshot and qualifies as stable, stored
    // returns Maybe<Empty>, not Empty. None supplies no contradiction by itself.
    match stored::<Empty>(v) {
        Maybe::Some(x) => x,
        Maybe::None => unreachable(_), // cannot prove False
    }
}
// Rust probe uses enum Void and Option<Void> to check the inhabitedness shape.
// Logical-type StableSnapshot/empty enum lowering is not assumed tested here.
```

## locus/content-cases/final_content_only_in_proof.lc

```locus
// Candidate accept: the same future observation stays inside a proof.
use locus::logic::Maybe;
use crate::{core::*,memory::*,content::*};
fn good(a:&Allocation<u32>,p:&mut Perm<Heap>,
    owns:@whole(snap!(a),snap!(p)),live:@initialized(snap!(p),0)) {
    let parent=&mut *p;
    let r=<MemoryBridge as ContentOps<u32>>::borrow_mut(a,parent,0,owns,live);
    let restored:@(stored::<u32>(version(snap!(final!(parent)),0,_))
                   === Maybe::Some(snap!(final!(r))))=_;
    *r=7;
    // After the returned loan/reborrows end, inspect current permission, not an
    // out-of-scope final!(r). Ghost loan completion publishes its new stamp.
    let now=logic!{ stored::<u32>(version(snap!(p),0,_)) };
}
```

## locus/content-cases/forged_stamp_update.lc

```locus
// Candidate reject: generic resource updates do not perform physical writes.
use crate::{core::*,memory::*};
fn forge(p:&mut Perm<Heap>,other:Version) {
    let next=logic!{ Heap::replace_slot(held(snap!(p)),0,Slot::Init(other)) };
    update_in_place(p,next,_);
    // Protected authority is a frame holding the real slot's current version.
    // Cannot prove permits_update unless the replacement agrees with that frame.
}
// replace_slot is schematic notation for the proposed algebra, not implemented.
```

## locus/content-cases/future_content_as_data.lc

```locus
// Candidate reject: helper applications retain the final-value dependency.
use locus::logic::Maybe;
use crate::{core::*,memory::*,content::*};
fn bad(a:&Allocation<u32>,p:&mut Perm<Heap>,
    owns:@whole(snap!(a),snap!(p)),live:@initialized(snap!(p),0)) {
    let parent=&mut *p;
    let r=<MemoryBridge as ContentOps<u32>>::borrow_mut(a,parent,0,owns,live);
    let predicted=logic!{ stored::<u32>(version(snap!(final!(parent)),0,_)) };
    // ^ illegal non-proof data, even though final! is inside helper calls.
    *r=7;
}
// If a bad API returned an ordinary future stamp instead, an owner with a Nat
// ghost field could read its future n and assign n+1. Thus the signature must NOT
// expose that witness early; this is not repaired by hiding final! behind a name.
```

## locus/content-cases/higher_order_diagonal.lc

```locus
// SOUNDNESS COUNTEREXAMPLE to a generic global stored + recording bridge.
// This is the desired rejection of the PROPOSED API, not a rejection established
// by the current Locus compiler (there is no such compiler). The field is stable:
// it contains a pure logical function and no mutable external observation.
use locus::logic::Maybe;
use crate::{core::*,memory::*,content::*};
struct Payload { f: logic fn(Version) -> Nat }

logic fn diagonal(v:Version) -> Nat {
    match stored::<Payload>(v) {
        Maybe::None => 0,
        Maybe::Some(s) => (s.f)(v) + 1,
    }
}
// This definition has no syntactic self recursion. It applies a function whose
// logical type promises totality. Payload's declared type is not recursive.

fn bad(a:&Allocation<Payload>,p:&mut Perm<Heap>,
    owns:@whole(snap!(a),snap!(p)),empty:@vacant(snap!(p),0)) # {
    absurd:@False,
} {
    let value=Payload { f:diagonal };
    let before=snap!(value);
    <MemoryBridge as ContentOps<Payload>>::write(a,p,0,value,owns,empty);
    // Suppose the generic write certificate supplies fresh v and:
    //     stored<Payload>(v) === Some(before).
    // The inherited v is an unconditional meta entry, so naming it is not the
    // first-milestone conditional-binding limitation. No future loan is involved.
    // Conversion/congruence then give:
    //     diagonal(v) === before.f(v) + 1 === diagonal(v) + 1.
    // Natural arithmetic yields False. No function extensionality is needed.
    () # {absurd:_}
}
// Freshness cannot fix this: diagonal was defined at EVERY Version. Optional
// lookup cannot fix it: write establishes Some at the newly returned version.
// StableSnapshot cannot fix it: the logical function field never changes.
// Thus the generic recording certificate must not be designated as written.
```

## locus/content-cases/u32_same_bridge.lc

```locus
// Candidate accept: additional content certificates on the same base bridge.
use crate::{core::*,memory::*,content::*};
fn round_trip(a:&Allocation<u32>,p:&mut Perm<Heap>,x:u32,
    owns:@whole(snap!(a),snap!(p)),empty:@vacant(snap!(p),0)) -> (y:u32) # {
    preserved:@(snap!(y) === snap!(x)),
} {
    <MemoryBridge as ContentOps<u32>>::write(a,p,0,x,owns,empty);
    // v and the content equation need not be bound; proof search uses the facts.
    let y=<MemoryBridge as ContentOps<u32>>::take(a,p,0,_,_);
    y # {preserved:_}
}
// The base view MemoryOps<u32> executes exactly those write/take implementations,
// but its caller cannot conclude preserved from shape alone. A generic native
// body with conditionally checked meta results is not elaborated by this spike.
```

## locus/content-cases/unknown_is_not_none.lc

```locus
// Candidate reject: absence of known correspondence is not a None equation.
use locus::logic::Maybe;
use crate::{memory::*,content::*};
logic fn invented_absence(v:Version) -> @(stored::<u32>(v) === Maybe::None) {
    _ // no premise says whether this stamp records a u32
}
// stored is one immutable logical function. A diagnostic table may add KNOWN
// equations, but no observation is allowed to change None into Some later.
```

## locus/content-cases/unstable_content.lc

```locus
// Candidate reject under these bounds; base take/drop remain available.
use locus::logic::Maybe;
use crate::{memory::*,content::*};
logic fn persistent<T:Snapshot>(v:Version) -> Maybe<Snap<T>> {
    stored::<T>(v) // missing StableSnapshot; external state may change via aliases
}
```

## locus/src/arena.lc

```locus
use super::core::*;
use super::slots::*;
use locus::collections::Vec;

struct ArenaState<T> { items: Vec<T>, root: Perm<Slots> }
logic fn shape<T:Snapshot>(s:Snap<ArenaState<T>>) -> Prop {
    held(s.root) === exactly(Vec::<T>::elements(s.items).len())
}
pub struct Arena<T> { state:ArenaState<T>, valid:@shape(snap!(state)) }
pub struct Handle { index:usize, lower:Perm<Slots>, bound:@(held(snap!(lower)) === at_least(index+1)) }

// The helper's parameter has no proof field tying items/root together. The
// relation is a precondition/postcondition, so intermediate states are allowed.
fn alloc_state<T:Snapshot>(s:&mut ArenaState<T>,x:T,entry:@shape(snap!(s)))
    -> (h:Handle) # {
    restored:@shape(snap!(final!(s))),
    instance:@(location(snap!(h.lower)) === location(snap!(s.root))),
    retained:@(location(snap!(final!(s)).root) === location(snap!(s.root))),
} {
    let index = s.items.len(); // requires the collection's certified len contract
    let n = logic! { Vec::<T>::elements(snap!(s.items)).len() };
    s.items.push(x); // requires the contents-length effect of the certified push
    update_in_place(&mut s.root,logic! { Slots::join(exactly(n+1),at_least(n+1)) },grow(n));
    let lower=split_off(&mut s.root,logic!{exactly(n+1)},logic!{at_least(n+1)},_);
    let h=Handle{index,lower,bound:_};
    h # { restored:_,instance:_,retained:_ }
}
impl<T:Snapshot> Arena<T> {
    pub fn alloc(&mut self,x:T)->(h:Handle) # {
        same_arena:@(location(snap!(h.lower)) === location(snap!(self.state.root))),
    } {
        let entry=self.valid;
        let r=&mut self.state; // exactly ONE named acquisition for this proof field
        let h=alloc_state(r,x,entry); // I01 aborts if this call unwinds
        let kept:@shape(snap!(final!(r)))=_; // immediate, before any runtime operation
        h # { same_arena:_ }
    }
}
// Rejected alternative: acquire root, update it, return to caller, then split_off.
// Its first call already owes the invariant, while items/root do not yet agree.
// Grouping is a programming pattern, not permission to relax I01's obligations.
```

## locus/src/content.lc

```locus
// STATUS: the GENERIC global-lookup/recording combination below is REFUTED by
// content-cases/higher_order_diagonal.lc. Kept as the candidate under test, not a
// proposed trusted generic implementation. Only the u32/first-order diagnostic
// workload has positive evidence. StableSnapshot is not a sufficient restriction.
// A production interface needs an explicit typed observation/state or another
// stratification; fixing spellings/adding readiness alone does not repair it.
use super::core::*;
use super::memory::*;
use locus::logic::{Maybe, Seq};

// A proposed immutable, opaque historical interpretation, NOT a mutable lookup
// table in the running program. Unknown correspondence yields no equation. There
// is NO axiom that every not-yet-issued version maps to None (then Some later).
// Some(s) may be exposed only with a matching recorded type/value and validity.
pub logic fn stored<T:StableSnapshot>(v:Version) -> Maybe<Snap<T>>;
pub logic fn ready<T:StableSnapshot>(p:Snap<Perm<Heap>>,n:Nat) -> Prop;
// ready: every initialized prefix stamp has Some(s) with T::valid(s).
// It is NOT a consequence of arbitrary hypothetical Init(v) syntax alone.

pub logic fn decode<T:StableSnapshot>(v:Version,
    present:@exists s:Snap<T>. stored::<T>(v) === Maybe::Some(s)) -> Snap<T> {
    match stored::<T>(v) {
        Maybe::Some(s) => s,
        Maybe::None => unreachable(_),
    }
}
// The None branch uses a contradiction; no arbitrary Snap<T> default is needed.
// Branch evidence and proof hole must actually elaborate in the Locus compiler.

pub logic fn elements<T:StableSnapshot>(p:Snap<Perm<Heap>>,n:Nat,
    shape:@prefix(p,n),contents:@ready::<T>(p,n)) -> Seq<Snap<T>>;
// Defined by recursion over cells(p).take(n), decode each Init(v) using contents.
// This placeholder owes Seq recursion/length lemmas. No stored contents cache.

pub trait ContentOps<T:StableSnapshot> refines MemoryOps<T> {
    fn write(a:&Allocation<T>,p:&mut Perm<Heap>,i:usize,x:T,
        owns:@whole(snap!(a),snap!(p)),empty:@vacant(snap!(p),i)) # {
        // Inherited unconditional v/wrote/owns/instance entries are retained.
        recorded:@(stored::<T>(v) === Maybe::Some(snap!(x))),
        valid:@T::valid(snap!(x)),
    };
    fn take(a:&Allocation<T>,p:&mut Perm<Heap>,i:usize,
        owns:@whole(snap!(a),snap!(p)),live:@initialized(snap!(p),i)) -> (x:T) # {
        read:@(stored::<T>(version(snap!(p),i,live)) === Maybe::Some(snap!(x))),
    };
    fn borrow<'a>(a:&'a Allocation<T>,p:&'a Perm<Heap>,i:usize,
        owns:@whole(snap!(a),snap!(p)),live:@initialized(snap!(p),i)) -> (r:&'a T) # {
        read:@(stored::<T>(version(snap!(p),i,live)) === Maybe::Some(snap!(r))),
    };
    fn borrow_mut<'a>(a:&'a Allocation<T>,p:&'a mut Perm<Heap>,i:usize,
        owns:@whole(snap!(a),snap!(p)),live:@initialized(snap!(p),i)) -> (r:&'a mut T) # {
        restored:@(stored::<T>(version(snap!(final!(p)),i,_))
                   === Maybe::Some(snap!(final!(r)))),
    };
}
// Registered certificate on the SAME MemoryBridge implementation, not another
// runtime dispatch. Inherited resource obligations remain unconditional.
// Crucially borrow_mut returns NO ordinary v_after witness. The occurrence of
// its replacement stamp depends on final!(p), so contracts.final.pending applies
// transitively through version(), stored(), inferred terms, aliases and helpers.
// Parent current-content access is suspended while its original loan/reborrows
// live; old stamps describe history only. Loan completion on unwind must perform
// the same logical restoration before the owner can be observed/dropped.

pub fn certify_contents<T:StableSnapshot>(a:&Allocation<T>,p:&Perm<Heap>,n:usize,
    owns:@whole(snap!(a),snap!(p)),shape:@prefix(snap!(p),n)) # {
    contents:@ready::<T>(snap!(p),n),
};
// Candidate read-only physical-bridge certificate, derived from the protected
// correspondence invariant (not generic Resource::valid). Needs no memory walk:
// both its runtime body and proof erase. It can certify an already-existing owner
// created through the base interface. Proving/designating this is still a gate.
// A pure Model function cannot call this runtime operation: a total public Model
// for all hypothetical owner snapshots is a separate validity/observer question.
```

## locus/src/core.lc

```locus
pub use locus::permissions::{Perm, Resource, Loc, held, location, permits_update};

// The executed body of each designated primitive is a ZST operation only.
// No-unwind applies to the primitive body, not argument evaluation or arbitrary
// user implementations. These declarations are candidate core extensions.
pub fn update_in_place<R: Resource>(p: &mut Perm<R>, next: R,
    allowed: @permits_update(held(snap!(p)),next)) # {
    instance: @(location(snap!(final!(p))) === location(snap!(p))),
    piece: @(held(snap!(final!(p))) === next),
};
pub fn split_off<R: Resource>(p: &mut Perm<R>, keep: R, give: R,
    parts: @(held(snap!(p)) === R::join(keep,give))) -> (q: Perm<R>) # {
    instance: @(location(snap!(final!(p))) === location(snap!(p))
             && location(snap!(q)) === location(snap!(p))),
    pieces: @(held(snap!(final!(p))) === keep && held(snap!(q)) === give),
};
pub fn join_into<R: Resource>(p: &mut Perm<R>, q: Perm<R>,
    same: @(location(snap!(p)) === location(snap!(q)))) # {
    instance: @(location(snap!(final!(p))) === location(snap!(p))),
    piece: @(held(snap!(final!(p))) === R::join(held(snap!(p)),held(snap!(q)))),
};

logic fn may_abandon<R: Resource>(old: R) -> @permits_update(old,R::empty()) {
    // For every frame: commute old/frame, use valid_part, then the unit law.
    // This is a library theorem, not a fourth independent primitive assumption.
    _
}
pub fn abandon_in_place<R: Resource>(p: &mut Perm<R>) # {
    instance: @(location(snap!(final!(p))) === location(snap!(p))),
    empty: @(held(snap!(final!(p))) === R::empty()),
} {
    let old = logic! { held(snap!(p)) };
    update_in_place(p,logic! { R::empty() },may_abandon(old));
    () # { instance: _, empty: _ }
}
```

## locus/src/lib.lc

```locus
// Target Locus crate, separate from the executable Rust experiment.
// Every bodyless physical declaration is a PROPOSED bridge, not accepted trust.
// Proof holes, conditional storage and terminal-drop rules remain unchecked.
pub mod core;
pub mod memory;
pub mod content;
pub mod owners;
pub mod slots;
pub mod arena;
// cases/*.lc are independent candidate fixtures, not all compiled together.
```

## locus/src/memory.lc

```locus
use super::core::*;
use locus::logic::Seq;

// CANDIDATE BRIDGE SCHEMA, not accepted declarations. Runtime-type parameters T
// here range over all sized Rust types. The erased pointer/descriptor carries T
// for ownership, provenance and drop checking; capture DOES NOT follow T.
// Version/Heap and pointer capture recipes are designated bridge placeholders,
// not user-defined Snapshot impls. Their complete resource algebra is still open.
pub use locus::memory::candidate::{Version, Heap, Ptr, Allocation, SingleAllocation};
// Allocation<T> stores Ptr<T> and runtime capacity. SingleAllocation<T> stores
// only Ptr<T>, with capacity 1 implicit. Both capture without T:Snapshot.
// Version has no user constructor or public pure fresh() function.

#[derive(Logical)]
pub enum Slot { Uninit, Init(Version) }

pub logic fn cells(p:Snap<Perm<Heap>>) -> Seq<Slot>;
pub logic fn whole<T>(a:Snap<Allocation<T>>,p:Snap<Perm<Heap>>) -> Prop;
pub logic fn whole_one<T>(a:Snap<SingleAllocation<T>>,p:Snap<Perm<Heap>>) -> Prop;
pub logic fn prefix(p:Snap<Perm<Heap>>,n:Nat) -> Prop;
pub logic fn all_empty(p:Snap<Perm<Heap>>) -> Prop;
pub logic fn initialized(p:Snap<Perm<Heap>>,i:Nat) -> Prop;
pub logic fn vacant(p:Snap<Perm<Heap>>,i:Nat) -> Prop;
pub logic fn version(p:Snap<Perm<Heap>>,i:Nat,live:@initialized(p,i)) -> Version;
pub logic fn one_slot_changed(before:Snap<Perm<Heap>>,after:Snap<Perm<Heap>>,i:Nat) -> Prop;
// one_slot_changed keeps the instance, authority, every unrelated slot/version,
// and initialization at i; only i's version may be replaced. The bridge supplies
// a genuinely fresh version on completion, including when the value is unchanged.
// whole includes matching generation, provenance, layout, type binding and FULL
// allocation authority. Equal byte layouts alone do not identify the stored type.

pub fn destroy_in_place<T>(a:&Allocation<T>,p:&mut Perm<Heap>,len:usize,
    owns:@whole(snap!(a),snap!(p)),initialized:@prefix(snap!(p),len)) # {
    empty:@(held(snap!(final!(p))) === Heap::empty()),
    instance:@(location(snap!(final!(p))) === location(snap!(p))),
};
// On normal return OR exiting unwind: finish destruction of every initialized
// prefix element in place, then release allocation and retire binding. Abort or
// divergence has no completed guarantee. No normal meta result arrives on panic.
// This base signature needs neither T:Snapshot nor T:StableSnapshot.

pub fn destroy_one_in_place<T>(a:&SingleAllocation<T>,p:&mut Perm<Heap>,
    owns:@whole_one(snap!(a),snap!(p)),initialized:@prefix(snap!(p),1)) # {
    empty:@(held(snap!(final!(p))) === Heap::empty()),
    instance:@(location(snap!(final!(p))) === location(snap!(p))),
};
// Same physical bridge specialized to capacity/length 1, not a second arbitrary
// trust assumption. Runtime spike builds a temporary non-owning descriptor.

pub fn drop_prefix_at<T>(a:&Allocation<T>,p:&mut Perm<Heap>,len:usize,
    owns:@whole(snap!(a),snap!(p)),initialized:@prefix(snap!(p),len)) # {
    cleared:@all_empty(snap!(final!(p))),
    owns:@whole(snap!(a),snap!(final!(p))),
    instance:@(location(snap!(final!(p))) === location(snap!(p))),
};
pub fn drop_at<T>(a:&Allocation<T>,p:&mut Perm<Heap>,i:usize,
    owns:@whole(snap!(a),snap!(p)),live:@initialized(snap!(p),i)) # {
    removed:@(cells(snap!(final!(p))) === cells(snap!(p)).update(i,Slot::Uninit)),
    owns:@whole(snap!(a),snap!(final!(p))),
    instance:@(location(snap!(final!(p))) === location(snap!(p))),
};
pub fn free_in_place<T>(a:&Allocation<T>,p:&mut Perm<Heap>,
    owns:@whole(snap!(a),snap!(p)),empty:@all_empty(snap!(p))) # {
    empty:@(held(snap!(final!(p))) === Heap::empty()),
    instance:@(location(snap!(final!(p))) === location(snap!(p))),
};
// Partial destruction's exceptional guarantees remain operational bridge facts.
// Empty permissions never certify release: generic abandonment can empty one.

// Same designated implementation receives additional content certificates in
// content.lc. No observation bound/precondition is added to these base methods.
pub struct MemoryBridge;
pub trait MemoryOps<T> {
    fn write(a:&Allocation<T>,p:&mut Perm<Heap>,i:usize,x:T,
        owns:@whole(snap!(a),snap!(p)),empty:@vacant(snap!(p),i)) # {
        v:Version,
        wrote:@(cells(snap!(final!(p))) === cells(snap!(p)).update(i,Slot::Init(v))),
        owns:@whole(snap!(a),snap!(final!(p))),
        instance:@(location(snap!(final!(p))) === location(snap!(p))),
    };
    fn take(a:&Allocation<T>,p:&mut Perm<Heap>,i:usize,
        owns:@whole(snap!(a),snap!(p)),live:@initialized(snap!(p),i)) -> T # {
        removed:@(cells(snap!(final!(p))) === cells(snap!(p)).update(i,Slot::Uninit)),
        owns:@whole(snap!(a),snap!(final!(p))),
        instance:@(location(snap!(final!(p))) === location(snap!(p))),
    };
    fn borrow<'a>(a:&'a Allocation<T>,p:&'a Perm<Heap>,i:usize,
        owns:@whole(snap!(a),snap!(p)),live:@initialized(snap!(p),i)) -> &'a T;
    fn borrow_mut<'a>(a:&'a Allocation<T>,p:&'a mut Perm<Heap>,i:usize,
        owns:@whole(snap!(a),snap!(p)),live:@initialized(snap!(p),i)) -> (r:&'a mut T) # {
        kept:@one_slot_changed(snap!(p),snap!(final!(p)),i),
        owns:@whole(snap!(a),snap!(final!(p))),
    };
}
// DESIGNATED impl<T> MemoryOps<T> for MemoryBridge. Native validity checks all
// these base preconditions without conditional content evidence. Memory writes
// update a protected authoritative piece plus client piece, never just the client.
// allocate<T> additionally returns whole authority with all slots Uninit, or
// allocation failure with no authority; runtime overflow/error handling unchanged.
// Its full Result/meta dependent signature is outside this focused extension.
```

## locus/src/owners.lc

```locus
use super::core::*;
use super::memory::*;
use super::content::*;
use locus::logic::Seq;

pub struct NativeVec<T> {
    allocation: Allocation<T>,
    permission: Perm<Heap>,
    len: usize,
    owns: @whole(snap!(allocation),snap!(permission)),
    initialized: @prefix(snap!(permission),len),
}
// All proof fields are now base shape/authority facts, not conditional Snap<T>
// storage. Allocation<T>'s capture observes pointer/metadata, never its pointee.
// This requires the designated bound-free descriptor capture recipe, not a user
// implementation of Snapshot. Complete lowering/physical semantics remain gates.
impl<T> Drop for NativeVec<T> {
    fn drop(&mut self) {
        let owns=self.owns;
        let initialized=self.initialized;
        let len=self.len;
        destroy_in_place(&self.allocation,&mut self.permission,len,owns,initialized);
        // Terminal phase: no whole-owner observation after &mut permission.
    }
}

// Candidate observer only: its generic content provider is refuted by the
// higher-order diagonal. Do not designate this for every StableSnapshot T.
impl<T:StableSnapshot> NativeVec<T> {
    pub fn observe(&self) # {
        items:Seq<Snap<T>>,
        length:@(items.len() === model!(self.len)),
    } {
        let n=self.len;
        certify_contents(&self.allocation,&self.permission,n,self.owns,self.initialized);
        // This entire method has the bound. Naming its evidence is not a
        // refinement-only local annotation in an unbounded native body.
        let items=logic! { elements::<T>(snap!(self.permission),n,self.initialized,_) };
        () # { items, length:_ }
    }
}
// No second contents field and no conditional proof field are required for this
// observer. A public total Model and a same-body generic Vec loop with conditional
// content invariants are not claimed implemented by this focused example.

pub struct NativeOwned<T> {
    allocation: SingleAllocation<T>,
    permission: Perm<Heap>,
    owns: @whole_one(snap!(allocation),snap!(permission)),
    initialized: @prefix(snap!(permission),1),
}
impl<T> Drop for NativeOwned<T> {
    fn drop(&mut self) {
        let owns=self.owns;
        let initialized=self.initialized;
        destroy_one_in_place(&self.allocation,&mut self.permission,owns,initialized);
    }
}
// SingleAllocation retains T's ownership/lifetimes but no runtime capacity word.
// Sized T/default allocator only. DST metadata and custom allocators are separate.
```

## locus/src/slots.lc

```locus
use super::core::*;
use locus::logic::Maybe;

#[derive(Logical)]
pub enum Slots {
    Piece { exact: Maybe<Nat>, lower: Nat },
    Conflict,
}
pub logic fn exactly(n: Nat) -> Slots { Slots::Piece {exact:Maybe::Some(n),lower:0} }
pub logic fn at_least(n: Nat) -> Slots { Slots::Piece {exact:Maybe::None,lower:n} }
pub logic fn max(a: Nat,b: Nat) -> Nat { if a < b {b} else {a} }

impl Resource for Slots {
    logic fn empty() -> Self { at_least(0) }
    logic fn join(a: Self,b: Self) -> Self {
        match (a,b) {
            (Self::Conflict,_) | (_,Self::Conflict) => Self::Conflict,
            (Self::Piece{exact:Maybe::Some(_),..},Self::Piece{exact:Maybe::Some(_),..}) => Self::Conflict,
            (Self::Piece{exact:Maybe::Some(n),lower:x},Self::Piece{exact:Maybe::None,lower:y}) =>
                Self::Piece{exact:Maybe::Some(n),lower:max(x,y)},
            (Self::Piece{exact:Maybe::None,lower:x},Self::Piece{exact:e,lower:y}) =>
                Self::Piece{exact:e,lower:max(x,y)},
        }
    }
    logic fn valid(a: Self) -> Prop {
        match a {
            Self::Conflict => False,
            Self::Piece{exact:Maybe::None,..} => True,
            Self::Piece{exact:Maybe::Some(n),lower:k} => k <= n,
        }
    }
    // These are ordinary proof obligations over ALL logical Slots values.
    // The Python finite model validates a bounded analogue, not these theorems.
    logic fn unit(a:Self) -> @(Self::join(a,Self::empty()) === a) { _ }
    logic fn comm(a:Self,b:Self) -> @(Self::join(a,b) === Self::join(b,a)) { _ }
    logic fn assoc(a:Self,b:Self,c:Self)
        -> @(Self::join(Self::join(a,b),c) === Self::join(a,Self::join(b,c))) { _ }
    logic fn valid_empty() -> @Self::valid(Self::empty()) { _ }
    logic fn valid_part(a:Self,b:Self,p:@Self::valid(Self::join(a,b))) -> @Self::valid(a) { _ }
}

pub logic fn grow(n:Nat) -> @permits_update(exactly(n),Slots::join(exactly(n+1),at_least(n+1))) { _ }
pub logic fn lower_dup(n:Nat) -> @(Slots::join(at_least(n),at_least(n)) === at_least(n)) { _ }
pub logic fn lower_in_range(n:Nat,i:Nat,
    p:@Slots::valid(Slots::join(exactly(n),at_least(i+1)))) -> @(i < n) { _ }

pub logic fn lower_from_shared(n:Nat,i:Nat,
    p:@(Slots::valid(Slots::join(exactly(n),at_least(i+1)))
        || exactly(n) === at_least(i+1))) -> @(i < n) {
    // Proof obligation: Some(n) !== None eliminates the second disjunct;
    // apply lower_in_range to the first. Not a checked proof-search result.
    _
}
```


# Executable Rust experiment

## src/arena.rs

```rust
//! Runtime diagnostic mirror of ArenaState, not erased resource semantics.
//! exact/instance are deliberately observable audit state for the experiment.
use crate::tokens::{Perm, split_off, update_in_place};
pub struct Slots;
struct State<T> {
    items: Vec<T>,
    root: Perm<Slots>,
    exact: usize,
}
pub struct Arena<T> {
    state: State<T>,
}
pub struct Handle {
    pub index: usize,
    _lower: Perm<Slots>,
}
struct AbortOnUnwind(bool);
impl Drop for AbortOnUnwind {
    fn drop(&mut self) {
        if self.0 {
            std::process::abort();
        }
    }
}
impl<T> Arena<T> {
    pub fn new() -> Self {
        Self {
            state: State {
                items: Vec::new(),
                root: Perm::after_contract(),
                exact: 0,
            },
        }
    }
    pub fn len(&self) -> usize {
        self.state.items.len()
    }
    pub fn is_empty(&self) -> bool {
        self.state.items.is_empty()
    }
    pub fn alloc(&mut self, value: T) -> Handle {
        self.alloc_probe(value, false)
    }
    pub fn alloc_probe(&mut self, value: T, panic_inside: bool) -> Handle {
        assert_eq!(self.state.exact, self.state.items.len()); // frozen entry relation
        let r = &mut self.state; // ONE acquisition of the entire related group
        let mut guard = AbortOnUnwind(true); // hand-lowered I01 policy, call only
        let h = alloc_state(r, value, panic_inside);
        guard.0 = false;
        assert_eq!(self.state.exact, self.state.items.len()); // immediate obligation
        h
    }
}
impl<T> Default for Arena<T> {
    fn default() -> Self {
        Self::new()
    }
}
fn alloc_state<T>(s: &mut State<T>, value: T, panic_inside: bool) -> Handle {
    let index = s.items.len();
    s.items.push(value);
    if panic_inside {
        panic!("between related updates");
    }
    update_in_place(&mut s.root); // audit counterpart of the erased growth update
    s.exact += 1;
    let lower = split_off(&mut s.root);
    Handle {
        index,
        _lower: lower,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grouped_helper_restores_relation() {
        let mut a = Arena::new();
        for i in 0..20 {
            assert_eq!(a.alloc(i).index, i);
            assert_eq!(a.len(), i + 1);
        }
    }
    #[test]
    fn unguarded_helper_can_leave_relation_broken() {
        let mut state = State {
            items: Vec::new(),
            root: Perm::after_contract(),
            exact: 0,
        };
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| alloc_state(
                &mut state, 7, true
            )))
            .is_err()
        );
        assert_eq!(state.items.len(), 1);
        assert_eq!(state.exact, 0);
        // Plain audit data has no proof field: this is why I01's guard is required.
    }
}
```

## src/bin/panic_probe.rs

```rust
use destructor_cleanup_spike::Buffer;
use std::io::Write;
#[derive(Debug)]
struct Bomb {
    id: usize,
    fail: bool,
    diverge: bool,
}
impl Drop for Bomb {
    fn drop(&mut self) {
        println!("drop:{}", self.id);
        std::io::stdout().flush().unwrap();
        if self.diverge {
            loop {
                std::hint::spin_loop();
            }
        }
        if self.fail {
            panic!("bomb:{}", self.id);
        }
    }
}
fn main() {
    let mode = std::env::args().nth(1).unwrap();
    if mode == "arena" {
        let mut a = destructor_cleanup_spike::arena::Arena::new();
        a.alloc_probe(7, true);
        println!("unreachable");
        return;
    }
    let mut b = Buffer::with_capacity(11).unwrap();
    for id in 0..3 {
        b.push(Bomb {
            id,
            fail: match mode.as_str() {
                "double" => id < 2,
                "single" => id == 0,
                "diverge" => false,
                _ => panic!("mode"),
            },
            diverge: mode == "diverge" && id == 0,
        })
        .unwrap();
    }
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| drop(b)));
    println!("caught:{}", result.is_err());
}
```

## src/lib.rs

```rust
//! Executable representation probe, NOT a Locus compiler or resource verifier.
//! The private unsafe bridge is justified by Rust ownership in this experiment.
pub mod arena;
mod memory;
pub mod tokens;
pub use memory::{AllocError, Buffer, Owned};
#[cfg(test)]
mod tests;
```

## src/memory.rs

```rust
use crate::tokens::{Perm, abandon_in_place};
use std::alloc::{Layout, alloc, dealloc};
use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::ops::{Deref, DerefMut};
use std::pin::Pin;
use std::ptr::{self, NonNull};

pub(crate) struct Memory<T>(PhantomData<T>);

// Real capacity is retained. The logical permission cannot supply a layout.
// PhantomData<T> also retains T's lifetimes, ownership and drop-check obligations.
pub(crate) struct Allocation<T> {
    ptr: NonNull<T>,
    cap: usize,
    marker: PhantomData<T>,
}
#[derive(Debug, PartialEq, Eq)]
pub enum AllocError {
    Layout,
    Exhausted,
}

impl<T> Allocation<T> {
    fn new(cap: usize) -> Result<Self, AllocError> {
        let layout = Layout::array::<T>(cap).map_err(|_| AllocError::Layout)?;
        let ptr = if layout.size() == 0 {
            NonNull::dangling()
        } else {
            // SAFETY: valid nonzero layout; null is an explicit error.
            NonNull::new(unsafe { alloc(layout) }.cast::<T>()).ok_or(AllocError::Exhausted)?
        };
        #[cfg(test)]
        if layout.size() != 0 {
            audit::allocated(ptr.as_ptr().addr(), layout);
        }
        Ok(Self {
            ptr,
            cap,
            marker: PhantomData,
        })
    }
    fn layout(&self) -> Layout {
        // SAFETY: new validated exactly this immutable capacity and type.
        unsafe { Layout::array::<T>(self.cap).unwrap_unchecked() }
    }
}

// This guard is private to the bridge. It does NOT expose a public free operation
// that may discard live pinned values. It is reached after slice drop glue has
// finished all elements, normally or by propagating one panic. Abort/divergence
// have no completed outcome. No user code lies between guard setup and drop glue.
struct Release<'a, T> {
    allocation: &'a Allocation<T>,
    permission: &'a mut Perm<Memory<T>>,
}
impl<T> Drop for Release<'_, T> {
    fn drop(&mut self) {
        // SAFETY: destroy_in_place's private sequencing guarantees no live T.
        unsafe {
            free_in_place(self.allocation, self.permission);
        }
    }
}

// The event is instrumentation of a proposed semantic transition. A ZST does not
// itself encode or prove the logical prefix state; the separate model tests it.
struct PrefixFinished<'a, T> {
    _permission: &'a mut Perm<Memory<T>>,
    len: usize,
}
impl<T> Drop for PrefixFinished<'_, T> {
    fn drop(&mut self) {
        #[cfg(test)]
        audit::record(audit::Event::Cleared(self.len));
        let _ = self.len;
    }
}

/// Requires: matching whole allocation authority, prefix initialized, rest empty,
/// len <= cap, no loans. Only private owners establish this in the Rust probe.
unsafe fn destroy_in_place<T>(a: &Allocation<T>, p: &mut Perm<Memory<T>>, len: usize) {
    let release = Release {
        allocation: a,
        permission: p,
    };
    // SAFETY: inherited preconditions. Prefix cleanup completes before Release
    // runs, including when a single element destructor unwinds out of the slice.
    unsafe {
        drop_prefix_at(a, &mut *release.permission, len);
    }
}

unsafe fn drop_prefix_at<T>(a: &Allocation<T>, p: &mut Perm<Memory<T>>, len: usize) {
    let _finished = PrefixFinished {
        _permission: p,
        len,
    };
    // SAFETY: len initialized elements, nonnull aligned pointer including ZST/0.
    // Rust slice drop glue continues with remaining elements after one panic.
    unsafe {
        ptr::drop_in_place(ptr::slice_from_raw_parts_mut(a.ptr.as_ptr(), len));
    }
}

unsafe fn drop_at<T>(a: &Allocation<T>, p: &mut Perm<Memory<T>>, index: usize) {
    let _finished = PrefixFinished {
        _permission: p,
        len: 1,
    };
    // SAFETY: caller establishes this initialized, exclusively held slot.
    unsafe {
        ptr::drop_in_place(a.ptr.as_ptr().add(index));
    }
}

unsafe fn free_in_place<T>(a: &Allocation<T>, p: &mut Perm<Memory<T>>) {
    let layout = a.layout();
    if layout.size() != 0 {
        // SAFETY: matching allocation/layout, all slots dead, no surviving loans.
        unsafe {
            dealloc(a.ptr.as_ptr().cast(), layout);
        }
        #[cfg(test)]
        audit::released(a.ptr.as_ptr().addr(), layout);
    }
    // Runtime no-op. The candidate logical contract additionally retires the
    // binding and leaves empty() at its original instance, not a fresh one.
    abandon_in_place(p);
    #[cfg(test)]
    audit::record(audit::Event::Retired);
}

pub struct Buffer<T> {
    allocation: Allocation<T>,
    len: usize,
    permission: Perm<Memory<T>>,
}
// SAFETY: private representation exclusively owns every T; no access survives
// an owner borrow. Sharing exposes only &[T]. Descriptor itself is not public.
unsafe impl<T: Send> Send for Buffer<T> {}
unsafe impl<T: Sync> Sync for Buffer<T> {}
impl<T> Buffer<T> {
    pub fn with_capacity(cap: usize) -> Result<Self, AllocError> {
        Ok(Self {
            allocation: Allocation::new(cap)?,
            len: 0,
            permission: Perm::after_contract(),
        })
    }
    pub fn push(&mut self, value: T) -> Result<(), T> {
        if self.len == self.allocation.cap {
            return Err(value);
        }
        // SAFETY: vacant slot inside allocation, exclusive owner access.
        unsafe {
            self.allocation.ptr.as_ptr().add(self.len).write(value);
        }
        self.len += 1;
        Ok(())
    }
    pub fn capacity(&self) -> usize {
        self.allocation.cap
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn pin(self) -> Pin<Self> {
        // SAFETY: heap elements never move on dropping this pointer wrapper;
        // Pin prevents extraction/mutable slice access for !Unpin elements.
        unsafe { Pin::new_unchecked(self) }
    }
    pub fn clear(&mut self) {
        let len = self.len;
        self.len = 0;
        // SAFETY: old prefix is initialized. On unwind slice glue has dropped it
        // all before caller regains this owner. This tests Rust behavior only:
        // Locus's nonterminal invariant/acquisition policy is NOT implemented.
        unsafe {
            drop_prefix_at(&self.allocation, &mut self.permission, len);
        }
    }
    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        // SAFETY: move out last initialized slot exactly once.
        Some(unsafe { self.allocation.ptr.as_ptr().add(self.len).read() })
    }
    pub fn drop_last(&mut self) {
        if self.len == 0 {
            return;
        }
        self.len -= 1;
        // SAFETY: this slot was initialized; shortening the prefix makes unwind
        // recovery not retry it. As clear, this is not a verified Locus method.
        unsafe {
            drop_at(&self.allocation, &mut self.permission, self.len);
        }
    }
}
impl<T> Deref for Buffer<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        unsafe { std::slice::from_raw_parts(self.allocation.ptr.as_ptr(), self.len) }
    }
}
impl<T> DerefMut for Buffer<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        unsafe { std::slice::from_raw_parts_mut(self.allocation.ptr.as_ptr(), self.len) }
    }
}
impl<T> Drop for Buffer<T> {
    fn drop(&mut self) {
        #[cfg(test)]
        audit::record(audit::Event::OuterDrop);
        unsafe {
            destroy_in_place(&self.allocation, &mut self.permission, self.len);
        }
    }
}

// Sized/default-allocator single-element descriptor: capacity is known to be 1.
// The owning PhantomData retains T's lifetimes/drop checking, without a word.
// A temporary Allocation is only a borrowed description, never a second owner.
pub struct Owned<T> {
    ptr: NonNull<T>,
    marker: PhantomData<T>,
    permission: Perm<Memory<T>>,
}
unsafe impl<T: Send> Send for Owned<T> {}
unsafe impl<T: Sync> Sync for Owned<T> {}
impl<T> Owned<T> {
    pub fn new(value: T) -> Result<Self, (AllocError, T)> {
        let allocation: Allocation<T> = match Allocation::new(1) {
            Ok(a) => a,
            Err(e) => return Err((e, value)),
        };
        unsafe {
            allocation.ptr.as_ptr().write(value);
        }
        Ok(Self {
            ptr: allocation.ptr,
            marker: PhantomData,
            permission: Perm::after_contract(),
        })
    }
    fn descriptor(&self) -> Allocation<T> {
        Allocation {
            ptr: self.ptr,
            cap: 1,
            marker: PhantomData,
        }
    }
    pub fn pin(self) -> Pin<Self> {
        // SAFETY: heap address stable; destruction is in place; Pin's safe API
        // does not extract this owner when its Target T is !Unpin.
        unsafe { Pin::new_unchecked(self) }
    }
    pub fn into_inner(self) -> T {
        // Candidate consuming-dismantle encoding, not permission to move from
        // &mut self and not an implementation of a Locus dismantle construct.
        let mut owner = ManuallyDrop::new(self);
        let value = unsafe { owner.ptr.as_ptr().read() };
        let owner = &mut *owner;
        let allocation = owner.descriptor();
        unsafe {
            free_in_place(&allocation, &mut owner.permission);
        }
        value
    }
}
impl<T> Deref for Owned<T> {
    type Target = T;
    fn deref(&self) -> &T {
        unsafe { self.ptr.as_ref() }
    }
}
impl<T> DerefMut for Owned<T> {
    fn deref_mut(&mut self) -> &mut T {
        unsafe { self.ptr.as_mut() }
    }
}
impl<T> Drop for Owned<T> {
    fn drop(&mut self) {
        #[cfg(test)]
        audit::record(audit::Event::OuterDrop);
        let allocation = self.descriptor();
        unsafe {
            destroy_in_place(&allocation, &mut self.permission, 1);
        }
    }
}

#[cfg(test)]
pub(crate) mod audit {
    use std::alloc::Layout;
    use std::cell::RefCell;
    use std::collections::HashMap;
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum Event {
        Allocated(usize, usize),
        Released(usize, usize),
        Element(usize),
        Cleared(usize),
        Retired,
        OuterDrop,
    }
    #[derive(Default)]
    struct Audit {
        live: HashMap<usize, Layout>,
        events: Vec<Event>,
    }
    thread_local! { static AUDIT: RefCell<Audit> = RefCell::new(Audit::default()); }
    pub fn record(event: Event) {
        AUDIT.with(|s| s.borrow_mut().events.push(event));
    }
    pub fn reset() {
        AUDIT.with(|s| {
            assert!(s.borrow().live.is_empty());
            *s.borrow_mut() = Audit::default();
        });
    }
    pub fn events() -> Vec<Event> {
        AUDIT.with(|s| s.borrow().events.clone())
    }
    pub fn live_count() -> usize {
        AUDIT.with(|s| s.borrow().live.len())
    }
    pub fn allocated(addr: usize, layout: Layout) {
        AUDIT.with(|s| {
            assert!(s.borrow_mut().live.insert(addr, layout).is_none());
        });
        record(Event::Allocated(layout.size(), layout.align()));
    }
    pub fn released(addr: usize, layout: Layout) {
        AUDIT.with(|s| {
            assert_eq!(s.borrow_mut().live.remove(&addr), Some(layout));
        });
        record(Event::Released(layout.size(), layout.align()));
    }
}

// Negative-control sequence, recovered by the harness so Miri sees no leak.
#[cfg(test)]
pub(crate) fn unguarded_prefix_probe<T>(owner: Buffer<T>) -> (Vec<usize>, usize) {
    let mut owner = ManuallyDrop::new(owner);
    let owner = &mut *owner;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
        drop_prefix_at(&owner.allocation, &mut owner.permission, owner.len);
        free_in_place(&owner.allocation, &mut owner.permission);
    }));
    assert!(result.is_err());
    let dropped = audit::events()
        .into_iter()
        .filter_map(|e| {
            if let audit::Event::Element(i) = e {
                Some(i)
            } else {
                None
            }
        })
        .collect();
    let live = audit::live_count();
    // Slice drop glue completed all T before the caught unwind. Recovery is an
    // external harness operation, absent from the intentionally broken sequence.
    unsafe {
        free_in_place(&owner.allocation, &mut owner.permission);
    }
    (dropped, live)
}
```

## src/tests.rs

```rust
use crate::memory::audit::{self, Event};
use crate::{AllocError, Buffer, Owned};
use std::cell::Cell;
use std::marker::PhantomPinned;
use std::panic::{AssertUnwindSafe, catch_unwind};

#[derive(Debug)]
struct Tracer {
    id: usize,
    panic: bool,
    address: Cell<*const Tracer>,
    _pin: PhantomPinned,
}
impl Tracer {
    fn new(id: usize, panic: bool) -> Self {
        Self {
            id,
            panic,
            address: Cell::new(std::ptr::null()),
            _pin: PhantomPinned,
        }
    }
    fn remember(&self) {
        self.address.set(self);
    }
}
impl Drop for Tracer {
    fn drop(&mut self) {
        if !self.address.get().is_null() {
            assert!(std::ptr::eq(self.address.get(), self), "pointee moved");
        }
        audit::record(Event::Element(self.id));
        if self.panic {
            panic!("element {}", self.id);
        }
    }
}
fn elements() -> Vec<usize> {
    audit::events()
        .into_iter()
        .filter_map(|e| {
            if let Event::Element(i) = e {
                Some(i)
            } else {
                None
            }
        })
        .collect()
}
fn released() -> usize {
    audit::events()
        .iter()
        .filter(|e| matches!(e, Event::Released(..)))
        .count()
}
fn retired() -> usize {
    audit::events()
        .iter()
        .filter(|e| matches!(e, Event::Retired))
        .count()
}
fn buffer(len: usize, cap: usize, panic_at: Option<usize>) -> Buffer<Tracer> {
    let mut b = Buffer::with_capacity(cap).unwrap();
    for i in 0..len {
        b.push(Tracer::new(i, Some(i) == panic_at)).unwrap();
    }
    b
}
fn panic_case(index: usize) {
    audit::reset();
    let b = buffer(3, 11, Some(index));
    for e in b.iter() {
        e.remember();
    }
    let result = catch_unwind(AssertUnwindSafe(|| drop(b.pin())));
    assert!(result.is_err());
    assert_eq!(elements(), vec![0, 1, 2]);
    assert_eq!(released(), 1);
    assert_eq!(retired(), 1);
    assert_eq!(audit::live_count(), 0);
    let events = audit::events();
    let last_element = events
        .iter()
        .rposition(|e| matches!(e, Event::Element(_)))
        .unwrap();
    let clear = events
        .iter()
        .position(|e| matches!(e, Event::Cleared(3)))
        .unwrap();
    let release = events
        .iter()
        .position(|e| matches!(e, Event::Released(..)))
        .unwrap();
    assert!(last_element < clear && clear < release);
}
#[test]
fn panic_first() {
    panic_case(0);
}
#[test]
fn panic_middle() {
    panic_case(1);
}
#[test]
fn panic_last() {
    panic_case(2);
}
#[test]
fn normal_two_elements_release_after_drops() {
    audit::reset();
    drop(buffer(2, 8, None));
    assert_eq!(elements(), vec![0, 1]);
    assert_eq!(released(), 1);
    assert_eq!(retired(), 1);
    let events = audit::events();
    assert!(
        events.iter().position(|e| *e == Event::Cleared(2)).unwrap()
            < events
                .iter()
                .position(|e| matches!(e, Event::Released(..)))
                .unwrap()
    );
}
#[test]
fn empty_nonzero_capacity_is_released() {
    audit::reset();
    drop(Buffer::<u64>::with_capacity(19).unwrap());
    assert_eq!(elements(), vec![]);
    assert_eq!(released(), 1);
    assert!(audit::events().contains(&Event::Released(19 * 8, 8)));
}
#[test]
fn zero_capacity_has_no_allocator_call() {
    audit::reset();
    drop(Buffer::<u64>::with_capacity(0).unwrap());
    assert_eq!(released(), 0);
    assert_eq!(retired(), 1);
    assert_eq!(audit::live_count(), 0);
}
#[test]
fn capacity_not_length_controls_layout() {
    audit::reset();
    let mut b = Buffer::with_capacity(64).unwrap();
    b.push(1u32).unwrap();
    b.push(2).unwrap();
    drop(b);
    assert!(audit::events().contains(&Event::Released(64 * 4, 4)));
}
#[test]
fn over_aligned_layout() {
    #[repr(align(128))]
    struct Aligned;
    #[repr(align(128))]
    struct NonZero(u8);
    audit::reset();
    let mut b = Buffer::with_capacity(7).unwrap();
    b.push(NonZero(9)).ok().unwrap();
    assert_eq!(b[0].0, 9);
    drop(b);
    assert!(audit::events().contains(&Event::Released(7 * 128, 128)));
    let z = Buffer::<Aligned>::with_capacity(3).unwrap();
    drop(z);
    assert_eq!(released(), 1);
}
#[test]
fn layout_overflow_rejected_without_allocation() {
    audit::reset();
    assert!(matches!(
        Buffer::<u64>::with_capacity(usize::MAX),
        Err(AllocError::Layout)
    ));
    assert!(audit::events().is_empty());
}
#[test]
fn owned_normal() {
    audit::reset();
    drop(Owned::new(Tracer::new(0, false)).unwrap());
    assert_eq!(elements(), vec![0]);
    assert_eq!(released(), 1);
}
#[test]
fn owned_panic_releases() {
    audit::reset();
    let owner = Owned::new(Tracer::new(0, true)).unwrap();
    assert!(catch_unwind(AssertUnwindSafe(|| drop(owner))).is_err());
    assert_eq!(elements(), vec![0]);
    assert_eq!(released(), 1);
    assert_eq!(retired(), 1);
}
#[test]
fn owned_pinned_address() {
    audit::reset();
    let owner = Owned::new(Tracer::new(0, false)).unwrap().pin();
    owner.as_ref().get_ref().remember();
    drop(owner);
    assert_eq!(elements(), vec![0]);
    assert_eq!(released(), 1);
}
#[test]
fn pinned_buffer_normal() {
    audit::reset();
    let b = buffer(3, 8, None).pin();
    for e in b.as_ref().get_ref() {
        e.remember();
    }
    drop(b);
    assert_eq!(elements(), vec![0, 1, 2]);
    assert_eq!(released(), 1);
}
#[test]
fn consuming_owned_suppresses_outer_drop() {
    audit::reset();
    let value = Owned::new(Tracer::new(4, false)).unwrap().into_inner();
    assert_eq!(released(), 1);
    assert!(elements().is_empty());
    assert!(!audit::events().contains(&Event::OuterDrop));
    drop(value);
    assert_eq!(elements(), vec![4]);
}
#[test]
fn clear_unwind_can_reuse_buffer_in_rust() {
    audit::reset();
    let mut b = buffer(3, 8, Some(1));
    assert!(catch_unwind(AssertUnwindSafe(|| b.clear())).is_err());
    assert!(b.is_empty());
    assert_eq!(elements(), vec![0, 1, 2]);
    assert_eq!(released(), 0);
    b.push(Tracer::new(9, false)).unwrap();
    drop(b);
    assert_eq!(elements(), vec![0, 1, 2, 9]);
    assert_eq!(released(), 1);
}
#[test]
fn drop_at_unwind_does_not_retry_element() {
    audit::reset();
    let mut b = buffer(3, 8, Some(2));
    assert!(catch_unwind(AssertUnwindSafe(|| b.drop_last())).is_err());
    assert_eq!(b.len(), 2);
    drop(b);
    assert_eq!(elements(), vec![2, 0, 1]);
    assert_eq!(released(), 1);
}
#[test]
fn pop_moves_without_dropping_twice() {
    audit::reset();
    let mut b = buffer(2, 8, None);
    let value = b.pop().unwrap();
    drop(b);
    drop(value);
    assert_eq!(elements(), vec![0, 1]);
    assert_eq!(released(), 1);
}
#[test]
fn element_fields_drop_before_release_even_when_body_panics() {
    struct Field;
    impl Drop for Field {
        fn drop(&mut self) {
            audit::record(Event::Element(101));
        }
    }
    struct Parent {
        _field: Field,
        _nonzero: u8,
    }
    impl Drop for Parent {
        fn drop(&mut self) {
            audit::record(Event::Element(100));
            panic!("parent");
        }
    }
    audit::reset();
    let mut b = Buffer::with_capacity(2).unwrap();
    b.push(Parent {
        _field: Field,
        _nonzero: 0,
    })
    .ok()
    .unwrap();
    assert!(catch_unwind(AssertUnwindSafe(|| drop(b))).is_err());
    assert_eq!(elements(), vec![100, 101]);
    assert_eq!(released(), 1);
}
thread_local! { static ZST_COUNT: Cell<usize> = const {Cell::new(0)}; static ZST_PANIC: Cell<Option<usize>> = const {Cell::new(None)}; }
#[repr(align(64))]
#[derive(Debug)]
struct Zst;
impl Drop for Zst {
    fn drop(&mut self) {
        let i = ZST_COUNT.with(|c| {
            let i = c.get();
            c.set(i + 1);
            i
        });
        audit::record(Event::Element(i));
        if ZST_PANIC.with(|p| p.get() == Some(i)) {
            panic!("zst");
        }
    }
}
fn zst_case(panic: Option<usize>) {
    audit::reset();
    ZST_COUNT.with(|c| c.set(0));
    ZST_PANIC.with(|p| p.set(panic));
    let mut b = Buffer::with_capacity(usize::MAX).unwrap();
    for _ in 0..4 {
        b.push(Zst).unwrap();
    }
    let result = catch_unwind(AssertUnwindSafe(|| drop(b)));
    assert_eq!(result.is_err(), panic.is_some());
    assert_eq!(elements(), vec![0, 1, 2, 3]);
    assert_eq!(released(), 0);
    assert_eq!(retired(), 1);
    assert_eq!(audit::live_count(), 0);
    ZST_PANIC.with(|p| p.set(None));
}
#[test]
fn zst_all_destructors_run() {
    zst_case(None);
}
#[test]
fn zst_remaining_destructors_run_after_panic() {
    zst_case(Some(1));
}
#[test]
fn zst_permission_and_native_sized_buffer() {
    assert_eq!(std::mem::size_of::<crate::tokens::Perm<u32>>(), 0);
    assert_eq!(
        std::mem::size_of::<Buffer<u32>>(),
        3 * std::mem::size_of::<usize>()
    );
    assert_eq!(
        std::mem::size_of::<Owned<u32>>(),
        std::mem::size_of::<usize>()
    );
    assert_eq!(
        std::mem::size_of::<Option<Owned<u32>>>(),
        std::mem::size_of::<usize>()
    );
    assert_eq!(
        std::mem::size_of::<Owned<Zst>>(),
        std::mem::size_of::<usize>()
    );
    assert_eq!(
        std::mem::size_of::<Option<Owned<Zst>>>(),
        std::mem::size_of::<usize>()
    );
}

// This body has no observation trait bound. The same monomorphized source
// serves closures, foreign values and observed scalars. Rust test only.
fn native_round_trip<T>(value: T) -> T {
    let mut b = Buffer::with_capacity(2).unwrap();
    assert!(b.push(value).is_ok());
    b.pop().unwrap()
}

#[test]
fn closure_without_snapshot_is_destroyed_in_buffer() {
    audit::reset();
    let dropped = Cell::new(0);
    struct Captured<'a>(&'a Cell<usize>);
    impl Drop for Captured<'_> {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }
    let captured = Captured(&dropped);
    let callback = move || {
        let _keep_capture = &captured;
        42u32
    };
    let mut b = Buffer::with_capacity(1).unwrap();
    assert!(b.push(callback).is_ok());
    assert_eq!(b[0](), 42);
    drop(b);
    assert_eq!(dropped.get(), 1);
    assert_eq!(audit::live_count(), 0);
    assert_eq!(released(), 1);
}

#[test]
fn same_native_body_handles_closure_and_u32() {
    audit::reset();
    let input = 37;
    let callback = native_round_trip(move || input + 5);
    assert_eq!(callback(), 42);
    assert_eq!(native_round_trip(91u32), 91);
    assert_eq!(audit::live_count(), 0);
    assert_eq!(released(), 2);
}

#[test]
fn empty_type_needs_no_value_or_snapshot_to_drop_buffer() {
    enum Void {}
    audit::reset();
    let b = Buffer::<Void>::with_capacity(0).unwrap();
    drop(b);
    assert_eq!(audit::live_count(), 0);
}

#[test]
fn foreign_value_without_observation_drops_normally() {
    audit::reset();
    let mut b = Buffer::with_capacity(1).unwrap();
    b.push(std::sync::Mutex::new(7u32)).unwrap();
    drop(b);
    assert_eq!(released(), 1);
    assert_eq!(audit::live_count(), 0);
}

#[test]
fn one_word_owner_preserves_overaligned_layout() {
    #[repr(align(128))]
    #[derive(Debug)]
    struct Aligned(u8);
    audit::reset();
    let o = Owned::new(Aligned(7)).unwrap();
    assert_eq!(o.0, 7);
    drop(Some(o));
    assert!(audit::events().contains(&Event::Released(128, 128)));
}
#[test]
fn in_place_skeleton_supports_field_access() {
    struct Owner {
        p: crate::tokens::Perm<u32>,
    }
    let mut owner = Owner {
        p: crate::tokens::Perm::after_contract(),
    };
    crate::tokens::update_in_place(&mut owner.p);
    let q = crate::tokens::split_off(&mut owner.p);
    crate::tokens::join_into(&mut owner.p, q);
    crate::tokens::abandon_in_place(&mut owner.p);
}
#[test]
fn prefix_without_release_guard_leaks_until_harness_recovers() {
    audit::reset();
    let before_recovery = crate::memory::unguarded_prefix_probe(buffer(3, 8, Some(1)));
    assert_eq!(before_recovery, (vec![0, 1, 2], 1));
    assert_eq!(released(), 1);
    assert_eq!(audit::live_count(), 0);
}
```

## src/tokens.rs

```rust
//! Hand-erased typing skeletons. There is no runtime resource ledger here.
//! These do NOT validate algebra laws, instance equality, or frame proofs.
use std::marker::PhantomData;

pub struct Perm<R> {
    marker: PhantomData<R>,
}
impl<R> Perm<R> {
    pub(crate) fn after_contract() -> Self {
        Self {
            marker: PhantomData,
        }
    }
}
pub fn update_in_place<R>(_p: &mut Perm<R>) {}
pub fn split_off<R>(_p: &mut Perm<R>) -> Perm<R> {
    Perm::after_contract()
}
pub fn join_into<R>(_p: &mut Perm<R>, _q: Perm<R>) {}
pub fn abandon_in_place<R>(p: &mut Perm<R>) {
    update_in_place(p);
}
```

