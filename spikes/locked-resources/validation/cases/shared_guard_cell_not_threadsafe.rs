use locked_resources_spike::BufferState;
use std::cell::Cell;
use std::sync::Mutex;
fn main() {
    let m = Mutex::new(BufferState::new(vec![Cell::new(0)]));
    let g = m.lock().unwrap();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let _ = g.len();
        });
    });
}
