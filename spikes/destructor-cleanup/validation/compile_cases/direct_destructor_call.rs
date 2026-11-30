#![allow(dead_code,drop_bounds)]
struct Owner; impl Drop for Owner{fn drop(&mut self){}} fn bad(mut o:Owner){Drop::drop(&mut o);}
fn main(){}
