use locked_resources_spike::{BufferState, InvalidFragment, MemoryPermit};
use std::cell::Cell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Condvar, Mutex, TryLockError, mpsc};
use std::thread;

#[test]
fn normal_update_validates_external_fragment() {
    let m = Mutex::new(BufferState::new(vec![10]));
    let f = m.lock().unwrap().append(20);
    let g = m.lock().unwrap();
    assert!(g.invariant_holds());
    assert_eq!(g.validate(&f), Ok(()));
    assert_eq!(*g.get(&f, 1).unwrap(), 20);
}

#[test]
fn wrong_instance_is_rejected_even_at_same_length() {
    let mut a = BufferState::new(vec![1]);
    let b = BufferState::new(vec![2]);
    let f = a.fragment(1).unwrap();
    assert_eq!(b.validate(&f), Err(InvalidFragment::WrongInstance));
}

#[test]
fn fragment_weakening_needs_no_lock() {
    let m = Mutex::new(BufferState::new(vec![1, 2]));
    let mut f = m.lock().unwrap().fragment(2).unwrap();
    f.weaken(1).unwrap();
    assert_eq!(f.weaken(2), Err(InvalidFragment::Strengthening));
    let g = m.lock().unwrap();
    assert_eq!(*g.get(&f, 0).unwrap(), 1);
    assert_eq!(g.get(&f, 1), Err(InvalidFragment::OutOfRange));
}

#[test]
fn authority_growth_keeps_old_fragments_compatible() {
    let m = Mutex::new(BufferState::new(vec![]));
    let old = m.lock().unwrap().append(3);
    let old_bound = old.lower_bound();
    m.lock().unwrap().append(4);
    let g = m.lock().unwrap();
    assert_eq!(old_bound, 1); // frozen history did not turn into current length
    assert_eq!(g.len(), 2);
    assert!(g.validate(&old).is_ok());
}

#[test]
fn several_threads_append_and_keep_fragments() {
    let m = Arc::new(Mutex::new(BufferState::new(Vec::new())));
    let (tx, rx) = mpsc::channel();
    thread::scope(|scope| {
        for worker in 0..4 {
            let m = Arc::clone(&m);
            let tx = tx.clone();
            scope.spawn(move || {
                for i in 0..8 {
                    let f = m.lock().unwrap().append(format!("{worker}:{i}"));
                    tx.send(f).unwrap();
                }
            });
        }
    });
    drop(tx);
    let g = m.lock().unwrap();
    assert_eq!(g.len(), 32);
    assert!(g.invariant_holds());
    for f in rx {
        assert!(g.validate(&f).is_ok());
    }
}

#[test]
fn send_not_sync_payload_works_under_mutex() {
    let mut state = BufferState::new(vec![Cell::new(0)]);
    let f = state.fragment(1).unwrap();
    let m = Arc::new(Mutex::new(state));
    thread::scope(|scope| {
        for _ in 0..3 {
            let m = Arc::clone(&m);
            let f = &f;
            scope.spawn(move || {
                for _ in 0..4 {
                    let g = m.lock().unwrap();
                    let value = g.get(f, 0).unwrap();
                    value.set(value.get() + 1);
                }
            });
        }
    });
    assert_eq!(m.lock().unwrap().get(&f, 0).unwrap().get(), 12);
}

#[test]
fn nonstatic_closure_payload_needs_no_snapshot() {
    let text = String::from("borrowed");
    let values: Vec<Box<dyn Fn() -> usize + Send + '_>> = vec![Box::new(|| text.len())];
    let mut state = BufferState::new(values);
    let f = state.fragment(1).unwrap();
    let m = Mutex::new(state);
    thread::scope(|scope| {
        scope.spawn(|| assert_eq!(m.lock().unwrap().get(&f, 0).unwrap()(), 8));
    });
}

#[test]
fn panic_after_completed_update_poisons_but_keeps_valid_state() {
    let m = Arc::new(Mutex::new(BufferState::new(vec![1])));
    let worker = Arc::clone(&m);
    assert!(
        thread::spawn(move || {
            let mut g = worker.lock().unwrap();
            g.append(2);
            panic!("after completed edit");
        })
        .join()
        .is_err()
    );
    assert!(m.is_poisoned());
    let g = m.lock().err().unwrap().into_inner();
    assert!(g.invariant_holds());
    assert_eq!(g.len(), 2);
}

#[test]
fn argument_panic_is_outside_edit_and_keeps_valid_state() {
    let m = Mutex::new(BufferState::new(vec![1]));
    fn fails() -> i32 {
        panic!("argument evaluation");
    }
    assert!(
        catch_unwind(AssertUnwindSafe(|| {
            let mut g = m.lock().unwrap();
            g.append(fails());
        }))
        .is_err()
    );
    assert!(m.lock().err().unwrap().into_inner().invariant_holds());
}

#[test]
fn caught_panic_inside_critical_section_does_not_require_poison() {
    let m = Mutex::new(BufferState::new(vec![1]));
    {
        let mut g = m.lock().unwrap();
        g.append(2);
        assert!(catch_unwind(|| panic!("caught while guard is still held")).is_err());
        assert!(g.invariant_holds());
    }
    assert!(!m.is_poisoned());
    assert!(m.lock().unwrap().invariant_holds());
}

