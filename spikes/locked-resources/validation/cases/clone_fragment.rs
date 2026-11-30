use locked_resources_spike::BufferState;
fn main() {
    let mut s = BufferState::new(vec![1]);
    let f = s.fragment(1).unwrap();
    let _ = f.clone();
}
