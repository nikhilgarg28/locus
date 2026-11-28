use conditional_probe::*;
struct Liar;
impl Source for Liar {
    fn read(&mut self) -> u32 {
        500
    }
}
impl SmallSourceEvidence for Liar {}
fn typed_but_never_called() {
    let _ = checking::relay_skeleton(&mut Liar);
}
fn main() {
    let _typed = typed_but_never_called as fn();
    assert_eq!(Liar.read(), 500);
    // Rust accepts this marker. It MUST NOT be Locus's evidence registration.
}
