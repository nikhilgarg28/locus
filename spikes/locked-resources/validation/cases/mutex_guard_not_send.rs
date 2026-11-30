use locked_resources_spike::BufferState;
use std::sync::MutexGuard;
fn require<T: Send>() {}
fn main() {
    require::<MutexGuard<'static, BufferState<u32>>>();
}
