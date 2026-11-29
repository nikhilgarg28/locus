// Rust typing probe, not Locus proof evidence.
use perm_resources_spike::*;
fn main() {
let _escaped=cell::with_cell(1,|c,p| c.get(&p));
}
