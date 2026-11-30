#![allow(dead_code,drop_bounds)]
use spike::tokens::Perm; struct Owner{p:Perm<u32>} impl Drop for Owner{fn drop(&mut self){}} fn bad(o:Owner)->Perm<u32>{o.p}
fn main(){}
