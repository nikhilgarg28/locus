// Rust typing probe, not Locus proof evidence.
use perm_resources_spike::*;
fn main() {
let c=std::cell::Cell::new(Some(fresh_exclusive())); let p=c.take().unwrap(); drop(p);
}
