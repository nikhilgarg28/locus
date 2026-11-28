use conditional_probe::checking::*;
use conditional_probe::*;
fn typed_but_never_called() {
    refined_caller(&mut Small(3), &mut Tagged(0));
    let (_v, _p) = wrapper_skeleton(&Wrapper(1u32), &Wrapper(1u32));
    let _ = builder_skeleton(&Seeded(2));
}
fn main() {
    let _typed = typed_but_never_called as fn();
}
