#![allow(dead_code)]
use spike::{Owner,Ghost,Slots};fn good<'a>(o:&Owner<&'a u32>)->Ghost<Slots<u32>>{o.frozen_marker()}
fn main(){}
