# Annotated target Locus workload

Candidate sources; not compiled or kernel-checked.

## locus/cases/forge_current_content.open.lc

```locus
// Required rejection, NOT established by the candidate layout. Unlike the pure
// logic case, this is a runtime fn returning a runtime non-Copy token.
use crate::storage::*;
use locus::permissions::Loc;
fn forge<T:StableSnapshot>(id:Loc,cells:Contents<Snap<T>>) -> ContentToken<T> {
    ContentToken {instance:id,cells}
}
// The struct in storage.lc currently permits this in its defining crate.
// Even matching a real instance and its initialization pattern doesn't prove
// agreement with bytes. Before the bridge schemas can become callable, creation
// and mutation need authenticated transitions or a checked correspondence
// invariant that this construction cannot satisfy. Privacy alone is insufficient.
```

## locus/cases/frozen_data_not_authority.lc

```locus
// Candidate reject: an arbitrary typed sequence cannot manufacture a live token.
use crate::storage::*;
logic fn forge<T:StableSnapshot>(s:Contents<Snap<T>>) -> ContentToken<T> {
    _ // ContentToken is runtime authority/state with private construction,
      // not logical data produced by copying a frozen observation.
}
```

## locus/cases/negative_alias.lc

```locus
// Candidate reject: aliases do not hide the negative dependency.
use crate::storage::Contents;
type Hidden=Contents<Snap<Bad>>;
struct Bad { f:logic fn(Hidden)->Nat }
```

## locus/cases/negative_associated.lc

```locus
// Candidate reject after normalizing the associated type; metadata is required.
use crate::storage::Contents;
trait Family {type Out:Logical;}
struct Alias;
impl Family for Alias {type Out=Contents<Snap<Bad>>;}
struct Bad {f:logic fn(<Alias as Family>::Out)->Nat}
// If normalization is unavailable, defer/reject the capability; do not certify it
// just because the runtime carrier is a nonrecursive zero-sized Rust struct.
```

## locus/cases/negative_deferred.lc

```locus
// Candidate reject: normalization must recover the source logical dependency.
use crate::storage::ContentToken;
struct Bad {f:logic fn(Snap<ContentToken<Bad>>)->Nat}
// DeferredContents<Bad> may look harmless to rustc, but expands to typed contents
// of Snap<Bad> for logical checking. Inspecting only marker layouts misses this.
```

## locus/cases/negative_direct.lc

```locus
// Candidate reject by existing strict positivity of generated snapshots.
use crate::storage::Contents;
struct Bad { f:logic fn(Contents<Snap<Bad>>)->Nat }
// Snap<Bad> occurs inside a function parameter after capture-family expansion.
```

## locus/cases/negative_double_domain.lc

```locus
// Candidate reject: strict positivity is stronger than net covariance.
struct Bad {f:logic fn(logic fn(Snap<Bad>)->Nat)->Nat}
```

## locus/cases/pending_contents.lc

```locus
// Candidate reject: explicit typed state still obeys the pending-final rule.
use crate::{storage::*,bridge::*};
use locus::permissions::{Perm,location};
fn bad(a:&Allocation<u32>,p:&mut Perm<Shape>,c:&mut ContentToken<u32>,
    owns:@whole(snap!(a),snap!(p)),live:@initialized(snap!(p),0),
    binding:@(snap!(c.instance) === location(snap!(p)))) {
    let r=<Bridge as ObservedMemory<u32>>::borrow_mut(a,p,c,0,owns,live,binding);
    let future=logic!{snap!(final!(c)).cells}; // pending value outside a proof
    *r=7;
}
```

## locus/cases/unbounded_drop.lc

```locus
// Candidate accept without Snapshot/Model on T; proof checking remains undone.
use crate::owner::NativeOwner;
fn discard<T>(owner:NativeOwner<T>){drop(owner);}
fn discard_callback<F:Fn()->u32>(owner:NativeOwner<F>){discard(owner);}
```

## locus/src/bridge.lc

