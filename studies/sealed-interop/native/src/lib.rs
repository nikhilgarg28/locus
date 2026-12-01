//! Ordinary Rust source. Its exported signatures supply no Locus postconditions.
use sealed_provider::Small;

pub fn reverse_pop<T>(mut xs: Vec<T>) -> Option<T> {
    xs.reverse();
    xs.pop()
}

pub fn replace<T>(slot: &mut T, next: T) -> T {
    std::mem::replace(slot, next)
}

pub fn identity<T>(value: T) -> T {
    value
}

pub fn invoke<T, F: FnOnce() -> T>(f: F) -> T {
    f()
}

pub fn plain_result<F: FnOnce(u32) -> u32>(f: F) -> u32 {
    f(7)
}

pub trait Source {
    type Item;
    fn next_item(&mut self) -> Option<Self::Item>;
}

pub fn associated<S: Source>(mut source: S) -> Option<S::Item> {
    source.next_item()
}

// Named sealed types may be used by an external ordinary Rust crate through
// the exported interface. Locus's own #[unverified] bodies have stricter rules.
pub fn replace_then_panic(slot: &mut Small) {
    *slot = Small::reduced(99);
    panic!("a valid replacement was already installed");
}
