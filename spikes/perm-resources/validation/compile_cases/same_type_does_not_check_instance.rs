// Rust typing probe, not Locus proof evidence.
use perm_resources_spike::*;
fn main() {
let p=fresh_exclusive(); let q=fresh_exclusive(); shared_pair(&p,&q);
}
