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

