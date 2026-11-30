//! Real std dispatch/coherence tests. No Locus certificates are implemented.
use std::{pin::Pin, rc::Rc, sync::Arc};

macro_rules! false_eq {
    ($name:ident) => {
        struct $name;
        impl PartialEq for $name {
            fn eq(&self, _: &Self) -> bool {
                false
            }
        }
    };
}

#[test]
fn bad_native_eq_changes_rc_and_arc_dispatch() {
    false_eq!(Bad);
    impl Eq for Bad {}
    let a = Rc::new(Bad);
    assert!(!a.as_ref().eq(a.as_ref()));
    assert!(a == Rc::clone(&a));
    let b = Arc::new(Bad);
    assert!(b == Arc::clone(&b));
}

#[test]
fn float_nan_has_no_reflexivity_shortcut() {
    let a = Rc::new(f64::NAN);
    assert!(a != Rc::clone(&a));
    let b = Arc::new(f64::NAN);
    assert!(b != Arc::clone(&b));
}

#[test]
fn generic_nominal_wrapper_delegates() {
    struct Wrapper<T>(T);
    impl<T: PartialEq> PartialEq for Wrapper<T> {
        fn eq(&self, other: &Self) -> bool {
            self.0 == other.0
        }
    }
    impl<T: Eq> Eq for Wrapper<T> {}
    let n = Rc::new(Wrapper(4_u32));
    assert!(n == Rc::clone(&n));
    let nan = Rc::new(Wrapper(f64::NAN));
    assert!(nan != Rc::clone(&nan));
}

#[test]
fn ordinary_derive_is_a_positive_runtime_control() {
    #[derive(PartialEq, Eq)]
    struct Point {
        x: u32,
        y: u32,
    }
    let a = Rc::new(Point { x: 1, y: 2 });
    assert!(a == Rc::clone(&a));
    assert!(a == Rc::new(Point { x: 1, y: 2 }));
}

#[test]
fn native_eq_needs_no_logical_certificate_to_compile() {
    struct NativeOnly(u32);
    impl PartialEq for NativeOnly {
        fn eq(&self, other: &Self) -> bool {
            self.0 == other.0
        }
    }
    impl Eq for NativeOnly {}
    assert!(NativeOnly(7) == NativeOnly(7));
}

#[test]
fn downstream_box_eq_is_legal() {
    false_eq!(Local);
    impl Eq for Box<Local> {}
    let a = Rc::new(Box::new(Local));
    assert!(!a.as_ref().eq(a.as_ref()));
    assert!(a == Rc::clone(&a));
}

#[test]
fn downstream_reference_eq_is_legal() {
    false_eq!(Local);
    impl Eq for &Local {}
    let value = Local;
    let a = Rc::new(&value);
    assert!(!a.as_ref().eq(a.as_ref()));
    assert!(a == Rc::clone(&a));
}

#[test]
fn downstream_mutable_reference_eq_is_legal() {
    false_eq!(Local);
    impl Eq for &mut Local {}
    let mut value = Local;
    let a = Rc::new(&mut value);
    assert!(!a.as_ref().eq(a.as_ref()));
    assert!(a == Rc::clone(&a));
}

#[test]
fn downstream_nested_box_eq_is_legal() {
    false_eq!(Local);
    impl Eq for Box<Box<Local>> {}
    let a = Rc::new(Box::new(Box::new(Local)));
    assert!(!a.as_ref().eq(a.as_ref()));
    assert!(a == Rc::clone(&a));
}

#[test]
fn downstream_pin_box_eq_is_legal() {
    false_eq!(Local);
    impl Eq for Pin<Box<Local>> {}
    let a = Rc::new(Box::pin(Local));
    assert!(!a.as_ref().eq(a.as_ref()));
    assert!(a == Rc::clone(&a));
}

#[test]
fn one_instantiation_can_break_a_generic_family() {
    struct Local<T>(T);
    impl<T> PartialEq for Local<T> {
        fn eq(&self, _: &Self) -> bool {
            false
        }
    }
    impl Eq for Box<Local<u8>> {}
    let byte = Rc::new(Box::new(Local(0_u8)));
    let wide = Rc::new(Box::new(Local(0_u16)));
    assert!(byte == Rc::clone(&byte));
    assert!(wide != Rc::clone(&wide));
}
