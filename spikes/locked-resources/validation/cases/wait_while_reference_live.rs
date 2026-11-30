use locked_resources_spike::BufferState;
use std::sync::{Condvar, Mutex};
fn main() {
    let mut s = BufferState::new(vec![1]);
    let f = s.fragment(1).unwrap();
    let m = Mutex::new(s);
    let cv = Condvar::new();
    let g = m.lock().unwrap();
    let r = g.get(&f, 0).unwrap();
    let next = cv.wait(g).unwrap();
    println!("{} {}", r, next.len());
}