```locus
use super::storage::*;
use locus::permissions::{Perm,location};
// All declarations remain proposed physical-bridge SCHEMAS, not active trust.
// These schemas REQUIRE an authenticated correspondence mechanism not yet
// present in storage.lc's illustrative layout. Matching an instance is not
// sufficient. Neither public callers nor the defining crate may manufacture
// current content from an arbitrary Contents<S>. See the open forgery case.

pub struct Bridge;
pub trait BaseMemory<T> {
    fn write(a:&Allocation<T>,p:&mut Perm<Shape>,c:&mut ContentToken<T>,i:usize,x:T,
        owns:@whole(snap!(a),snap!(p)),empty:@vacant(snap!(p),i),
        binding:@(snap!(c.instance) === location(snap!(p)))) # {
        owns:@whole(snap!(a),snap!(final!(p))),
        shape:@(initialization(snap!(final!(p))) === initialization(snap!(p)).update(i,Init::Init)),
        instance:@(location(snap!(final!(p))) === location(snap!(p))),
        binding:@(snap!(final!(c).instance) === location(snap!(p))),
    };
    fn borrow_mut<'a>(a:&'a Allocation<T>,p:&'a mut Perm<Shape>,c:&'a mut ContentToken<T>,i:usize,
        owns:@whole(snap!(a),snap!(p)),live:@initialized(snap!(p),i),
        binding:@(snap!(c.instance) === location(snap!(p)))) -> (r:&'a mut T) # {
        owns:@whole(snap!(a),snap!(final!(p))),
        shape:@(initialization(snap!(final!(p))) === initialization(snap!(p))),
        instance:@(location(snap!(final!(p))) === location(snap!(p))),
        binding:@(snap!(final!(c).instance) === location(snap!(p))),
    };
}
// Partial FINAL field capture above is an elaboration test: observing the final
// instance field must not demand Snapshot of the unobservable rest of c<T>.

pub trait ObservedMemory<T:StableSnapshot> refines BaseMemory<T> {
    fn write(a:&Allocation<T>,p:&mut Perm<Shape>,c:&mut ContentToken<T>,i:usize,x:T,
        owns:@whole(snap!(a),snap!(p)),empty:@vacant(snap!(p),i),
        binding:@(snap!(c.instance) === location(snap!(p)))) # {
        contents:@(snap!(final!(c)).cells === snap!(c).cells.update(i,Slot::Init(snap!(x)))),
    };
    fn borrow_mut<'a>(a:&'a Allocation<T>,p:&'a mut Perm<Shape>,c:&'a mut ContentToken<T>,i:usize,
        owns:@whole(snap!(a),snap!(p)),live:@initialized(snap!(p),i),
        binding:@(snap!(c.instance) === location(snap!(p)))) -> (r:&'a mut T) # {
        contents:@(snap!(final!(c)).cells === snap!(c).cells.update(i,Slot::Init(snap!(final!(r))))),
    };
}
// The same native methods have conditional certificates. No conditional fact
// discharges a native resource precondition. During a returned loan both p/c
// are suspended; prior snapshots are historical only. Final typed state stays
// inside proofs. Its completion is a logical bridge transition, never a guard's
// destructor or a user assignment of pending data. Implementation remains open.

pub fn destroy_in_place<T>(a:&Allocation<T>,p:&mut Perm<Shape>,len:usize,
    owns:@whole(snap!(a),snap!(p)),live:@prefix(snap!(p),len)) # {
    empty:@(initialization(snap!(final!(p))).all_uninit()),
};
// Actual bridge additionally consumes/retires whole authority and deallocates
// after dropping the prefix, including on an exiting unwind. Shape alone is NOT
// a deallocation receipt. No content token/snapshot bound is required to destroy.
```

## locus/src/frozen_function.lc

```locus
use locus::logic::Seq;
// Ordinary higher-order logical code over EXPLICIT frozen data. Indexing uses a
// proof/bounds guard; no hidden runtime state or future observation is consulted.
logic fn reader(saved:Seq<Nat>) -> logic fn(Nat)->Nat {
    |i:Nat| if i < saved.len() {saved.at(i,_)+1} else {0}
}
struct Payload { f:logic fn(Nat)->Nat }
fn wrap_saved(saved:Seq<Nat>) -> Payload {Payload{f:logic!{reader(saved)}}}
// Later changes to the source runtime collection do not mutate saved. Payload
// may be stored using the conditional typed-content bridge. No recursive type
// occurs: its function accepts Nat, not its own typed content snapshot.
// This file assumes the existing logical lambda spelling/elaboration; it is not
// a tested frontend. Explicit proof holes are obligations, not admitted axioms.
```

