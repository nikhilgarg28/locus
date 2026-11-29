# Candidate Locus programs: generic permissions and resources

These are exploratory source files, not compiler-checked programs. See REPORT.md for primitive assumptions, open gates, and measured results. Proof holes are obligations, not successful proofs.

## locus/src/arena.lc

```locus
use super::resource::*;
use super::slots::*;
use locus::collections::Vec;

pub struct Arena<T> {
    items: Vec<T>,
    root: Perm<Slots>,
    shape: @(held(snap!(root)) === exactly(Vec::<T>::elements(snap!(items)).len())),
}
// Conditional well-formedness of this proof field without T:Snapshot on the
// runtime struct is an existing storage/lowering gate, not solved by Perm<R>.
pub struct Handle {
    index: usize,
    lower: Perm<Slots>,
    bound: @(held(snap!(lower)) === at_least(index+1)),
}
// No borrow of Arena is stored in Handle: push/reallocation remain possible.

#[verified]
pub fn duplicate(h:Handle) -> (a:Handle,b:Handle) # {
    same_index: @(snap!(a).index === snap!(h).index && snap!(b).index === snap!(h).index),
} {
    let Handle{index,lower,bound}=h;
    let dup=lower_dup(index+1);
    let (left,right)=split(lower,at_least(index+1),at_least(index+1),_);
    (Handle{index,lower:left,bound:_},Handle{index,lower:right,bound:_}) # { same_index:_ }
}

// Public logical identity observers avoid exposing private token fields in the
// caller's proof argument. A handle already carries identity through lower.
pub logic fn arena_id<T:Snapshot>(a:Snap<Arena<T>>) -> Loc { location(a.root) }
pub logic fn handle_arena(h:Snap<Handle>) -> Loc { location(h.lower) }
pub logic fn handle_index(h:Snap<Handle>) -> Nat { h.index.as_nat() }

// This is the read-only bound-acquisition part of get. It uses the proposed
// shared primitive and an explicit same-arena proof; no separation witness.
#[verified]
pub fn lookup_bound<T:Snapshot>(a:&Arena<T>,h:&Handle,
    same_arena:@(arena_id(snap!(a)) === handle_arena(snap!(h)))) # {
    in_range:@(handle_index(snap!(h)) < Vec::<T>::elements(snap!(a.items)).len()),
} {
    let shape=a.shape;
    let bound=h.bound;
    validate_shared(&a.root,&h.lower,same_arena);
    let in_range=lower_from_shared(Vec::<T>::elements(snap!(a.items)).len(),handle_index(snap!(h)),_);
    () # { in_range }
}

// Remaining library method body obligations, deliberately left OPEN:
// push: take the old root, push to items, prove grow(n), update/split root,
//       restore shape. Needs invariant opening / empty-slot or dismantle support.
//       Export the new handle's arena identity and preserve the arena's identity.
// get(&self,&Handle,same_arena): use lookup_bound, then certified indexing.
//       The full Locus typing/proof remains unchecked; shared compatibility
//       itself no longer needs a general separation mechanism.
// The executable Rust arena uses invariant generative brands and a private
// constructor instead. It does NOT prove this value-indexed Locus get body.
```

## locus/src/file.lc

