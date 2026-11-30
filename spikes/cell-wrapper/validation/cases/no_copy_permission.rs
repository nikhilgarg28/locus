// Independent Rust probe; not a Locus expectation.
use cell_wrapper_spike::Permit;
fn copy<T: Copy>() {}
fn main() {
    copy::<Permit<'static, u32>>();
}
