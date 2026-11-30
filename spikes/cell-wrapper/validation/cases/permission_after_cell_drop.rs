// Independent Rust probe; not a Locus expectation.
use cell_wrapper_spike::with_cell;
fn main() {
    with_cell(String::from("x"), |c, p| {
        drop(c);
        drop(p);
    });
}