```locus
use super::resource::*;
use locus::Opaque;

#[derive(Logical)]
pub enum FileState { Closed, Open }
pub struct FilePiece; // logical resource with protected external authority

pub struct FileOwner {
    raw: Opaque<std::fs::File>,
    access: Perm<FilePiece>,
}
// Raw snapshots to Unit. A permission may describe the handle's validity and
// identity; it does NOT make the file's contents or cursor stable under aliases.
pub logic fn is_open(f:Snap<FileOwner>) -> Prop;
pub logic fn handle_id(f:Snap<FileOwner>) -> Nat;
pub logic fn underlying_file(f:Snap<FileOwner>) -> Nat;

// Declarations specify a candidate bridge; errors are real runtime results.
pub fn open(path:&std::path::Path) -> (r:Result<FileOwner,std::io::Error>) # {
    live: @(match snap!(r) { Ok(f)=>is_open(f),Err(_)=>True }),
};

pub fn duplicate(f:&FileOwner) -> (r:Result<FileOwner,std::io::Error>) # {
    shared_file: @(match snap!(r) {
        Ok(g)=>is_open(g) && underlying_file(g) === underlying_file(snap!(f)),
        Err(_)=>True,
    }),
};
// Must NOT promise independent cursor or identical immutable file contents.

// The executable bridge first syncs; failure returns the owner. Success drops
// std::File, whose close errors are not exposed. It promises release of this
// handle, not successful POSIX close/flush under every platform error policy.
pub fn sync_then_release(f:FileOwner)
    -> (r:Result<(),(FileOwner,std::io::Error)>) # {
    retry: @(match snap!(r) { Ok(_)=>True,Err((g,_))=>is_open(g) && handle_id(g) === handle_id(snap!(f)) }),
};

#[verified]
pub fn close_or_keep(f:FileOwner) -> (r:Result<(),FileOwner>) # {
    retry: @(match snap!(r) {Ok(_)=>True,Err(g)=>is_open(g)}),
} {
    match sync_then_release(f) {
        Ok(())=>Ok(()) # {retry:_},
        Err((still_open,_error))=>Err(still_open) # {retry:_},
    }
}
// OPEN: describe precise IO error/cancellation outcomes and unsafe/native escape.
// Rejected semantic candidate: generic update(Closed,Open) authorizes read(fd).
// The finite algebra explicitly exhibits that update WITHOUT opening a file.
```

## locus/src/lib.lc

```locus
// Prospective Locus crate. No Locus compiler has checked these programs.
// No meta inputs and no new resource sort: Perm<R> is an ordinary runtime type.
// Semicolon-only primitive declarations describe CANDIDATE trusted contracts;
// they are not approved axioms or an assertion that these declarations compile.
// Proof holes `_` are obligations, NOT claims that today's proof search solves them.
pub mod resource;
pub mod slots;
pub mod memory;
pub mod arena;
pub mod file;
pub mod protected;
```

## locus/src/memory.lc

```locus
use super::resource::*;
use locus::logic::{Seq, Maybe};

// Logical initialized/uninitialized state. Snap<T> is the precise observation;
// T's Model is neither required nor sufficient for memory correspondence.
#[derive(Logical)]
pub enum Slot<S: Logical> { Uninit, Init(S) }
pub struct Ptr<T>; // runtime pointer; copied addresses grant no authority
pub struct AllocationId; // logical, provenance-aware identity; not a bare address
pub struct HeapPiece<T>; // logical resource: disjoint slot authority + free right
// OPEN: typed versus heterogeneous heap algebra and authoritative correspondence.

pub struct Region<T> {
    ptr: Ptr<T>,
    len: usize,
    cap: usize,
    permission: Perm<HeapPiece<T>>,
}
// No Snapshot/Model bound on the runtime declaration. Conditional ghost storage
// is a lowering gate where HeapPiece<T>'s description includes Snap<T>.

pub logic fn cells<T: Snapshot>(r: Snap<Region<T>>) -> Seq<Slot<Snap<T>>>;
pub logic fn initialized<T: Snapshot>(r: Snap<Region<T>>,i:Nat) -> Prop {
    exists |v:Snap<T>| cells(r).get(i) === Maybe::Some(Slot::Init(v))
}

// CANDIDATE memory bridge contracts: assume one correct correspondence model.
// Runtime alloc failures, pointer/permission matching and deallocation authority
// must be specified separately; no generic create can authorize Ptr access.
pub fn take<T:Snapshot>(r:&mut Region<T>,i:usize,p:@initialized(snap!(r),i))
    -> (x:T) # {
    old_value: @(cells(snap!(r)).get(i) === Maybe::Some(Slot::Init(snap!(x)))),
    removed: @(cells(snap!(final!(r))) === cells(snap!(r)).update(i,Slot::Uninit)),
};

pub fn write<T:Snapshot>(r:&mut Region<T>,i:usize,x:T,
    vacant:@(cells(snap!(r)).get(i) === Maybe::Some(Slot::Uninit))) # {
    written: @(cells(snap!(final!(r))) === cells(snap!(r)).update(i,Slot::Init(snap!(x)))),
};

// A concrete proof-program client: move one element between distinct owned
// regions. Runtime moves, not cloning, preserve its full snapshot.
#[verified]
pub fn transfer<T:Snapshot>(src:&mut Region<T>,dst:&mut Region<T>,i:usize,j:usize,
    occupied:@initialized(snap!(src),i),
    vacant:@(cells(snap!(dst)).get(j) === Maybe::Some(Slot::Uninit))) # {
    moved: @(cells(snap!(final!(dst))).get(j) === cells(snap!(src)).get(i)),
    removed: @(cells(snap!(final!(src))).get(i) === Maybe::Some(Slot::Uninit)),
} {
    let x # { old_value, removed } = take(src,i,occupied);
    write(dst,j,x,vacant);
    () # { moved: _, removed: _ }
}

// An escaped &mut T lends the initialized VALUE, not Slot<T> or Maybe<T>.
// Lending a slot would permit a caller to replace it with Uninit.
pub fn borrow_mut<T:Snapshot>(r:&mut Region<T>,i:usize,p:@initialized(snap!(r),i))
    -> (x:&mut T) # {
    initial: @(cells(snap!(r)).get(i) === Maybe::Some(Slot::Init(snap!(x)))),
    restored: @(cells(snap!(final!(r))) === cells(snap!(r)).update(i,Slot::Init(snap!(final!(x))))),
};

// Two loans are a deliberate OPEN interface gate. The desired equation is
// old.update(i,Init(snap!(final!(a)))).update(j,Init(snap!(final!(b)))), i != j.
// Rust checks the corresponding lifetime encoding. Locus has no accepted
// general rule here for restoring all enclosing invariants and simultaneous loans.
```

