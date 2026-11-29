mod nested_case {
    include!("../../litmus/resources/nested-loan-endpoints.open.lc");

    #[test]
    fn endpoints() {
        assert_eq!(nested(), [99, 20, 30, 4]);
    }
}

mod drop_case {
    include!("../../litmus/resources/iterator-resolution-drop.open.lc");

    #[test]
    fn implicit_drop_is_access() {
        assert_eq!(observe(), 99);
    }

    #[test]
    fn unwind_drop_is_access() {
        let mut xs = [1, 2];
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let carrier = WriteRemaining {
                rest: xs.iter_mut(),
            };
            assert_eq!(carrier.rest.len(), 2);
            panic!("test unwind");
        }));
        assert!(outcome.is_err());
        assert_eq!(xs, [99, 99]);
    }
}

#[test]
fn yielded_outlives_drop() {
    let mut xs = [1, 2, 3];
    let mut it = xs.iter_mut();
    let r = it.next().unwrap();
    drop(it);
    *r = 10;
    assert_eq!(xs, [10, 2, 3]);
}

#[test]
fn yielded_outlives_forget() {
    let mut xs = [1, 2, 3];
    let mut it = xs.iter_mut();
    let r = it.next().unwrap();
    std::mem::forget(it);
    *r = 10;
    assert_eq!(xs, [10, 2, 3]);
}

#[test]
fn remainder_transfer() {
    let mut xs = [1, 2, 3];
    let mut it = xs.iter_mut();
    let r = it.next().unwrap();
    let remainder = it.into_slice();
    remainder[0] = 20;
    *r = 10;
    assert_eq!(xs, [10, 20, 3]);
}

#[test]
fn both_ends() {
    let mut xs = [1, 2, 3];
    let mut it = xs.iter_mut();
    let a = it.next().unwrap();
    let b = it.next_back().unwrap();
    *a = 10;
    *b = 30;
    drop(it);
    assert_eq!(xs, [10, 2, 30]);
}

#[test]
fn enumerate_early_exit() {
    let mut xs = [1, 2, 3];
    for (i, x) in xs.iter_mut().enumerate() {
        *x += (i + 1) as i32;
        if i == 1 {
            break;
        }
    }
    assert_eq!(xs, [2, 4, 3]);
}

#[test]
fn unequal_zip() {
    let mut left = [1, 2, 3];
    let mut right = [10];
    for (a, b) in left.iter_mut().zip(right.iter_mut()) {
        *a += *b;
        *b = 0;
    }
    assert_eq!(left, [11, 2, 3]);
    assert_eq!(right, [0]);
}
