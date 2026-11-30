use locked_resources_spike::MemoryPermit;
use std::rc::Rc;
fn require<T: Send>() {}
fn main() {
    require::<MemoryPermit<Rc<u32>>>();
}
