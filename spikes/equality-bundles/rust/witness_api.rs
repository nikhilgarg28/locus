//! Checking-skeleton types ONLY. These markers prove no propositions.
use std::marker::PhantomData;
pub struct Witness<T: ?Sized>(PhantomData<fn() -> T>);
pub trait Reading: PartialEq {}
pub trait Bundle: Reading {
    fn reflexivity() -> Witness<Self>
    where
        Self: Eq;
}
impl Reading for u32 {}
impl Bundle for u32 {
    fn reflexivity() -> Witness<Self> {
        Witness(PhantomData)
    }
}
impl Reading for f64 {}
impl Bundle for f64 {
    // Omitting a redundant impl-side where clause avoids spelling the false
    // concrete f64: Eq requirement here. Calling through the trait still needs it.
    fn reflexivity() -> Witness<Self> {
        Witness(PhantomData)
    }
}

pub fn under_native_eq<T: Bundle + Eq>() -> Witness<T> {
    T::reflexivity()
}
