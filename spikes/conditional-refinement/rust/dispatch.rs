#![allow(dead_code)]
trait BorrowGo {
    fn go(&self) -> u32;
}
trait ValueGo {
    fn go(self) -> u32;
}
struct Both;
impl BorrowGo for Both {
    fn go(&self) -> u32 {
        11
    }
}
impl ValueGo for Both {
    fn go(self) -> u32 {
        22
    }
}

#[inline(never)]
fn weak<T: BorrowGo>(x: T) -> u32 {
    x.go()
}
#[inline(never)]
fn strong_drift<T: BorrowGo + ValueGo>(x: T) -> u32 {
    x.go()
}
#[inline(never)]
fn strong_pinned<T: BorrowGo + ValueGo>(x: T) -> u32 {
    <T as BorrowGo>::go(&x)
}
fn main() {
    assert_eq!(weak(Both), 11);
    assert_eq!(strong_drift(Both), 22);
    assert_eq!(strong_pinned(Both), 11);
    println!("weak=11 drift=22 pinned=11");
}
