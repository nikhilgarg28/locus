// Independent Rust probe; not a Locus expectation.
use cell_wrapper_spike::with_cell;
fn main() {
    let (_c, _p) = with_cell(1, |c, p| (c, p));
}
