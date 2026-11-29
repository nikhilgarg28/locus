#![allow(dead_code,drop_bounds)]
use spike::Owned; use std::rc::Rc; fn send<T:Send>(){} fn bad(){send::<Owned<Rc<u32>>>();}
fn main(){}
