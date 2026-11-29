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

