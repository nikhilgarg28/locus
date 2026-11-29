// Rust typing probe, not Locus proof evidence.
use perm_resources_spike::*;
fn main() {
fn sync<T: Sync>() {} sync::<Perm<std::cell::Cell<()>>>();
}
