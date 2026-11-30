// Independent Rust probe; not a Locus expectation.
use cell_wrapper_spike::with_cell;
fn main() {
    with_cell(1, |c, p| {
        let other = p;
        c.get(&p);
        drop(other);
    });
}
