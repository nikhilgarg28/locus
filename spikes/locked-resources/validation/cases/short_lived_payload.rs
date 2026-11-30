use locked_resources_spike::BufferState;
use std::sync::Mutex;
fn main() {
    let local = String::from("short");
    let m = Mutex::new(BufferState::new(vec![local.as_str()]));
    std::thread::scope(|scope| {
        scope.spawn(|| {
            assert_eq!(m.lock().unwrap().len(), 1);
        });
    });
}
