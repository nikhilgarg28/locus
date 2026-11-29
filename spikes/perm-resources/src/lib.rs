//! Rust encodings, NOT a Locus verifier or a production permission library.
//! The logical algebra is exercised separately in validation/algebra.py.
#![deny(unsafe_op_in_unsafe_fn)]

pub mod arena;
pub mod cell;
pub mod file;
pub mod memory;
pub mod protected;
pub mod resource;

use std::marker::PhantomData;

/// Erased checking carrier. No public constructor, Copy, Clone, or destructor.
/// In Locus this would have private logical identity and piece fields.
/// R is a marker here; this Rust type does NOT check any resource algebra law.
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

pub enum Exclusive {}

/// Checking-only source of a fresh abstract holding. Not memory authority.
pub fn fresh_exclusive() -> Perm<Exclusive> {
    Perm::after_contract()
}

/// Rust accepts aliases here. A Locus Validate primitive MUST impose more.
pub fn shared_pair<R>(_: &Perm<R>, _: &Perm<R>) {}
/// Exclusive borrows reject aliasing, but cannot serve all shared-reader APIs.
pub fn exclusive_pair<R>(_: &mut Perm<R>, _: &mut Perm<R>) {}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn carriers_are_zst_and_have_no_drop_glue() {
        assert_eq!(std::mem::size_of::<Perm<Exclusive>>(), 0);
        assert!(!std::mem::needs_drop::<Perm<Exclusive>>());
    }
    #[test]
    fn shared_borrows_do_not_establish_separate_holdings() {
        let p = fresh_exclusive();
        shared_pair(&p, &p); // accepted; NOT a sound two-holding validation
    }
    #[test]
    fn distinct_zst_holdings_can_have_the_same_address() {
        let tokens = [fresh_exclusive(), fresh_exclusive()];
        assert!(std::ptr::eq(&tokens[0], &tokens[1]));
        // Address comparison cannot implement the missing separation proof.
    }
}
