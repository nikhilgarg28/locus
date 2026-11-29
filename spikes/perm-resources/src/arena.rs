//! Grow-only arena: handles do not borrow the Vec, so growth is allowed.
//! Brands stand in for Locus's logical instance-identity proofs.
use crate::Perm;
use std::marker::PhantomData;
type Brand<'id> = PhantomData<fn(&'id ()) -> &'id ()>;
pub struct Slots<'id>(Brand<'id>);
pub struct Arena<'id, T> {
    items: Vec<T>,
    permission: Perm<Slots<'id>>,
    brand: Brand<'id>,
}
pub struct Handle<'id> {
    index: usize,
    permission: Perm<Slots<'id>>,
    brand: Brand<'id>,
}

pub fn with_arena<T, R>(f: impl for<'id> FnOnce(Arena<'id, T>) -> R) -> R {
    f(Arena {
        items: Vec::new(),
        permission: Perm::after_contract(),
        brand: PhantomData,
    })
}
impl<'id, T> Arena<'id, T> {
    pub fn push(&mut self, value: T) -> Handle<'id> {
        let index = self.items.len();
        self.items.push(value); // if this panics no handle is produced
        let _ = &mut self.permission; // Locus: grow authoritative length, split lower bound
        Handle {
            index,
            permission: Perm::after_contract(),
            brand: PhantomData,
        }
    }
    pub fn get(&self, handle: &Handle<'id>) -> &T {
        let _ = (&self.permission, &handle.permission);
        // SAFETY: only push constructs handles, indices never removed, brands match.
        unsafe { self.items.get_unchecked(handle.index) }
    }
}
impl<'id> Handle<'id> {
    /// In the algebra, lower-bound pieces are idempotent. Duplication is explicit.
    pub fn duplicate(self) -> (Self, Self) {
        let index = self.index;
        (
            self,
            Self {
                index,
                permission: Perm::after_contract(),
                brand: PhantomData,
            },
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn handles_survive_growth_and_duplicate_by_a_law() {
        with_arena(|mut arena| {
            let h = arena.push(String::from("first"));
            for i in 0..256 {
                arena.push(i.to_string());
            }
            let (h1, h2) = h.duplicate();
            assert_eq!(arena.get(&h1), "first");
            assert_eq!(arena.get(&h2), "first");
        });
    }
}
