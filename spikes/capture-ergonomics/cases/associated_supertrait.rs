trait Model { type M; }
trait Certified: Model<M: PartialEq> {}
fn same<T: Certified>(a: T::M, b: T::M) -> bool { a == b }
struct Item;
impl Model for Item { type M = u32; }
impl Certified for Item {}
fn main() {
    assert!(same::<Item>(7, 7));
    assert!(!same::<Item>(7, 8));
}
