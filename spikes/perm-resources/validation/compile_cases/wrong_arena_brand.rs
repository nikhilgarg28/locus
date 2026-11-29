// Rust typing probe, not Locus proof evidence.
use perm_resources_spike::*;
fn main() {
arena::with_arena(|mut a| {let h=a.push(1); arena::with_arena(|mut b| {b.push(2); println!("{}",b.get(&h));});});
}
