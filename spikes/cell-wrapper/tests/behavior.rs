use cell_wrapper_spike::{PCell, Permit, with_cell, with_std_cell};
use std::cell::{Cell, RefCell};
use std::mem::{align_of, needs_drop, size_of};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;

#[test]
fn aliases_observe_last_write() {
    with_cell(0u32, |cell, mut permission| {
        let a = &cell;
        let b = &cell;
        a.set(&mut permission, 7);
        assert_eq!(b.get(&permission), 7);
        assert_eq!(b.replace(&mut permission, 11), 7);
        assert_eq!(a.get(&permission), 11);
    });
}

#[test]
fn captured_old_value_stays_historical() {
    with_cell(1u32, |cell, mut permission| {
        let before = cell.get(&permission);
        cell.set(&mut permission, 9);
        assert_eq!(before, 1);
        assert_eq!(cell.get(&permission), 9);
    });
}

#[test]
fn shared_permission_reads_then_exclusive_write() {
    with_cell(3u32, |cell, mut permission| {
        let a = &permission;
        let b = &permission;
        assert_eq!(cell.get(a) + cell.get(b), 6);
        cell.set(&mut permission, 4);
        assert_eq!(cell.get(&permission), 4);
    });
}

#[test]
fn owning_string_replacement_moves_without_clone() {
    with_cell(String::from("old"), |cell, mut permission| {
        let old = cell.replace(&mut permission, String::from("new"));
        assert_eq!(old, "old");
        assert_eq!(cell.into_inner(permission), "new");
    });
}

#[test]
fn nonstatic_payload_and_closure_need_no_observation_bound() {
    let n = 17;
    with_cell(&n, |cell, permission| {
        assert_eq!(*cell.get(&permission), 17)
    });
    let text = String::from("captured");
    with_cell(
        || text.len(),
        |cell, permission| {
            let f = cell.into_inner(permission);
            assert_eq!(f(), 8);
        },
    );
}

#[test]
fn moving_cell_and_permission_preserves_pair() {
    with_cell(5u32, |cell, permission| {
        let pair = Box::new((cell, permission));
        let (cell, mut permission) = *pair;
        cell.set(&mut permission, 6);
        assert_eq!(cell.into_inner(permission), 6);
    });
}

#[test]
fn nested_cells_have_independent_state() {
    with_cell(1u32, |a, mut pa| {
        with_cell(2u32, |b, mut pb| {
            a.set(&mut pa, 3);
            b.set(&mut pb, 4);
            assert_eq!((a.get(&pa), b.get(&pb)), (3, 4));
        })
    });
}

#[test]
fn native_roundtrip_consumes_old_authority() {
    let native = with_cell(1u32, |cell, permission| cell.into_std(permission));
    native.set(41);
    with_std_cell(native, |cell, mut permission| {
        assert_eq!(cell.get(&permission), 41);
        cell.set(&mut permission, 42);
        assert_eq!(cell.into_inner(permission), 42);
    });
}

struct Dropped {
    id: usize,
    log: Rc<RefCell<Vec<usize>>>,
    panic: bool,
}
impl Drop for Dropped {
    fn drop(&mut self) {
        self.log.borrow_mut().push(self.id);
        assert!(!self.panic, "payload destructor panic");
    }
}
fn tracked(id: usize, log: &Rc<RefCell<Vec<usize>>>, panic: bool) -> Dropped {
    Dropped {
        id,
        log: log.clone(),
        panic,
    }
}

#[test]
fn replace_does_not_drop_old_payload() {
    let log = Rc::new(RefCell::new(vec![]));
    with_cell(tracked(1, &log, false), |cell, mut permission| {
        let old = cell.replace(&mut permission, tracked(2, &log, false));
        assert!(log.borrow().is_empty());
        drop(old);
        assert_eq!(*log.borrow(), [1]);
        drop(cell.into_inner(permission));
    });
    assert_eq!(*log.borrow(), [1, 2]);
}

