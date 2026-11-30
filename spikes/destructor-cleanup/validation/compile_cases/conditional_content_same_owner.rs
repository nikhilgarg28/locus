#![allow(dead_code,drop_bounds)]
use spike::Buffer;trait StableSnapshot{type Snap;fn snap(&self)->Self::Snap;} impl StableSnapshot for u32{type Snap=u32;fn snap(&self)->u32{*self}} fn elements<T:StableSnapshot>(b:&Buffer<T>)->Vec<T::Snap>{b.iter().map(T::snap).collect()} fn dispose<T>(b:Buffer<T>){drop(b)} fn good(){let mut b=Buffer::with_capacity(1).unwrap();b.push(7u32).unwrap();assert_eq!(elements(&b),vec![7]);dispose(b);}
fn main(){}
