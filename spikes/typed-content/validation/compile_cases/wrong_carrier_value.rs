#![allow(dead_code)]
use spike::{ContentToken,read_stub,write_stub};fn bad(a:&ContentToken<u8>,b:&mut ContentToken<u32>){write_stub(b,read_stub(a));}
fn main(){}
