// Independent Rust probe; not a Locus expectation.
use cell_wrapper_spike::with_cell;
fn main() {
    with_cell(1, |_a, mut pa| {
        with_cell(2, |b, _pb| {
            b.replace(&mut pa, 3);
        })
    });
}
