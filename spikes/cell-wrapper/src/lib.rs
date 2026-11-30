//! Safe Rust ownership mirror, NOT a Locus implementation or proof.
//!
//! A fresh invariant lifetime prevents cross-instance permission use without a
//! runtime ID. The price is a scoped constructor: neither the cell nor its
//! permission can escape that brand. Locus's proposed first-class API instead
//! uses logical identity evidence and must obey its stricter Rust export rules.
#![forbid(unsafe_code)]

use std::cell::Cell;
use std::marker::PhantomData;

type Invariant<'id> = PhantomData<fn(&'id ()) -> &'id ()>;

/// No Clone, Copy, Default, Deref, AsRef<Cell<_>>, or native mutation escape.
pub struct PCell<'id, T> {
    raw: Cell<T>,
    brand: Invariant<'id>,
}

/// Runtime, affine, zero-sized authority. Not a proof or erased meta result.
/// PhantomData<T> conservatively retains payload lifetime/Send restrictions;
/// Cell<()> prevents Sync without an unsafe implementation.
pub struct Permit<'id, T> {
    brand: Invariant<'id>,
    payload: PhantomData<T>,
    not_sync: PhantomData<Cell<()>>,
}

pub fn with_cell<T, R>(value: T, f: impl for<'id> FnOnce(PCell<'id, T>, Permit<'id, T>) -> R) -> R {
    f(
        PCell {
            raw: Cell::new(value),
            brand: PhantomData,
        },
        Permit {
            brand: PhantomData,
            payload: PhantomData,
            not_sync: PhantomData,
        },
    )
}

/// Native -> certified boundary: move the actual value out, then create a new
/// scope/identity. No assertion that an older certificate is still current.
pub fn with_std_cell<T, R>(
    raw: Cell<T>,
    f: impl for<'id> FnOnce(PCell<'id, T>, Permit<'id, T>) -> R,
) -> R {
    with_cell(raw.into_inner(), f)
}

impl<'id, T> PCell<'id, T> {
    pub fn get(&self, _permission: &Permit<'id, T>) -> T
    where
        T: Copy,
    {
        self.raw.get()
    }

    /// Moves, but neither clones nor drops, either payload. No user callback.
    pub fn replace(&self, _permission: &mut Permit<'id, T>, value: T) -> T {
        self.raw.replace(value)
    }

    /// Replacement commits before dropping the old value. If that destructor
    /// panics, the cell already holds the new value. No rollback is promised.
    pub fn set(&self, permission: &mut Permit<'id, T>, value: T) {
        drop(self.replace(permission, value));
    }

    pub fn into_inner(self, _permission: Permit<'id, T>) -> T {
        self.raw.into_inner()
    }

    /// Consuming native escape. Both handles are consumed; no stale permission
    /// survives. No callback lending &Cell<T> or guard-based restoration exists.
    pub fn into_std(self, permission: Permit<'id, T>) -> Cell<T> {
        Cell::new(self.into_inner(permission))
    }
}
