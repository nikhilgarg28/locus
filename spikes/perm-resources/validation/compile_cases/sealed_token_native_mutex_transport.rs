// Rust typing probe, not Locus proof evidence.
use perm_resources_spike::*;
fn main() {
let m=std::sync::Mutex::new(fresh_exclusive()); let g=m.lock().unwrap(); shared_pair(&g,&g);
}
