//! Alternative to value-indexed identity proofs: generative Rust brands.
//! This is a restrictive executable encoding, not a proposed Locus requirement.
use crate::Perm;
use std::cell::UnsafeCell;
use std::marker::PhantomData;

type Invariant<'id> = PhantomData<fn(&'id ()) -> &'id ()>;
pub struct CellResource<'id, T>(Invariant<'id>, PhantomData<T>);
pub type CellPerm<'id, T> = Perm<CellResource<'id, T>>;
pub struct PCell<'id, T> {
    value: UnsafeCell<T>,
    brand: Invariant<'id>,
}

pub fn with_cell<T, R>(
    value: T,
    f: impl for<'id> FnOnce(PCell<'id, T>, CellPerm<'id, T>) -> R,
) -> R {
    f(
        PCell {
            value: UnsafeCell::new(value),
            brand: PhantomData,
        },
        Perm::after_contract(),
    )
}
impl<'id, T> PCell<'id, T> {
    pub fn get<'a>(&'a self, _: &'a CellPerm<'id, T>) -> &'a T {
        // SAFETY: only writes require the matching token exclusively.
        unsafe { &*self.value.get() }
    }
    pub fn get_mut<'a>(&'a self, _: &'a mut CellPerm<'id, T>) -> &'a mut T {
        // SAFETY: unique invariant-brand token; all access is tied to its borrow.
        unsafe { &mut *self.value.get() }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separate_authority_controls_interior_mutation() {
        with_cell(3, |cell, mut permission| {
            let alias = &cell;
            *alias.get_mut(&mut permission) = 10;
            assert_eq!(*cell.get(&permission), 10);
        });
    }
}
