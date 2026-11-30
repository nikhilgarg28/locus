// Independent Rust probe; not a Locus expectation.
use cell_wrapper_spike::Permit;
fn main() {
    let _: Permit<'static, u32> = Permit {
        brand: Default::default(),
        payload: Default::default(),
        not_sync: Default::default(),
    };
}
