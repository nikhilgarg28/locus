trait Snapshot { type Snap; fn snap(&self) -> Self::Snap; }
struct NoModel(u32);
impl Snapshot for NoModel { type Snap = u32; fn snap(&self) -> u32 { self.0 } }
fn exchange<T: Snapshot>(a: &mut T, b: &mut T) {
    // Ordinary Rust mirror checks the signature/lowering shape, not proofs.
    std::mem::swap(a, b);
}
fn main() {
    let mut a = NoModel(1);
    let mut b = NoModel(2);
    exchange(&mut a, &mut b);
    assert_eq!((a.snap(), b.snap()), (2, 1));
}
