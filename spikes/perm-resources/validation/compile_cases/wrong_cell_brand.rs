// Rust typing probe, not Locus proof evidence.
use perm_resources_spike::*;
fn main() {
cell::with_cell(1,|a,mut p| {cell::with_cell(2,|b,_q| { *b.get_mut(&mut p)=3; }); drop(a);});
}