#[test]
fn set_commits_before_old_destructor_panics() {
    let log = Rc::new(RefCell::new(vec![]));
    with_cell(tracked(1, &log, true), |cell, mut permission| {
        let result = catch_unwind(AssertUnwindSafe(|| {
            cell.set(&mut permission, tracked(2, &log, false))
        }));
        assert!(result.is_err());
        assert_eq!(*log.borrow(), [1]);
        let current = cell.replace(&mut permission, tracked(3, &log, false));
        assert_eq!(current.id, 2);
        drop(current);
        drop(cell.into_inner(permission));
    });
    assert_eq!(*log.borrow(), [1, 2, 3]);
}

#[test]
fn argument_panic_happens_before_replace() {
    fn fail() -> u32 {
        panic!("argument failed")
    }
    with_cell(8u32, |cell, mut permission| {
        assert!(catch_unwind(AssertUnwindSafe(|| cell.replace(&mut permission, fail()))).is_err());
        assert_eq!(cell.get(&permission), 8);
    });
}

#[test]
fn callback_unwind_drops_payload_once() {
    let log = Rc::new(RefCell::new(vec![]));
    let result = catch_unwind(AssertUnwindSafe(|| {
        with_cell(tracked(1, &log, false), |_cell, _permission| {
            panic!("caller")
        });
    }));
    assert!(result.is_err());
    assert_eq!(*log.borrow(), [1]);
}

#[test]
fn forgotten_permission_does_not_prevent_payload_destruction() {
    let log = Rc::new(RefCell::new(vec![]));
    with_cell(tracked(1, &log, false), |cell, permission| {
        std::mem::forget(permission);
        drop(cell);
    });
    assert_eq!(*log.borrow(), [1]);
}

#[test]
fn zero_sized_payloads_work() {
    with_cell((), |cell, mut permission| {
        cell.replace(&mut permission, ());
        cell.get(&permission);
        cell.into_inner(permission);
    });
}

#[repr(align(64))]
#[derive(Clone, Copy)]
struct Aligned(u32);
#[test]
fn representation_has_no_token_or_identity_storage() {
    assert_eq!(size_of::<Permit<'static, String>>(), 0);
    assert!(!needs_drop::<Permit<'static, String>>());
    assert_eq!(size_of::<PCell<'static, u32>>(), size_of::<Cell<u32>>());
    assert_eq!(
        size_of::<PCell<'static, Aligned>>(),
        size_of::<Cell<Aligned>>()
    );
    assert_eq!(align_of::<PCell<'static, Aligned>>(), 64);
    with_cell(Aligned(9), |cell, permission| {
        assert_eq!(cell.get(&permission).0, 9)
    });
}

#[test]
fn matched_pair_can_move_to_scoped_thread() {
    with_cell(0u32, |cell, mut permission| {
        std::thread::scope(|scope| {
            scope
                .spawn(move || {
                    cell.set(&mut permission, 7);
                    assert_eq!(cell.get(&permission), 7);
                })
                .join()
                .unwrap();
        })
    });
}

#[test]
fn exhaustive_small_replace_read_histories() {
    // 4^5 histories: get, replace(0), replace(1), replace(2).
    for encoded in 0..4usize.pow(5) {
        with_cell(0u32, |cell, mut permission| {
            let (mut code, mut expected) = (encoded, 0);
            for _ in 0..5 {
                let op = code % 4;
                code /= 4;
                if op != 0 {
                    assert_eq!(cell.replace(&mut permission, (op - 1) as u32), expected);
                    expected = (op - 1) as u32;
                }
                assert_eq!(cell.get(&permission), expected);
            }
        });
    }
}

#[test]
fn negative_control_unrestricted_native_alias_stales_shadow() {
    let raw = Cell::new(7u32);
    let recorded = 7u32;
    let alias = &raw;
    alias.set(9);
    assert_ne!(raw.get(), recorded);
}

#[test]
fn negative_control_guard_drop_cannot_restore_after_forget() {
    struct Restore<'a> {
        raw: &'a Cell<u32>,
        shadow: &'a Cell<u32>,
    }
    impl Drop for Restore<'_> {
        fn drop(&mut self) {
            self.shadow.set(self.raw.get());
        }
    }
    let (raw, shadow) = (Cell::new(7u32), Cell::new(7u32));
    let guard = Restore {
        raw: &raw,
        shadow: &shadow,
    };
    guard.raw.set(9);
    std::mem::forget(guard);
    assert_ne!(raw.get(), shadow.get());
}
