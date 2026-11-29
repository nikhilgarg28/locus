trait Snapshot { type Snap; }
trait Model: Snapshot { type Model; fn model(s: Self::Snap) -> Self::Model; }
impl Snapshot for u8 { type Snap = u64; }
impl Snapshot for u32 { type Snap = u64; }
impl Model for u8 { type Model = u64; fn model(s: u64) -> u64 { s } }
impl Model for u32 { type Model = u64; fn model(s: u64) -> u64 { s } }
fn project<T: Model>(s: T::Snap) -> T::Model { T::model(s) }
fn main() {
    // Even the expected output does not identify T. Both families collapse.
    let saved: <u8 as Snapshot>::Snap = 12;
    let _: u64 = project(saved);
}
