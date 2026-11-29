# Destructor cleanup and in-place permissions: spike report

Prepared 2026-11-29. Baseline `9e32a8d`, RFC 0009 on PR 30.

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
    allocation:Allocation<u32>, permission:Perm<Heap<u32>>,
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
pub mod owners;
pub mod slots;
pub mod arena;
// cases/*.lc are independent candidate fixtures, not all compiled together.
```

## locus/src/memory.lc

```locus
use super::core::*;
use locus::logic::Seq;

pub struct Ptr<T>; // candidate runtime pointer wrapper, not an authority
pub struct Allocation<T> {
    base: Ptr<T>,
    capacity: usize, // runtime data: cannot be recovered from an erased permission
}
pub struct Heap<T>; // logical resource description, conditional Snap<T> storage
#[derive(Logical)]
pub enum Slot<S: Logical> { Uninit, Init(S) }

pub logic fn whole<T:Snapshot>(a:Snap<Allocation<T>>,p:Snap<Perm<Heap<T>>>) -> Prop;
pub logic fn cells<T:Snapshot>(p:Snap<Perm<Heap<T>>>) -> Seq<Slot<Snap<T>>>;
pub logic fn prefix<T:Snapshot>(p:Snap<Perm<Heap<T>>>,n:Nat) -> Prop;
pub logic fn all_empty<T:Snapshot>(p:Snap<Perm<Heap<T>>>) -> Prop;
// whole includes the matching physical instance, provenance/layout, complete
// allocation/free authority, and exclusions required for any independent frame.
// Loans are excluded by the actual permission borrowing discipline plus authority.

pub fn destroy_in_place<T:Snapshot>(a:&Allocation<T>,p:&mut Perm<Heap<T>>,len:usize,
    owns:@whole(snap!(a),snap!(p)),initialized:@prefix(snap!(p),len)) # {
    empty:@(held(snap!(final!(p))) === Heap::<T>::empty()),
    instance:@(location(snap!(final!(p))) === location(snap!(p))),
};
// EXTRA SEMANTIC REQUIREMENT, not executable `ensures` syntax:
// if unwinding exits this primitive, all prefix elements have finished drop
// cleanup and the allocation is released. Abort/divergence has no exit guarantee.
// That behavior does not deliver a normal-return meta proof on a panic path.
// In-loan/being-dropped authority is escrowed: old descriptions are historical,
// never a license for competing access. User destructors keep their real effects.

pub fn drop_prefix_at<T:Snapshot>(a:&Allocation<T>,p:&mut Perm<Heap<T>>,len:usize,
    owns:@whole(snap!(a),snap!(p)),initialized:@prefix(snap!(p),len)) # {
    cleared:@all_empty(snap!(final!(p))),
    owns:@whole(snap!(a),snap!(final!(p))),
    instance:@(location(snap!(final!(p))) === location(snap!(p))),
};
// This initial variant drops the entire initialized prefix; all other slots were
// already empty. Normal return or exiting unwind leaves no live T in those slots.
// General subranges/truncate need a different, precise range/frame contract.

pub fn drop_at<T:Snapshot>(a:&Allocation<T>,p:&mut Perm<Heap<T>>,index:usize,
    owns:@whole(snap!(a),snap!(p)),initialized:@(cells(snap!(p)).is_init(index))) # {
    removed:@(cells(snap!(final!(p))) === cells(snap!(p)).update(index,Slot::Uninit)),
    owns:@whole(snap!(a),snap!(final!(p))),
    instance:@(location(snap!(final!(p))) === location(snap!(p))),
};
// Both partial operations preserve whole allocation authority and identity;
// the exact slot equation on drop_at also preserves every other slot.

pub fn free_in_place<T:Snapshot>(a:&Allocation<T>,p:&mut Perm<Heap<T>>,
    owns:@whole(snap!(a),snap!(p)),empty:@all_empty(snap!(p))) # {
    empty:@(held(snap!(final!(p))) === Heap::<T>::empty()),
    instance:@(location(snap!(final!(p))) === location(snap!(p))),
};
// It must reject initialized slots, a fragment, another allocation's pointer,
// an incorrect capacity/layout, or a still-live loan. Token exclusivity alone
// does not establish ownership of the whole physical allocation.

