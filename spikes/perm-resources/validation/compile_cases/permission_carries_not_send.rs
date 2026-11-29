// Rust typing probe, not Locus proof evidence.
use perm_resources_spike::*;
fn main() {
fn send<T: Send>() {} send::<Perm<std::rc::Rc<()>>>();
}
