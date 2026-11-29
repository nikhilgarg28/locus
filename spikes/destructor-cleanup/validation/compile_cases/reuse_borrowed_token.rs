#![allow(dead_code,drop_bounds)]
use spike::tokens::{Perm,update_in_place};fn bad(p:&mut Perm<u32>){let r=&mut *p;update_in_place(p);update_in_place(r);}
fn main(){}
