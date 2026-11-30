#![allow(dead_code)]
use spike::Owner;fn good(o:&mut Owner<u32>){let old=o.frozen_marker();*o.get_mut(0).unwrap()=9;let _=old;}
fn main(){}
