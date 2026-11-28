use conditional_probe::*;
fn bad<S: Source>(s: &mut S) -> S {
    s.clone()
}
fn main() {}
