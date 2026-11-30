// Independent Rust probe; not a Locus expectation.
use std::cell::Cell;
struct ErasedPermit;
fn replace(c: &Cell<u32>, _: &mut ErasedPermit, x: u32) -> u32 {
    c.replace(x)
}
fn main() {
    let a = Cell::new(1);
    let b = Cell::new(2);
    let mut belongs_to_a = ErasedPermit;
    assert_eq!(replace(&b, &mut belongs_to_a, 7), 2);
    assert_eq!((a.get(), b.get()), (1, 7));
}
