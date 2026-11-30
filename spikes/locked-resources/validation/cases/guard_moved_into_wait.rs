use locked_resources_spike::BufferState;
use std::sync::{Condvar, Mutex};
fn main() {
    let m = Mutex::new(BufferState::new(vec![1]));
    let cv = Condvar::new();
    let g = m.lock().unwrap();
    let next = cv.wait(g).unwrap();
    println!("{} {}", g.len(), next.len());
}
