#![allow(dead_code,drop_bounds)]
struct Owner{field:u32} impl Owner{fn observe(&self)->u32{self.field}} impl Drop for Owner{fn drop(&mut self){self.field=0;let _=self.observe();}}
fn main(){}
