trait Model { type M; }
trait Certified: Model where Self::M: PartialEq {}
fn same<T: Certified>(a: T::M, b: T::M) -> bool { a == b }
fn main() {}
