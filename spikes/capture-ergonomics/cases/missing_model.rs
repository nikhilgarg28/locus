trait Snapshot { type Snap; }
trait Model: Snapshot { type M; }
trait CertifiedEq: PartialEq + Model {}
#[derive(PartialEq)]
struct NativeOnly(u32);
impl Snapshot for NativeOnly { type Snap = u32; }
fn ask<T: Model>(_: &T) {}
fn main() {
    let x = NativeOnly(3);
    assert!(x == x);
    ask(&x); // Snapshot existence does not supply the chosen model certificate.
}
