#![allow(dead_code)]
use spike::{ContentToken,Ghost,Identity};struct Final<T>(std::marker::PhantomData<fn()->T>);fn final_identity<T>(_:&Final<ContentToken<T>>)->Ghost<Identity>{panic!("typing stub only")}
fn main(){}
