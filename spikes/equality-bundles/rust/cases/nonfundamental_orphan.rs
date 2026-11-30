use std::rc::Rc;
struct Local;
impl PartialEq for Local {
    fn eq(&self, _: &Self) -> bool {
        false
    }
}
impl Eq for Rc<Local> {}
fn main() {}
