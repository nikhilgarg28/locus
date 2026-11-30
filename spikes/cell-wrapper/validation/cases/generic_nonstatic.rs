// Independent Rust probe; not a Locus expectation.
use cell_wrapper_spike::with_cell;
fn main() {
    let value = String::from("x");
    with_cell(value.as_str(), |c, p| assert_eq!(c.get(&p), "x"));
}
