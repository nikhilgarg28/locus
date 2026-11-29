trait Snapshot { type Snap; fn snap(&self) -> Self::Snap; }
impl Snapshot for u32 { type Snap = u64; fn snap(&self) -> u64 { *self as u64 } }
struct Envelope<F> { callback: F, count: u32 }
impl<F: Snapshot> Snapshot for Envelope<F> {
    type Snap = (F::Snap, u64);
    fn snap(&self) -> Self::Snap { (self.callback.snap(), self.count.snap()) }
}
fn count<F>(e: &Envelope<F>) -> u64 { e.snap().1 }
fn main() {}