## locus/src/protected.lc

```locus
use super::resource::*;

// Native Mutex can hold a sealed value with a non-Copy permission. That fact
// alone does not give an invariant-opening protocol or a poison recovery law.
pub struct AccountPair<R:Resource> {
    left: u64,
    right: u64,
    access: Perm<R>,
    balance: @(left + right === 100),
}

// Intentionally blocked target program, not an accepted Locus implementation:
// let mut guard = mutex.lock()?;
// guard.left = 20;      // temporarily violates balance
// may_panic();          // std Mutex poisons and unlocks
// guard.right = 80;
//
// CORRECTION after Claude's review: the direct assignment above is ALREADY
// REJECTED by contracts.invariants.assignment. For AccountPair with balance as
// a proof field, ordinary replacement must prove the new invariant; admitted
// acquisition obeys contracts.invariants.acquisition-unwind. Thus recovery of
// an observable AccountPair gives a valid AccountPair, under the existing
// library/unsafe boundary assumptions. No new poison rule is needed for it.
// The Rust probe stores an ordinary tuple with no Locus balance proof field.
// It explains the need for those restrictions, not a hole in accepted rules.
// A lock invariant about an external resource or relation NOT represented by
// the protected value's proof fields still needs a separate opening protocol.
//
// A safe restricted client increments a plain counter while holding its guard.
// It demonstrates transporting the resource, not verifying an invariant protocol.
// First-order shared invariants and atomics remain separate design work.
```

## locus/src/resource.lc