#[test]
fn forgetting_blocks_lock_but_exclusive_recovery_remains() {
    let mut m = Mutex::new(BufferState::new(vec![1]));
    std::mem::forget(m.lock().unwrap());
    assert!(matches!(m.try_lock(), Err(TryLockError::WouldBlock)));
    m.get_mut().unwrap().append(2);
    assert!(matches!(m.try_lock(), Err(TryLockError::WouldBlock)));
    let state = m.into_inner().unwrap();
    assert!(state.invariant_holds());
    assert_eq!(state.into_values(), vec![1, 2]);
}

#[test]
fn reacquisition_does_not_preserve_old_exact_length() {
    let m = Arc::new(Mutex::new(BufferState::new(vec![1])));
    let old = m.lock().unwrap().len();
    let worker = Arc::clone(&m);
    thread::spawn(move || {
        worker.lock().unwrap().append(2);
    })
    .join()
    .unwrap();
    assert_eq!(old, 1);
    assert_eq!(m.lock().unwrap().len(), 2);
}

#[test]
fn replacing_whole_state_invalidates_old_instance_match() {
    let m = Arc::new(Mutex::new(BufferState::new(vec![10])));
    let old_fragment = m.lock().unwrap().fragment(1).unwrap();
    let worker = Arc::clone(&m);
    thread::spawn(move || {
        // Still a valid payload, but a NEW resource instance. A generic Mutex
        // cannot promise persistent identity merely because append is monotone.
        *worker.lock().unwrap() = BufferState::new(vec![20]);
    })
    .join()
    .unwrap();
    let g = m.lock().unwrap();
    assert!(g.invariant_holds());
    assert_eq!(g.len(), old_fragment.lower_bound());
    assert_eq!(
        g.validate(&old_fragment),
        Err(InvalidFragment::WrongInstance)
    );
}

#[test]
fn condvar_rechecks_predicate_and_observes_reacquired_state() {
    let pair = Arc::new((Mutex::new(BufferState::new(Vec::new())), Condvar::new()));
    let (ack_tx, ack_rx) = mpsc::channel();
    let mut guard = pair.0.lock().unwrap();
    let other = Arc::clone(&pair);
    let worker = thread::spawn(move || {
        {
            let mut g = other.0.lock().unwrap();
            g.append(1);
            other.1.notify_all();
        }
        ack_rx.recv().unwrap(); // first wake was observed with ready still false
        {
            let mut g = other.0.lock().unwrap();
            g.append(2);
            g.set_ready(true);
            other.1.notify_all();
        }
    });
    let mut acknowledged = false;
    let mut wakes = 0;
    while !guard.ready() {
        guard = pair.1.wait(guard).unwrap();
        wakes += 1;
        assert!(guard.invariant_holds());
        if !guard.ready() && guard.len() == 1 && !acknowledged {
            ack_tx.send(()).unwrap();
            acknowledged = true;
        }
    }
    assert!(acknowledged && wakes >= 2);
    assert_eq!(guard.len(), 2);
    drop(guard);
    worker.join().unwrap();
}

#[test]
fn condvar_poison_returns_valid_reacquired_guard() {
    let pair = Arc::new((Mutex::new(BufferState::new(vec![])), Condvar::new()));
    let mut guard = pair.0.lock().unwrap();
    let other = Arc::clone(&pair);
    let worker = thread::spawn(move || {
        let mut g = other.0.lock().unwrap();
        g.append(1);
        g.set_ready(true);
        other.1.notify_all();
        panic!("poison before waiter reacquires");
    });
    loop {
        match pair.1.wait(guard) {
            Ok(g) => {
                assert!(!g.ready());
                guard = g;
            }
            Err(e) => {
                guard = e.into_inner();
                assert!(guard.ready() && guard.invariant_holds());
                break;
            }
        }
    }
    drop(guard);
    assert!(worker.join().is_err());
}

#[test]
fn reentrant_try_lock_fails_without_destroying_outer_facts() {
    let m = Mutex::new(BufferState::new(vec![1]));
    let g = m.lock().unwrap();
    assert!(matches!(m.try_lock(), Err(TryLockError::WouldBlock)));
    assert!(g.invariant_holds());
    assert_eq!(g.len(), 1);
}

#[test]
fn fragment_can_outlive_owner_without_granting_memory_access() {
    let mut f = {
        let mut s = BufferState::new(vec![1, 2]);
        s.fragment(2).unwrap()
    };
    f.weaken(1).unwrap();
    // Fragment exposes only a bound; get also requires a live matching State.
    assert_eq!(f.lower_bound(), 1);
}

#[test]
fn memory_permission_is_zero_sized() {
    assert_eq!(std::mem::size_of::<MemoryPermit<String>>(), 0);
    assert!(!std::mem::needs_drop::<MemoryPermit<String>>());
}

#[test]
fn negative_control_poison_alone_does_not_repair_an_invariant() {
    let m = Mutex::new((vec![1], 1));
    assert!(
        catch_unwind(AssertUnwindSafe(|| {
            let mut g = m.lock().unwrap();
            g.0.push(2); // no protected edit, and the length witness is now stale
            panic!("invalid ordinary Rust payload");
        }))
        .is_err()
    );
    let g = m.lock().err().unwrap().into_inner();
    assert_ne!(g.0.len(), g.1);
}
