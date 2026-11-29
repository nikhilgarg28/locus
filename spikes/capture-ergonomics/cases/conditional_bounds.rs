trait Model { type M; fn model(&self) -> Self::M; }
trait CertifiedEq: PartialEq + Model { fn agrees(&self, other: &Self) -> bool; }
#[derive(PartialEq)]
struct Wrapper<T>(T);
impl<T: Model> Model for Wrapper<T> {
    type M = T::M;
    fn model(&self) -> Self::M { self.0.model() }
}
impl<T: CertifiedEq> CertifiedEq for Wrapper<T> {
    fn agrees(&self, other: &Self) -> bool { self.0.agrees(&other.0) }
}
impl Model for u32 { type M = u32; fn model(&self) -> u32 { *self } }
impl CertifiedEq for u32 { fn agrees(&self, other: &Self) -> bool { self == other } }
#[derive(PartialEq)]
struct NativeOnly(u32);
fn native<T: PartialEq>(a: &T, b: &T) -> bool { a == b }
fn certified<T: CertifiedEq>(a: &T, b: &T) -> bool { a.agrees(b) }
fn main() {
    let a = Wrapper(NativeOnly(3));
    assert!(native(&a, &a)); // No Model requirement added to the native impl.
    let b = Wrapper(3u32);
    assert!(certified(&b, &b));
    assert_eq!(b.model(), 3);
    let closures = vec![|| 7]; // An ordinary collection needs no model bound.
    assert_eq!(closures[0](), 7);
}
