// Rust typing probe, not Locus proof evidence.
use perm_resources_spike::*;
fn main() {
let mut b=memory::Buffer::try_with_capacity(1).unwrap(); b.try_push(1).unwrap(); let (mut a,_)=b.split_mut(1); b.try_push(2).unwrap(); a.as_mut_slice()[0]=2;
}
