trait Snapshot { type Snap; }
trait Model: Snapshot { type Model; fn model(s: Self::Snap) -> Self::Model; }
impl Snapshot for u8 { type Snap = u64; }
impl Snapshot for u32 { type Snap = u64; }
impl Model for u8 { type Model = u64; fn model(s: u64) -> u64 { s } }
impl Model for u32 { type Model = u64; fn model(s: u64) -> u64 { s } }
fn project<T: Model>(s: T::Snap) -> T::Model { T::model(s) }
fn main() {
    let saved: <u8 as Snapshot>::Snap = 12;
    assert_eq!(project::<u8>(saved), 12);
    assert_eq!(project::<u32>(saved), 12);
    // Capturing a typed runtime place retains the origin even if Snap erases it.
    fn model_at<T: Model>(_: &T, saved: T::Snap) -> T::Model { T::model(saved) }
    assert_eq!(model_at(&0u8, saved), 12);
}
