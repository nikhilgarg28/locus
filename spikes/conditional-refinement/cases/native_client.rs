use conditional_probe::*;
use std::hash::{Hash, Hasher};
fn main() {
    assert_eq!(Relay.read_one(&mut Ordinary(500)), 500);
    let mut h = std::collections::hash_map::DefaultHasher::new();
    Key { id: 9, kind: 2 }.hash(&mut h);
    let _ = h.finish();
    assert!(Wrapper(NativeEqOnly(9)) == Wrapper(NativeEqOnly(9)));
}
