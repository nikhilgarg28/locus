// Rust typing probe, not Locus proof evidence.
use perm_resources_spike::*;
fn main() {
arena::with_arena(|mut a| {let h=a.push(1); let other=h; println!("{}",a.get(&h)); drop(other);});
}
