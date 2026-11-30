use naive_upstream::{assumed_forwarding, Bundle};
use std::rc::Rc;
struct Local;
impl PartialEq for Local {
    fn eq(&self, _: &Self) -> bool {
        false
    }
}
impl Bundle for Local {} // Its OWN relation is a lawful partial equivalence.
impl Eq for Box<Local> {}
fn main() {
    let a = Rc::new(Box::new(Local));
    assert!(!assumed_forwarding(&a, &Rc::clone(&a)));
    println!("COUNTEREXAMPLE: an imported blanket marker did not enforce wrapper closure");
}
