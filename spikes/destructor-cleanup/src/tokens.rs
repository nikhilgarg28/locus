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
