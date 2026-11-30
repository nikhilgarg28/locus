// Independent Rust probe; not a Locus expectation.
use cell_wrapper_spike::with_cell;
fn main() {
    with_cell(1, |c, _p| {
        c.as_std().set(2);
    });
}
