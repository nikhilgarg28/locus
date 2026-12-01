//! Ordinary Rust in a separately compiled crate. No proof/certificate imports.
#![forbid(unsafe_code)]
use sealed_api::Small;
use std::cell::Cell;

pub fn reverse_pop<T>(mut values: Vec<T>) -> Option<T> {
    values.reverse();
    values.pop()
}
pub fn replace_with<T>(slot: &mut T, next: T) -> T {
    std::mem::replace(slot, next)
}
pub fn cell_read<T: Copy>(cell: &Cell<T>) -> T {
    cell.get()
}
pub fn map_collect<T, U, F: FnMut(T) -> U>(xs: Vec<T>, f: F) -> Vec<U> {
    xs.into_iter().map(f).collect()
}
pub fn invoke<T, F: FnOnce() -> T>(f: F) -> T {
    f()
}
pub fn plain_result<F: FnOnce(u32) -> u32>(f: F) -> u32 {
    f(7)
}

pub fn ignore_callback<F: FnOnce(u32) -> u32>(_f: F) -> u32 {
    500
}

pub trait Source {
    type Item;
    fn next_item(&mut self) -> Option<Self::Item>;
}
pub fn associated_item<S: Source>(mut source: S) -> Option<S::Item> {
    source.next_item()
}
pub fn from_dyn(source: &mut dyn Source<Item = Small>) -> Option<Small> {
    source.next_item()
}

// The whole Small can change. Returning it still promises the TYPE invariant,
// but this uncontracted call supplies no relation to its incoming value.
pub fn replace_then_panic(slot: &mut Small) {
    *slot = Small::reduced(99);
    panic!("native code panics after a valid replacement");
}
