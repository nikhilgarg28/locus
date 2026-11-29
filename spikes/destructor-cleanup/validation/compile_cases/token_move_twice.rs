#![allow(dead_code,drop_bounds)]
use spike::tokens::Perm; fn bad(p:Perm<u32>)->(Perm<u32>,Perm<u32>){(p,p)}
fn main(){}
