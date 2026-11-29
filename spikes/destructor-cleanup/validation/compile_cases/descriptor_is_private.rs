#![allow(dead_code,drop_bounds)]
use spike::Owned; fn bad(p:Owned<u32>){let _=p.allocation;}
fn main(){}
