use std::marker::PhantomData;
// No borrow or lifetime is retained by this token. Only Locus could enforce
// the loan identity, proof-only use, and validity of the represented future.
struct Final<T>(PhantomData<fn() -> T>);
fn token<T>(_: &mut T) -> Final<T> { Final(PhantomData) }
fn final_model<T>(_: &Final<T>) {}
fn main() {
    let mut pair = (1u32, 2u32);
    let r = &mut pair;
    let future = token(r);
    let x = &mut r.0;
    final_model(&future); // Does not try to reborrow the suspended parent.
    *x = 7;
    assert_eq!(pair, (7, 2));
}
