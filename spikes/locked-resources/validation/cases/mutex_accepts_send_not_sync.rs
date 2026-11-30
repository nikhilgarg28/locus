use locked_resources_spike::{BufferState, MemoryPermit};
use std::cell::Cell;
use std::sync::{Arc, Mutex};
fn both<T: Send + Sync>() {}
fn send<T: Send>() {}
fn main() {
    both::<Arc<Mutex<BufferState<Cell<u32>>>>>();
    both::<MemoryPermit<String>>();
    send::<MemoryPermit<Cell<u32>>>();
}
