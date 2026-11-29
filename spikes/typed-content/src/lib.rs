//! Rust type/erasure experiment only. Ghost stubs do not establish certificates.
//! Actual frozen-value semantics are tested separately by the diagnostic model.
use destructor_cleanup_spike::{AllocError, Buffer};
use std::marker::PhantomData;

// These are carrier encodings, not source-visible permission constructors.
pub struct Ghost<A>(PhantomData<fn() -> A>);
impl<A> Copy for Ghost<A> {}
impl<A> Clone for Ghost<A> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<A> Ghost<A> {
    fn marker() -> Self {
        Self(PhantomData)
    }
}

// Nameable for every T, with no associated projection in its Rust definition.
pub struct DeferredContents<T>(PhantomData<fn() -> T>);
pub struct Identity;
pub struct ContentToken<T> {
    identity: Ghost<Identity>,
    contents: Ghost<DeferredContents<T>>,
}
// Non-Copy/non-Clone token. Its fields do not implement runtime memory ownership:
// Owner's Buffer<T> retains real T's lifetimes and Send/Sync/drop obligations.
impl<T> ContentToken<T> {
    fn new() -> Self {
        Self {
            identity: Ghost::marker(),
            contents: Ghost::marker(),
        }
    }
    pub fn identity(&self) -> Ghost<Identity> {
        self.identity
    }
}

// Stand-in type-level evidence, deliberately NOT authentic Locus certification.
// A public Rust trait can be forged; compiler registration remains necessary.
pub trait Observe {
    type Snapshot;
}
impl Observe for u32 {
    type Snapshot = u32;
}
impl Observe for u8 {
    type Snapshot = u8;
}
impl Observe for &u32 {
    type Snapshot = u32;
}
pub type Slots<S> = Vec<Option<S>>;

// Generated read/write stubs normalize the carrier only under the capability.
// They type-check erased shapes; no snapshot value is manufactured at runtime.
pub fn read_stub<T: Observe>(c: &ContentToken<T>) -> Ghost<Slots<T::Snapshot>> {
    let _ = c.contents;
    Ghost::marker()
}
pub fn write_stub<T: Observe>(c: &mut ContentToken<T>, _: Ghost<Slots<T::Snapshot>>) {
    c.contents = Ghost::marker();
}

pub struct Owner<T> {
    raw: Buffer<T>,
    content: ContentToken<T>,
}
impl<T> Owner<T> {
    pub fn new(capacity: usize) -> Result<Self, AllocError> {
        Ok(Self {
            raw: Buffer::with_capacity(capacity)?,
            content: ContentToken::new(),
        })
    }
    pub fn push(&mut self, value: T) -> Result<(), T> {
        self.raw.push(value)
    }
    pub fn pop(&mut self) -> Option<T> {
        self.raw.pop()
    }
    pub fn get(&self, i: usize) -> Option<&T> {
        self.raw.get(i)
    }
    pub fn get_mut(&mut self, i: usize) -> Option<&mut T> {
        self.raw.get_mut(i)
    }
    pub fn len(&self) -> usize {
        self.raw.len()
    }
    pub fn is_empty(&self) -> bool {
        self.raw.is_empty()
    }
    pub fn identity(&self) -> Ghost<Identity> {
        self.content.identity()
    }
}
impl<T: Observe> Owner<T> {
    pub fn frozen_marker(&self) -> Ghost<Slots<T::Snapshot>> {
        read_stub(&self.content)
    }
    pub fn round_trip_marker(&mut self) {
        let saved = read_stub(&self.content);
        write_stub(&mut self.content, saved);
    }
}
impl<T> Drop for Owner<T> {
    fn drop(&mut self) {
        // Unconditional: no Observe/Snapshot/Model obligation. Rust field drop
        // invokes Buffer's tested destruction. This is not a Locus proof of Drop.
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::Cell, rc::Rc};

    #[test]
    fn storage_is_bound_free_and_zero_sized() {
        assert_eq!(size_of::<ContentToken<u32>>(), 0);
        assert_eq!(size_of::<ContentToken<std::sync::Mutex<u32>>>(), 0);
        assert_eq!(size_of::<Owner<u32>>(), 3 * size_of::<usize>());
    }
    #[test]
    fn closure_capture_is_destroyed_once_without_observation() {
        struct Captured(Rc<Cell<usize>>);
        impl Drop for Captured {
            fn drop(&mut self) {
                self.0.set(self.0.get() + 1);
            }
        }
        let count = Rc::new(Cell::new(0));
        let cap = Captured(count.clone());
        let f = move || {
            let _ = &cap;
            42
        };
        let mut owner = Owner::new(1).unwrap();
        assert!(owner.push(f).is_ok());
        assert_eq!(owner.get(0).unwrap()(), 42);
        drop(owner);
        assert_eq!(count.get(), 1);
    }
    #[test]
    fn observed_u32_uses_same_native_body() {
        let mut owner = Owner::new(2).unwrap();
        owner.push(7u32).unwrap();
        owner.round_trip_marker();
        let _old = owner.frozen_marker();
        *owner.get_mut(0).unwrap() = 11;
        let _now = owner.frozen_marker();
        assert_eq!(owner.pop(), Some(11));
        assert!(owner.is_empty());
        // Markers alone prove nothing about old/now values; semantic model tests that.
    }
    #[test]
    fn snapshot_marker_outlives_borrowed_pointee() {
        let _frozen: Ghost<Slots<u32>> = {
            let value = 7;
            let mut owner = Owner::new(1).unwrap();
            owner.push(&value).unwrap();
            owner.frozen_marker()
        };
    }
    #[test]
    fn alias_normalizes_to_same_observation() {
        type Byte = u8;
        let mut owner = Owner::<Byte>::new(1).unwrap();
        owner.push(3).unwrap();
        let _: Ghost<Slots<u8>> = owner.frozen_marker();
    }
    #[test]
    fn empty_type_buffer_drops() {
        enum Empty {};
        drop(Owner::<Empty>::new(0).unwrap());
    }
    #[test]
    fn foreign_value_has_no_observation_requirement() {
        let mut owner = Owner::new(1).unwrap();
        owner.push(std::sync::Mutex::new(7)).unwrap();
        drop(owner);
    }
    #[test]
    fn actual_frozen_function_environment_survives_later_mutation() {
        // Runtime analogue with real data, not erased logical storage.
        let mut numbers = Owner::new(2).unwrap();
        numbers.push(4u32).unwrap();
        numbers.push(9).unwrap();
        let frozen = vec![*numbers.get(0).unwrap(), *numbers.get(1).unwrap()];
        let f = move |i: usize| frozen[i] + 1;
        let mut functions = Owner::new(1).unwrap();
        assert!(functions.push(f).is_ok());
        *numbers.get_mut(0).unwrap() = 100;
        assert_eq!(functions.get(0).unwrap()(0), 5);
        assert_eq!(*numbers.get(0).unwrap(), 100);
    }
}
