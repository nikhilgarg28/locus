#![allow(dead_code,drop_bounds)]
use spike::Owned;fn bad()->Owned<&'static u32>{let x=7;Owned::new(&x).unwrap()}
fn main(){}
