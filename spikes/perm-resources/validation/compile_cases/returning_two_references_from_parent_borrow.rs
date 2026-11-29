// Rust typing probe, not Locus proof evidence.
use perm_resources_spike::*;
fn main() {
fn split(x:&mut [u32])->(&mut [u32],&mut [u32]) {x.split_at_mut(1)} let mut x=[1,2]; let (a,b)=split(&mut x); a[0]=3; b[0]=4;
}
