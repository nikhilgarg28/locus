use witness_api::{under_native_eq, Bundle, Witness};
fn accepts_bundle<T: Bundle>() {}
fn generic<T: Bundle + Eq>() -> Witness<T> {
    under_native_eq::<T>()
}
fn main() {
    accepts_bundle::<f64>();
    let _ = generic::<u32>();
    println!("conditional witness signature types; marker is not a proof");
}
