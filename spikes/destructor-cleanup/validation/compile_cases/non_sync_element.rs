#![allow(dead_code,drop_bounds)]
use spike::Owned; use std::cell::Cell; fn sync<T:Sync>(){} fn bad(){sync::<Owned<Cell<u32>>>();}
fn main(){}