// Release/retirement is an OPERATIONAL guarantee of the physical bridge. Do not
// define `retired(a,p)` as a pure predicate of an unchanged descriptor and an
// empty permission: abandon_in_place can produce those same observations without
// freeing memory. Exposing logical release receipts would need a separate design.
```

## locus/src/owners.lc

```locus
use super::core::*;
use super::memory::*;

pub struct NativeVec<T> {
    allocation: Allocation<T>,
    permission: Perm<Heap<T>>,
    len: usize,
    owns: @whole(snap!(allocation),snap!(permission)),
    initialized: @prefix(snap!(permission),len),
}
// As in the earlier spike, conditional proof-field storage without imposing
// Snapshot on the runtime declaration remains a lowering/verification gate.

impl<T:Snapshot> Drop for NativeVec<T> {
    fn drop(&mut self) {
        let owns = self.owns;
        let initialized = self.initialized; // immutable entry evidence
        let len = self.len;
        // Taking &mut permission starts the candidate terminal context.
        // No `snap!(self)`, model capture, or whole-owner call after this point.
        destroy_in_place(&self.allocation,&mut self.permission,len,owns,initialized);
        // New field-level facts are usable on NORMAL return. Outer proof fields
        // are never restored or reread. Pointer/Perm fields have no cleanup code.
    }
}
// IMPORTANT LOWERING GATE: Rust rejects Drop impl<T:Snapshot> for a struct
// declared without that bound (E0367). The Rust probe uses unconditional Drop.
// Locus needs unconditional runtime Drop + conditional verification evidence;
// this file does not quietly assume that the current refinement rules provide it.
// There is also a semantic gate: conditional evidence may not discharge native
// resource obligations. The likely correction is a destruction/initialization
// contract independent of Snapshot, with content observation certified separately.
// Merely moving this bound to a companion trait does not prove this body valid.

pub struct NativeOwned<T> {
    allocation: Allocation<T>,
    permission: Perm<Heap<T>>,
    owns: @whole(snap!(allocation),snap!(permission)),
    initialized: @prefix(snap!(permission),1),
}
impl<T:Snapshot> Drop for NativeOwned<T> {
    fn drop(&mut self) {
        let owns = self.owns;
        let initialized = self.initialized;
        destroy_in_place(&self.allocation,&mut self.permission,1,owns,initialized);
    }
}
// Destruction moves no T; consuming into_inner may move T only when the owning
// pointer can be consumed (Pin's safe API blocks extraction for !Unpin targets).
// The executable counterpart uses ManuallyDrop; compiler-generated dismantling
// is still a proposal, not implemented by this spike.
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

// A Box-like owner using the same descriptor. It retains a capacity word in this
// probe; specialization to the statically known capacity 1 is not measured.
pub struct Owned<T> {
    allocation: Allocation<T>,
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
            allocation,
            permission: Perm::after_contract(),
        })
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
        let value = unsafe { owner.allocation.ptr.as_ptr().read() };
        let owner = &mut *owner;
        unsafe {
            free_in_place(&owner.allocation, &mut owner.permission);
        }
        value
    }
}
impl<T> Deref for Owned<T> {
    type Target = T;
    fn deref(&self) -> &T {
        unsafe { self.allocation.ptr.as_ref() }
    }
}
impl<T> DerefMut for Owned<T> {
    fn deref_mut(&mut self) -> &mut T {
        unsafe { self.allocation.ptr.as_mut() }
    }
}
impl<T> Drop for Owned<T> {
    fn drop(&mut self) {
        #[cfg(test)]
        audit::record(audit::Event::OuterDrop);
        unsafe {
            destroy_in_place(&self.allocation, &mut self.permission, 1);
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
        2 * std::mem::size_of::<usize>()
    );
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