```locus
// Generic descriptions are ordinary logical data. Live Perm values are not.
pub trait Resource: Logical {
    logic fn empty() -> Self;
    logic fn join(a: Self, b: Self) -> Self;
    logic fn valid(a: Self) -> Prop;
    logic fn unit(a: Self) -> @(Self::join(a, Self::empty()) === a);
    logic fn comm(a: Self, b: Self) -> @(Self::join(a,b) === Self::join(b,a));
    logic fn assoc(a: Self, b: Self, c: Self)
        -> @(Self::join(Self::join(a,b),c) === Self::join(a,Self::join(b,c)));
    logic fn valid_empty() -> @Self::valid(Self::empty());
    logic fn valid_part(a: Self, b: Self, p: @Self::valid(Self::join(a,b)))
        -> @Self::valid(a);
}

// Private, generative identity. Representation/creation is a primitive gate.
// A Nat from mint() does not supply the required freshness guarantee.
#[derive(Logical)]
pub struct Loc { serial: Nat } // private representation; not a runtime handle

pub struct Perm<R: Resource> {
    instance: Loc, // logical field, erased; R is fixed by Perm's type
    piece: R,        // logical field, erased
}
// No Copy, Clone, Default, public constructor, or destructor. Runtime size is zero.
// Compiler-generated snapshots remain closed. These are free observers, not
// user implementations or inherent methods on generated snapshot types.
pub logic fn location<R: Resource>(p: Snap<Perm<R>>) -> Loc { p.instance }
pub logic fn held<R: Resource>(p: Snap<Perm<R>>) -> R { p.piece }

pub logic fn permits_update<R: Resource>(old: R, new: R) -> Prop {
    forall |frame: R| R::valid(R::join(old,frame)) ==> R::valid(R::join(new,frame))
}

// CANDIDATE foundational interface; these operations need one resource
// soundness theorem. They are not definable merely by constructing private Perm.
pub fn create<R: Resource>(piece: R, valid: @R::valid(piece)) -> (p: Perm<R>) # {
    description: @(held(snap!(p)) === piece),
};
// ADDITIONAL semantic requirement: location(p) is fresh globally. The signature
// above alone does not express that requirement. This is an open trust gate.

pub fn split<R: Resource>(p: Perm<R>, a: R, b: R,
    parts: @(held(snap!(p)) === R::join(a,b))) -> (left: Perm<R>, right: Perm<R>) # {
    same_instance: @(location(snap!(left)) === location(snap!(p))
                 && location(snap!(right)) === location(snap!(p))),
    pieces: @(held(snap!(left)) === a && held(snap!(right)) === b),
};

pub fn join<R: Resource>(a: Perm<R>, b: Perm<R>,
    instance: @(location(snap!(a)) === location(snap!(b)))) -> (p: Perm<R>) # {
    description: @(location(snap!(p)) === location(snap!(a))
        && held(snap!(p)) === R::join(held(snap!(a)),held(snap!(b)))),
};

pub fn update<R: Resource>(p: Perm<R>, next: R,
    allowed: @permits_update(held(snap!(p)),next)) -> (q: Perm<R>) # {
    description: @(location(snap!(q)) === location(snap!(p)) && held(snap!(q)) === next),
};

// Owned validation avoids the alias hole and returns the exact holdings.
pub fn validate_owned<R: Resource>(a: Perm<R>, b: Perm<R>,
    instance: @(location(snap!(a)) === location(snap!(b))))
    -> (aa: Perm<R>, bb: Perm<R>) # {
    restored: @(snap!(aa) === snap!(a) && snap!(bb) === snap!(b)),
    compatible: @R::valid(R::join(held(snap!(a)),held(snap!(b)))),
};

// A strong borrowed version can require two &mut tokens, even though it changes
// no state. Rust then rejects aliasing. Keep it for unconditional composition.
pub fn validate_exclusive<R: Resource>(a: &mut Perm<R>, b: &mut Perm<R>,
    instance: @(location(snap!(a)) === location(snap!(b)))) # {
    compatible: @R::valid(R::join(held(snap!(a)),held(snap!(b)))),
    unchanged: @(snap!(final!(a)) === snap!(a) && snap!(final!(b)) === snap!(b)),
};

// Claude's proposed weaker read-only interface (not an adopted primitive).
// Both operands must reference actual live tokens with stable entry descriptions.
// Distinct holdings give validity; two aliases give identical descriptions.
pub fn validate_shared<R: Resource>(a: &Perm<R>, b: &Perm<R>,
    instance: @(location(snap!(a)) === location(snap!(b)))) # {
    compatible_or_same: @(R::valid(R::join(held(snap!(a)),held(snap!(b))))
                        || held(snap!(a)) === held(snap!(b))),
};
// No identity test runs. This supplies a disjunction, not which case occurred.
// Equal descriptions do not establish aliasing: distinct halves may be equal.
// The UNCONDITIONAL shared conclusion remains refuted by validate_shared(&p,&p).
```

## locus/src/slots.lc

```locus
use super::resource::*;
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
