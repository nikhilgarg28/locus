# Permissioned Cell: annotated Locus sources

Candidate workload, not parsed or proof-checked. See [README.md](README.md) for
bridge, conditional-storage and export gates. These sources have no executable
dependency on the Rust spike.

## src/bridge.lc

```locus
// PROPOSED INTERFACE SCHEMAS, not active trusted declarations.
// These prospective library types do not exist yet. Neither has a public
// constructor. CellPermit<T> owns an authenticated exclusive content fragment
// at the CellSlot<T>'s instance. Its physical authority stays in the bridge.
// Both types are nameable without T: Snapshot/Model/StableSnapshot.
// CellPermit has a sealed full-holding invariant. The underlying fragment is
// not exposed for generic abandonment/update while retaining this wrapper.
pub use locus::cell_bridge::{CellSlot, CellPermit};
use locus::{Maybe, Snapshot, StableSnapshot};

// Conditional representation interface; not a location -> payload lookup.
// A snapshot contains explicit frozen typed content. Empty hypothetical pieces
// must return None: we cannot invent a Snap<T> for an uninhabited T.
// This interface's implementation and conditional normalization remain gates.
pub trait FrozenCellContent<T: StableSnapshot>: Snapshot {
    logic fn content(s: Snap<Self>) -> Maybe<Snap<T>>;
}

pub logic fn content<T: StableSnapshot>(s: Snap<CellPermit<T>>) -> Maybe<Snap<T>> {
    <CellPermit<T> as FrozenCellContent<T>>::content(s)
}

pub struct Bridge;

// .instance denotes a protected, immutable base field, visible to this library
// module. It is NOT a public writable field or an implementable identity trait.
// Capturing it must not require the conditional snapshot of the entire token.
// Export/elaboration of this base projection is explicitly still a gate.
pub trait BaseCellBridge<T> {
    fn new(x: T) -> (out: (CellSlot<T>, CellPermit<T>)) # {
        bound: @(snap!(out.0.instance) === snap!(out.1.instance)),
    };
    fn get(c: &CellSlot<T>, p: &CellPermit<T>,
        bound: @(snap!(c.instance) === snap!(p.instance))) -> T where T: Copy;
    fn replace(c: &CellSlot<T>, p: &mut CellPermit<T>, x: T,
        bound: @(snap!(c.instance) === snap!(p.instance))) -> T # {
        bound: @(snap!(c.instance) === snap!(final!(p).instance)),
    };
    fn into_inner(c: CellSlot<T>, p: CellPermit<T>,
        bound: @(snap!(c.instance) === snap!(p.instance))) -> T;
}

// Stronger evidence for THE SAME methods, never a second runtime implementation.
// The identity proof is a native requirement too; conditional contents cannot
// justify it. All successful new/live permit pairs have a full fragment, so
// actual content is Some, even though the observer handles hypothetical Empty.
pub trait ObservedCellBridge<T: StableSnapshot> refines BaseCellBridge<T> {
    fn new(x: T) -> (out: (CellSlot<T>, CellPermit<T>)) # {
        stored: @(content(snap!(out.1)) === Maybe::Some(snap!(x))),
    };
    fn get(c: &CellSlot<T>, p: &CellPermit<T>,
        bound: @(snap!(c.instance) === snap!(p.instance))) -> (r: T) # {
        read: @(content(snap!(p)) === Maybe::Some(snap!(r))),
    } where T: Copy;
    fn replace(c: &CellSlot<T>, p: &mut CellPermit<T>, x: T,
        bound: @(snap!(c.instance) === snap!(p.instance))) -> (old: T) # {
        previous: @(content(snap!(p)) === Maybe::Some(snap!(old))),
        stored: @(content(snap!(final!(p))) === Maybe::Some(snap!(x))),
    };
    fn into_inner(c: CellSlot<T>, p: CellPermit<T>,
        bound: @(snap!(c.instance) === snap!(p.instance))) -> (r: T) # {
        read: @(content(snap!(p)) === Maybe::Some(snap!(r))),
    };
}

// TRUST OBLIGATION, not a theorem supplied by these declarations:
// new/get/replace/into_inner preserve physical correspondence, authenticity,
// identity and lifetime validity. replace invokes no payload destructor. Native
// slot destruction drops the payload once and retires the physical binding;
// a leftover token cannot access a destroyed slot. A token's old observations
// remain historical. Arbitrary logical construction cannot create this authority.
```

## src/cell.lc

