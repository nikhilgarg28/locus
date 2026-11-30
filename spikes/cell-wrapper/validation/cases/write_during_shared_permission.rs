// Independent Rust probe; not a Locus expectation.
use cell_wrapper_spike::with_cell;
fn main() {
    with_cell(1, |c, mut p| {
        let shared = &p;
        c.replace(&mut p, 2);
        std::hint::black_box(shared);
    });
}
