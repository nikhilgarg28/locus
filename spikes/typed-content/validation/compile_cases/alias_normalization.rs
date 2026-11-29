#![allow(dead_code)]
use spike::{ContentToken,Ghost,Slots,read_stub};type Byte=u8;fn good(c:&ContentToken<Byte>)->Ghost<Slots<u8>>{read_stub(c)}
fn main(){}
