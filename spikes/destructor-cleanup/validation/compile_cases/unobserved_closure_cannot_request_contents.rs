#![allow(dead_code,drop_bounds)]
use spike::Buffer;trait StableSnapshot{}impl StableSnapshot for u32{}fn contents<T:StableSnapshot>(_:&Buffer<T>){}fn bad(){let mut b=Buffer::with_capacity(1).unwrap();assert!(b.push(||7u32).is_ok());contents(&b);}
fn main(){}
