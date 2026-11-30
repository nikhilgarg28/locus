use locked_resources_spike::MemoryPermit;
use std::cell::Cell;
fn require<T: Sync>() {}
fn main() {
    require::<MemoryPermit<Cell<u32>>>();
}
