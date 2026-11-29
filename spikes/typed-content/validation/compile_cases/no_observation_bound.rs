#![allow(dead_code)]
use spike::{ContentToken,read_stub};fn bad<T>(c:&ContentToken<T>){let _=read_stub(c);}
fn main(){}
