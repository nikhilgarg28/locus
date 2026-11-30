// Independent Rust probe; not a Locus expectation.
use cell_wrapper_spike::Permit;
use std::rc::Rc;
fn send<T: Send>() {}
fn main() {
    send::<Permit<'static, Rc<()>>>();
}
