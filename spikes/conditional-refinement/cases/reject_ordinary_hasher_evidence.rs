use conditional_probe::*;
fn main() {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    let _ = checking::key_skeleton(&Key { id: 1, kind: 2 }, &mut h);
}
