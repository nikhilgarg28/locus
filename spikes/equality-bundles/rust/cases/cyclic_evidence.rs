trait A {}
trait B {}
impl<T: B> A for T {}
impl<T: A> B for T {}
struct Local;
fn needs_a<T: A>() {}
fn main() {
    needs_a::<Local>();
}
