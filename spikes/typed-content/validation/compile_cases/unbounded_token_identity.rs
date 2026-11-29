#![allow(dead_code)]
use spike::{ContentToken,Ghost,Identity};fn good<T>(c:&ContentToken<T>)->Ghost<Identity>{c.identity()}
fn main(){}
