#![allow(dead_code,drop_bounds)]
use spike::{Owned,Buffer}; fn both<T:Send+Sync>(){} fn good(){both::<Owned<u32>>();both::<Buffer<u32>>();}
fn main(){}
