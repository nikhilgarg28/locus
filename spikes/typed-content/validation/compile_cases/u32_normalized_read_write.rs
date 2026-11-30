#![allow(dead_code)]
use spike::{ContentToken,Ghost,Slots,read_stub,write_stub};fn good(c:&mut ContentToken<u32>){let s:Ghost<Slots<u32>>=read_stub(c);write_stub(c,s);}
fn main(){}
