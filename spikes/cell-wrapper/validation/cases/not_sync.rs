// Independent Rust probe; not a Locus expectation.
use cell_wrapper_spike::PCell;
fn sync<T: Sync>() {}
fn main() {
    sync::<PCell<'static, u32>>();
}
