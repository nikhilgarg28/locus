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

struct Holder { item: External }
impl Snapshot for Holder {}
fn main() {
    needs_snapshot::<Holder>();
    let _ordinary = Holder { item: External };
}
