use locked_resources_spike::BufferState;
use std::cell::Cell;
fn require<T: Sync>() {}
fn main() {
    require::<BufferState<Cell<u32>>>();
}
