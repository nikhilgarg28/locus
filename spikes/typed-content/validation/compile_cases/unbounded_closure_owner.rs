#![allow(dead_code)]
use spike::Owner;fn good<F:Fn()->u32>(f:F){let mut o=Owner::new(1).unwrap();assert!(o.push(f).is_ok());drop(o);}
fn main(){}
