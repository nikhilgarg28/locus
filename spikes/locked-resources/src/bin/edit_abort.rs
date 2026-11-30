use locked_resources_spike::BufferState;
use std::sync::Mutex;

fn main() {
    let state = Mutex::new(BufferState::new(vec![0]));
    let _ = std::panic::catch_unwind(|| {
        state.lock().unwrap().abort_probe(1);
    });
    // A mere poisoned mutex would allow this recovery. The edit policy must
    // abort before it; the parent tests the signal and absence of this marker.
    eprintln!("UNEXPECTED RECOVERY");
}
