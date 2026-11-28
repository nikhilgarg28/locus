#![allow(dead_code)]
trait Snapshot {}
trait StableSnapshot: Snapshot {}
impl Snapshot for u32 {}
impl StableSnapshot for u32 {}
impl<T: Snapshot> Snapshot for Box<T> {}
impl<T: StableSnapshot> StableSnapshot for Box<T> {}
impl<T: Snapshot> Snapshot for Option<T> {}
impl<T: StableSnapshot> StableSnapshot for Option<T> {}
struct External;
impl Snapshot for External {}
fn needs_stability<T: StableSnapshot>() {}
fn needs_snapshot<T: Snapshot>() {}

struct List<T> { value: T, next: Option<Box<List<T>>> }
impl<T: Snapshot> Snapshot for List<T> {}
impl<T: StableSnapshot> StableSnapshot for List<T> {}
fn main() {
    needs_stability::<List<u32>>();
    needs_snapshot::<List<External>>();
    let _ordinary = List { value: External, next: None };
}
