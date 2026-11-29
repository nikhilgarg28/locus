#![allow(dead_code,drop_bounds)]
enum Void{} fn stored(_:u64)->Option<Void>{None} fn good(){assert!(stored(1).is_none())}
fn main(){}