```locus
use crate::bridge::{BaseCellBridge, ObservedCellBridge, Bridge, CellSlot, CellPermit, content};
use locus::{Maybe, StableSnapshot};

// No bound on T. The slot owns the real std::cell::Cell<T>; the permission is
// external. Current payloads are NOT included in this cell's snapshot/model.
// No Deref/AsRef<Cell<T>>, public raw field, or native mutation callback.
pub struct Cell<T> { slot: CellSlot<T> }

pub trait BaseCell<T> {
    fn new(x: T) -> (out: (Cell<T>, CellPermit<T>)) # {
        bound: @(snap!(out.0.slot.instance) === snap!(out.1.instance)),
    };
    fn get(&self, p: &CellPermit<T>,
        bound: @(snap!(self.slot.instance) === snap!(p.instance))) -> T where T: Copy;
    fn replace(&self, p: &mut CellPermit<T>, x: T,
        bound: @(snap!(self.slot.instance) === snap!(p.instance))) -> T # {
        bound: @(snap!(self.slot.instance) === snap!(final!(p).instance)),
    };
    fn into_inner(self, p: CellPermit<T>,
        bound: @(snap!(self.slot.instance) === snap!(p.instance))) -> T;
}

pub trait ObservedCell<T: StableSnapshot> refines BaseCell<T> {
    fn new(x: T) -> (out: (Cell<T>, CellPermit<T>)) # {
        stored: @(content(snap!(out.1)) === Maybe::Some(snap!(x))),
    };
    fn get(&self, p: &CellPermit<T>,
        bound: @(snap!(self.slot.instance) === snap!(p.instance))) -> (r: T) # {
        read: @(content(snap!(p)) === Maybe::Some(snap!(r))),
    } where T: Copy;
    fn replace(&self, p: &mut CellPermit<T>, x: T,
        bound: @(snap!(self.slot.instance) === snap!(p.instance))) -> (old: T) # {
        previous: @(content(snap!(p)) === Maybe::Some(snap!(old))),
        stored: @(content(snap!(final!(p))) === Maybe::Some(snap!(x))),
    };
    fn into_inner(self, p: CellPermit<T>,
        bound: @(snap!(self.slot.instance) === snap!(p.instance))) -> (r: T) # {
        read: @(content(snap!(p)) === Maybe::Some(snap!(r))),
    };
}

// Candidate conditional-implementation spelling follows the refinement study.
// One runtime body is checked natively for EVERY T and again under StableSnapshot.
// The stronger bound below belongs to evidence, not the native method surface.
// Native checks establish identity requirements independently of typed contents.
impl<T: StableSnapshot> ObservedCell<T> for Cell<T> {
    fn new(x: T) -> (out: (Self, CellPermit<T>)) # {
        bound: @(snap!(out.0.slot.instance) === snap!(out.1.instance)),
        stored: @(content(snap!(out.1)) === Maybe::Some(snap!(x))),
    } {
        let (slot, p) = <Bridge as ObservedCellBridge<T>>::new(x);
        (Self { slot }, p) # { bound: _, stored: _ }
    }

    fn get(&self, p: &CellPermit<T>,
        bound: @(snap!(self.slot.instance) === snap!(p.instance))) -> (r: T) # {
        read: @(content(snap!(p)) === Maybe::Some(snap!(r))),
    } where T: Copy {
        let r = <Bridge as ObservedCellBridge<T>>::get(&self.slot, p, bound);
        r # { read: _ }
    }

    fn replace(&self, p: &mut CellPermit<T>, x: T,
        bound: @(snap!(self.slot.instance) === snap!(p.instance))) -> (old: T) # {
        bound: @(snap!(self.slot.instance) === snap!(final!(p).instance)),
        previous: @(content(snap!(p)) === Maybe::Some(snap!(old))),
        stored: @(content(snap!(final!(p))) === Maybe::Some(snap!(x))),
    } {
        let old = <Bridge as ObservedCellBridge<T>>::replace(&self.slot, p, x, bound);
        old # { bound: _, previous: _, stored: _ }
    }

    fn into_inner(self, p: CellPermit<T>,
        bound: @(snap!(self.slot.instance) === snap!(p.instance))) -> (r: T) # {
        read: @(content(snap!(p)) === Maybe::Some(snap!(r))),
    } {
        let r = <Bridge as ObservedCellBridge<T>>::into_inner(self.slot, p, bound);
        r # { read: _ }
    }
}

// Base convenience method: no Snapshot/Model bound, no extra physical trust.
// This does NOT promise rollback. The new value is installed before old drops.
// The identity requirement cannot simply disappear in a plain Rust export.
impl<T> Cell<T> {
    pub fn set(&self, p: &mut CellPermit<T>, x: T,
        bound: @(snap!(self.slot.instance) === snap!(p.instance))) # {
        bound: @(snap!(self.slot.instance) === snap!(final!(p).instance)),
    } {
        let old = <Self as BaseCell<T>>::replace(self, p, x, bound);
        drop(old);
        () # { bound: _ }
    }
}
```

## src/clients.lc

