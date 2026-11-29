// Rust typing probe, not Locus proof evidence.
use perm_resources_spike::*;
fn main() {
cell::with_cell(1,|c,mut p| {let r=c.get(&p); *c.get_mut(&mut p)=2; println!("{}",r);});
}
