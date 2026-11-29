#![allow(dead_code,drop_bounds)]
use spike::Owned; use std::{pin::Pin,marker::PhantomPinned}; fn bad(p:Pin<Owned<PhantomPinned>>){let _=Pin::into_inner(p);}
fn main(){}