## locus/src/lib.lc

```locus
// Unchecked candidate workload, separate from the executable Rust crate.
pub mod storage;
pub mod bridge;
pub mod owner;
pub mod frozen_function;
```

## locus/src/owner.lc

```locus
use super::{storage::*,bridge::*};
use locus::permissions::{Perm,location};
pub struct NativeOwner<T> {
    allocation:Allocation<T>,
    shape:Perm<Shape>,
    content:ContentToken<T>,
    len:usize,
    owns:@whole(snap!(allocation),snap!(shape)),
    initialized:@prefix(snap!(shape),len),
    binding:@(snap!(content.instance) === location(snap!(shape))),
}
impl<T> Drop for NativeOwner<T> {
    fn drop(&mut self) {
        let owns=self.owns;let live=self.initialized;let len=self.len;
        destroy_in_place(&self.allocation,&mut self.shape,len,owns,live);
        // Whole-owner observations are now forbidden by the candidate terminal
        // rule. The content token is discarded as a field; its frozen logical
        // values need no runtime destructor. No generic content capture occurs.
    }
}
impl<T:StableSnapshot> NativeOwner<T> {
    pub fn observe(&self) # {
        cells:Contents<Snap<T>>,
        shape:@erases_to(cells,initialization(snap!(self.shape))),
    } {
        let saved=snap!(self.content);
        () # {cells:saved.cells,shape:_}
        // The hole still owes a derivable conditional correspondence invariant.
        // Merely adding the field does not establish it. Its storage/source
        // annotation is the existing conditional-invariant gate, not new trust.
    }
}
// Generic push/loops need conditional internal proof/ghost annotations, outside
// the first milestone's meta-only allowance. They are deliberately not claimed
// solved by a Rust carrier or by this single observer.
```

## locus/src/storage.lc

```locus
use locus::logic::Seq;
use locus::permissions::{Loc, Perm, Resource};

#[derive(Logical)]
pub enum Init { Uninit, Init }
#[derive(Logical)]
pub enum Slot<S:Logical> { Uninit, Init(S) }
// Ordinary typed data. No name/version can be looked up in a global function.
pub type Contents<S:Logical> = Seq<Slot<S>>;

// INCOMPLETE LAYOUT ONLY: this ordinary struct does NOT authenticate content.
// Its defining crate can construct arbitrary cells even with private fields.
// The final API must add the protected bridge/correspondence mechanism before
// any contract may treat this layout as a certificate of current memory.
pub struct ContentToken<T> {
    pub(crate) instance: Loc,
    pub(crate) cells: Contents<Snap<T>>,
}
// CONDITIONAL-STORAGE GATE: cells is well formed when T:Snapshot; the proposed
// persistent CURRENT-content certificate additionally requires StableSnapshot.
// Runtime lowering writes a nominal, bound-free DeferredContents<T> marker;
// logical capture under the bound normalizes it to Contents<Snap<T>>.
// This is not a user-defined snapshot or a third semantic equality.
// See cases/forge_current_content.open.lc for the missing construction gate.
// The token is runtime, non-Copy/non-Clone, and zero-sized after erasure.
// No Snapshot of the WHOLE token is needed to capture its instance field.

// Candidate designated descriptors, no pointee observation in their capture.
pub use locus::memory::candidate::{Allocation, Shape};
pub logic fn initialized(p:Snap<Perm<Shape>>,i:Nat) -> Prop;
pub logic fn vacant(p:Snap<Perm<Shape>>,i:Nat) -> Prop;
pub logic fn prefix(p:Snap<Perm<Shape>>,len:Nat) -> Prop;
pub logic fn whole<T>(a:Snap<Allocation<T>>,p:Snap<Perm<Shape>>) -> Prop;
pub logic fn initialization(p:Snap<Perm<Shape>>) -> Seq<Init>;
pub logic fn erases_to<S:Logical>(c:Contents<S>,shape:Seq<Init>) -> Prop;
// erases_to just maps Uninit->Uninit and Init(value)->Init. It does NOT establish
// that typed data describes the real bytes or belongs to this allocation.
```
