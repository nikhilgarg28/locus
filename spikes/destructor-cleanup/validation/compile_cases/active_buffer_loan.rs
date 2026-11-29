#![allow(dead_code,drop_bounds)]
use spike::Buffer; fn bad(){let mut b=Buffer::with_capacity(2).unwrap();b.push(7u32).unwrap();let r=&b[0];drop(b);println!("{}",r);}
fn main(){}
