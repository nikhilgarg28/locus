use locked_resources_spike::BufferState;
use std::rc::Rc;
use std::sync::Mutex;
fn require<T: Sync>() {}
fn main() {
    require::<Mutex<BufferState<Rc<u32>>>>();
}
