#![allow(dead_code,drop_bounds)]
trait Snapshot {} struct Owner<T>(T); impl<T> Drop for Owner<T>{fn drop(&mut self){}} trait CertifiedDrop:Drop{} impl<T:Snapshot> CertifiedDrop for Owner<T>{}
fn main(){}
