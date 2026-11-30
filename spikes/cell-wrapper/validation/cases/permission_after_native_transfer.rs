// Independent Rust probe; not a Locus expectation.
use cell_wrapper_spike::with_cell;
fn main() {
    with_cell(1, |c, p| {
        let _raw = c.into_std(p);
        std::hint::black_box(p);
    });
}
