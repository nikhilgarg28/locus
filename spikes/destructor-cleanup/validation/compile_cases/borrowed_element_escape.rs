#![allow(dead_code,drop_bounds)]
use spike::Buffer; fn bad()->Buffer<&'static u32>{let x=7;let mut b=Buffer::with_capacity(1).unwrap();b.push(&x).unwrap();b}
fn main(){}
