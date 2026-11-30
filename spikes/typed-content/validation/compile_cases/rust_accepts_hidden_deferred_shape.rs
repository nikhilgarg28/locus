#![allow(dead_code)]
struct Deferred<T>(std::marker::PhantomData<T>);struct Bad{f:fn(Deferred<Bad>)->u32}
fn main(){}
