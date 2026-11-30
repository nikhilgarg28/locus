#![allow(dead_code,drop_bounds)]
use spike::Owned; use std::{pin::Pin,marker::PhantomPinned}; fn bad(mut p:Pin<Owned<PhantomPinned>>){let _=p.as_mut().get_mut();}
fn main(){}
