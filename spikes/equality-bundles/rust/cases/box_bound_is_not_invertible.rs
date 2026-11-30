use witness_api::{under_native_eq, Bundle, Witness};
fn generic<T: Bundle>() -> Witness<T>
where
    Box<T>: Eq,
{
    under_native_eq::<T>() // Box<T>: Eq does not imply T: Eq.
}
fn main() {}
