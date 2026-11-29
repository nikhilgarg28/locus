trait Snapshot { type Snap; fn snap(&self) -> Self::Snap; }
impl Snapshot for u32 { type Snap = u64; fn snap(&self) -> u64 { *self as u64 } }
struct Envelope<F> { callback: F, count: u32 }
fn count<F>(e: &Envelope<F>) -> u64 { e.count.snap() }
fn main() {
    let e = Envelope { callback: || 3, count: 7 };
    assert_eq!(count(&e), 7);
    assert_eq!((e.callback)(), 3);
}
