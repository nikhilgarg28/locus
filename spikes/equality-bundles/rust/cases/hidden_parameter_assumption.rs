use witness_api::{under_native_eq, Reading, Witness};
fn generic<T: Reading + Eq>() -> Witness<T> {
    under_native_eq::<T>() // Missing Bundle prerequisite, not supplied by Eq.
}
fn main() {}