```locus
use crate::bridge::{CellPermit, content};
use crate::cell::{BaseCell, ObservedCell, Cell};
use locus::{Maybe, Nat, StableSnapshot};

// Core acceptance workload: two shared handles; permission is exclusively
// borrowed for the write, then shared for the read. No mutable cell handle.
pub fn last_write() -> (r: u32) # { seven: @(r === 7) } {
    let (c, mut p) # { bound: b, stored: initial } =
        <Cell<u32> as ObservedCell<u32>>::new(3);
    let left = &c;
    let right = &c;
    let old # { bound: b, stored: written, previous: previous } =
        <Cell<u32> as ObservedCell<u32>>::replace(left, &mut p, 7, b);
    let r # { read: read } = <Cell<u32> as ObservedCell<u32>>::get(right, &p, b);
    // OPEN proof completion: written and read give Some(snap!(r)) ===
    // Some(snap!(7_u32)). Constructor injectivity gives Nat32 sameness;
    // u32's model function transports that equality to the Nat result contract.
    // `_` is an obligation, not an assertion that linear search solves it.
    r # { seven: _ }
}

// Logical computations take FROZEN observations as explicit arguments. This
// function cannot look up current memory by cell ID and cannot create a permit.
pub logic fn observed_u32(s: Snap<CellPermit<u32>>) -> Maybe<Nat> {
    match content(s) {
        Maybe::None => Maybe::None,
        Maybe::Some(bits) => Maybe::Some(u32::model(bits)),
    }
}

pub fn historical() -> (old: u32) # { three: @(old === 3) } {
    let (c, mut p) # { bound: b, stored: initial } =
        <Cell<u32> as ObservedCell<u32>>::new(3);
    let before = snap!(p); // ghost checkpoint; no logic! block required
    let old # { bound: b, previous: previous, stored: written } =
        <Cell<u32> as ObservedCell<u32>>::replace(&c, &mut p, 7, b);
    let historical: @(observed_u32(before) === Maybe::Some(3)) = _;
    // There is no fact saying the CURRENT p still contains 3.
    old # { three: _ }
}

// The native view requires neither Copy nor any observation trait. This is a
// move, not a clone; it should accept borrowed payloads, closures and foreign T.
pub fn replace_and_consume<T>(x: T, y: T) -> (T, T) {
    let (c, mut p) # { bound: b } = <Cell<T> as BaseCell<T>>::new(x);
    let old # { bound: b } = <Cell<T> as BaseCell<T>>::replace(&c, &mut p, y, b);
    let current = <Cell<T> as BaseCell<T>>::into_inner(c, p, b);
    (old, current)
}

pub fn replace_exact<T: StableSnapshot>(x: T, y: T) -> (out: (T, T)) # {
    first: @(snap!(out.0) === snap!(x)),
    second: @(snap!(out.1) === snap!(y)),
} {
    let (c, mut p) # { bound: b, stored: initial } =
        <Cell<T> as ObservedCell<T>>::new(x);
    let old # { bound: b, previous: previous, stored: written } =
        <Cell<T> as ObservedCell<T>>::replace(&c, &mut p, y, b);
    let current # { read: read } = <Cell<T> as ObservedCell<T>>::into_inner(c, p, b);
    // OPEN: same Some-injectivity proof, with no numerical automation needed.
    (old, current) # { first: _, second: _ }
}
```

## src/lib.lc

```locus
// Candidate stdlib source workload. No compiler has checked these programs.
pub mod bridge;
pub mod cell;
pub mod clients;
```

## cases/forged-content.lc

```locus
// EXPECTED REJECTION: CellPermit is authenticated, not a record clients or
// ordinary verified wrapper code can construct by choosing instance/contents.
use crate::bridge::CellPermit;
fn forge<T>() -> CellPermit<T> {
    CellPermit { instance: arbitrary_instance(), contents: arbitrary_contents() }
}
// Also reject a generic create token at a fresh, unrelated resource instance
// where the operation requires the physical cell's protected full fragment.
```

## cases/stale-current-content.lc

```locus
// EXPECTED REJECTION. Old snapshots are historical, not current authority.
use crate::cell::{ObservedCell, Cell};
fn stale() {
    let (c, mut p) # { bound: b, stored: old } =
        <Cell<u32> as ObservedCell<u32>>::new(3);
    <Cell<u32> as ObservedCell<u32>>::replace(&c, &mut p, 7, b);
    let r = <Cell<u32> as ObservedCell<u32>>::get(&c, &p, _);
    let wrong: @(r === 3) = _;
}
```

## cases/wrong-permission.lc

```locus
// EXPECTED REJECTION (not a decided litmus or a compiler result).
use crate::cell::{BaseCell, Cell};
fn wrong_cell() {
    let (a, mut pa) # { bound: ba } = <Cell<u32> as BaseCell<u32>>::new(1);
    let (b, pb) # { bound: bb } = <Cell<u32> as BaseCell<u32>>::new(2);
    <Cell<u32> as BaseCell<u32>>::replace(&b, &mut pa, 7, _);
    // ba relates a/pa; bb relates b/pb. Neither proves b/pa.
}
```
