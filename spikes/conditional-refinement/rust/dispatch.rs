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

// Model a logical-only source trait whose checking stub was incorrectly
// lowered with a method receiver. This is a lowering hazard, not a proposal
// to permit additional executable supertraits.
trait LogicalReceiverStub {
    fn go(self) -> u32;
}
trait LogicalStaticStub {
    fn go(value: Self) -> u32;
}
trait BadCheckingView: BorrowGo + LogicalReceiverStub {}
trait GoodCheckingView: BorrowGo + LogicalStaticStub {}
impl LogicalReceiverStub for Both {
    fn go(self) -> u32 {
        33
    }
}
impl LogicalStaticStub for Both {
    fn go(_value: Self) -> u32 {
        33
    }
}
impl BadCheckingView for Both {}
impl GoodCheckingView for Both {}

fn logical_receiver<T: BadCheckingView>(x: T) -> u32 {
    x.go()
}
fn logical_static<T: GoodCheckingView>(x: T) -> u32 {
    x.go()
}

fn main() {
    assert_eq!(weak(Both), 11);
    assert_eq!(strong_drift(Both), 22);
    assert_eq!(strong_pinned(Both), 11);
    assert_eq!(logical_receiver(Both), 33);
    assert_eq!(logical_static(Both), 11);
    println!("weak=11 drift=22 pinned=11");
    println!("logical_receiver=33 logical_static=11");
}
