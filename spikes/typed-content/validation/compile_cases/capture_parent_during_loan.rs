#![allow(dead_code)]
use spike::Owner;fn bad(o:&mut Owner<u32>){let r=o.get_mut(0).unwrap();let _=o.frozen_marker();*r=9;}
fn main(){}
