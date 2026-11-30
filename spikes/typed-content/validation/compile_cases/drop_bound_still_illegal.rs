#![allow(dead_code)]
trait Observe{}struct S<T>(T);impl<T:Observe> Drop for S<T>{fn drop(&mut self){}}
fn main(){}
