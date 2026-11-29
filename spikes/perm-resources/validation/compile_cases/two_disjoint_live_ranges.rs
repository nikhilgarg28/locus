// Rust typing probe, not Locus proof evidence.
use perm_resources_spike::*;
fn main() {
let mut b=memory::Buffer::try_with_capacity(2).unwrap(); b.try_push(1).unwrap(); b.try_push(2).unwrap(); let (mut a,mut c)=b.split_mut(1); a.as_mut_slice()[0]=4; c.as_mut_slice()[0]=5; assert_eq!(b.as_slice(),&[4,5]);
}
