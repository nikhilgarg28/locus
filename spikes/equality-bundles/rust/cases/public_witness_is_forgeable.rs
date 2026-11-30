use witness_api::{Bundle, Reading, Witness};
struct Bad;
impl PartialEq for Bad {
    fn eq(&self, _: &Self) -> bool {
        false
    }
}
impl Eq for Bad {}
impl Reading for Bad {}
impl Bundle for Bad {
    fn reflexivity() -> Witness<Self> {
        panic!("no proof here")
    }
}
fn requires_marker<T: Bundle + Eq>() {}
fn main() {
    requires_marker::<Bad>();
    println!("COUNTEREXAMPLE: even a private witness constructor does not authenticate a public trait impl");
}
