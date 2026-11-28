use conditional_probe::*;
fn main() {
    let a = Wrapper(NativeEqOnly(1));
    let _ = checking::wrapper_skeleton(&a, &a);
}
