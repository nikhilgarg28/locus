#![allow(dead_code,drop_bounds)]
trait Snapshot {} struct Owner<T>(T); impl<T:Snapshot> Drop for Owner<T>{fn drop(&mut self){}}
fn main(){}
