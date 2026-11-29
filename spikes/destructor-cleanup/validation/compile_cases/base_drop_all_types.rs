#![allow(dead_code,drop_bounds)]
use spike::Buffer; fn dispose<T>(b:Buffer<T>){drop(b)} enum Void{} fn good(){dispose(Buffer::<Void>::with_capacity(0).unwrap());let mut b=Buffer::with_capacity(1).unwrap();assert!(b.push(||7u32).is_ok());dispose(b);}
fn main(){}
