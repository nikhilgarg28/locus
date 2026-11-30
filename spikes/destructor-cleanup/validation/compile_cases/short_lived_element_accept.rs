#![allow(dead_code,drop_bounds)]
use spike::Owned;fn good<'a>(x:&'a u32)->Owned<&'a u32>{Owned::new(x).unwrap()}
fn main(){}
