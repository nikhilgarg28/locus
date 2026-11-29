#![allow(dead_code)]
use spike::Owner;fn bad()->Owner<&'static u32>{let n=7;let mut o=Owner::new(1).unwrap();o.push(&n).unwrap();o}
fn main(){}
