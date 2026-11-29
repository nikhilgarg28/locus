#![allow(dead_code)]
use spike::ContentToken;fn bad<T>(c:ContentToken<T>)->(ContentToken<T>,ContentToken<T>){(c,c)}
fn main(){}
