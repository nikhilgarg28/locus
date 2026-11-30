//! Tests in a downstream crate, linked only against rlibs from prior commands.
use native_client as native;
use sealed_api::{Envelope, OrderedPair, OwnedSmall, Small};
use std::cell::{Cell, RefCell};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Mutex};

#[test]
fn constructor_checks_native_inputs() {
    for n in 0..500 {
        match Small::try_new(n) {
            Some(x) => {
                assert!(n < 100);
                assert_eq!(x.value(), n);
            }
            None => assert!(n >= 100),
        }
        assert!(Small::reduced(n).value() < 100);
    }
}

#[test]
fn output_meta_erases_to_native_signature_and_size() {
    let read: fn(&Small) -> u32 = Small::value;
    assert_eq!(read(&Small::reduced(107)), 7);
    assert_eq!(std::mem::size_of::<Small>(), std::mem::size_of::<u32>());
}

#[test]
fn native_vec_option_moves_noncopy_value() {
    let x = native::reverse_pop(vec![OwnedSmall::reduced(107), OwnedSmall::reduced(208)]).unwrap();
    assert_eq!(x.value(), 7); // Operational result; not an exported Locus theorem.
    assert!(native::reverse_pop::<OwnedSmall>(vec![]).is_none());
}

#[test]
fn copy_through_cell_and_replacement_loses_old_value() {
    let cell = Cell::new(Small::reduced(7));
    let old = cell.replace(Small::reduced(99));
    assert_eq!(old.value(), 7);
    assert_eq!(native::cell_read(&cell).value(), 99);
}

#[test]
fn mutable_handoff_preserves_invariant_not_identity() {
    let mut x = Small::reduced(7);
    let old = native::replace_with(&mut x, Small::reduced(23));
    assert_eq!(old.value(), 7);
    assert_eq!(x.value(), 23);
    assert!(x.value() < 100);
}

#[test]
fn refcell_guard_reads_current_sealed_payload() {
    let c = RefCell::new(Small::reduced(7));
    *c.borrow_mut() = Small::reduced(42);
    assert_eq!(c.borrow().value(), 42);
}

#[test]
fn forgotten_guard_does_not_invalidate_payload() {
    let mut c = RefCell::new(Small::reduced(7));
    let mut guard = c.borrow_mut();
    *guard = Small::reduced(42);
    std::mem::forget(guard);
    assert!(c.try_borrow().is_err());
    // Exclusive ownership still allows get_mut; validity cannot depend on Drop.
    assert_eq!(c.get_mut().value(), 42);
}

#[test]
fn poison_recovery_keeps_valid_replacement() {
    let m = Mutex::new(Small::reduced(7));
    assert!(
        catch_unwind(AssertUnwindSafe(|| {
            let mut guard = m.lock().unwrap();
            *guard = Small::reduced(42);
            panic!("poison after whole-value replacement");
        }))
        .is_err()
    );
    let guard = match m.lock() {
        Ok(g) => g,
        Err(e) => e.into_inner(),
    };
    assert_eq!(guard.value(), 42);
}

#[test]
fn valid_small_crosses_real_thread_boundary() {
    let shared = Arc::new(Mutex::new(Small::reduced(7)));
    let other = shared.clone();
    std::thread::spawn(move || *other.lock().unwrap() = Small::reduced(51))
        .join()
        .unwrap();
    assert_eq!(shared.lock().unwrap().value(), 51);
}

#[test]
fn native_iterator_invokes_plain_callback_returning_sealed_values() {
    let xs = native::map_collect(vec![107, 208, 399], Small::reduced);
    assert_eq!(
        xs.iter().map(Small::value).collect::<Vec<_>>(),
        vec![7, 8, 99]
    );
    let captured = Small::reduced(23);
    assert_eq!(native::invoke(move || captured).value(), 23);
}

struct SmallSource(Option<Small>);
impl native::Source for SmallSource {
    type Item = Small;
    fn next_item(&mut self) -> Option<Small> {
        self.0.take()
    }
}

#[test]
fn associated_types_and_plain_dyn_preserve_sealing() {
    assert_eq!(
        native::associated_item(SmallSource(Some(Small::reduced(71))))
            .unwrap()
            .value(),
        71
    );
    let mut src = SmallSource(Some(Small::reduced(81)));
    assert_eq!(native::from_dyn(&mut src).unwrap().value(), 81);
    assert!(native::from_dyn(&mut src).is_none());
}

#[test]
fn native_unwind_leaves_type_valid_but_changes_value() {
    let mut x = Small::reduced(7);
    assert!(catch_unwind(AssertUnwindSafe(|| native::replace_then_panic(&mut x))).is_err());
    assert_eq!(x.value(), 99);
}

#[test]
fn public_sealed_child_is_replaceable_without_parent_invariant() {
    let mut env = Envelope {
        item: Small::reduced(7),
    };
    env.item = Small::reduced(93);
    assert_eq!(env.item.value(), 93);
    assert!(OrderedPair::new(Small::reduced(80), Small::reduced(20)).is_none());
}

#[test]
fn counterexample_private_proof_does_not_protect_public_data() {
    let mut x = bad_exports::PublicField::new();
    x.value = 500;
    assert!(x.value >= 100);
}

#[test]
fn counterexample_loose_proof_pair_is_not_sealed() {
    let mut pair = bad_exports::loose_certificate();
    pair.0 = 500;
    assert!(pair.0 >= 100); // The old proof marker still exists.
}

#[test]
fn counterexample_erasing_required_proof_input_exposes_bad_constructor() {
    let x = bad_exports::BadSmall::from_proven_bad(500);
    assert!(x.value() >= 100);
}

#[test]
fn counterexample_native_derive_does_not_verify_invariant() {
    assert_eq!(bad_exports::Positive::default().value(), 0);
}

#[test]
fn counterexample_plain_callback_result_has_no_meta_contract() {
    // Both functions have exactly the same Rust type. One returns an unbounded
    // result. Casting back to a certified callback cannot be justified by rustc.
    assert_eq!(native::plain_result(|n| Small::reduced(n).value()), 7);
    assert_eq!(native::plain_result(|_| 500), 500);
    // Even a callback with a true bound cannot constrain an arbitrary native
    // intermediary's result. Its own contract must connect the two.
    assert_eq!(native::ignore_callback(|n| Small::reduced(n).value()), 500);
}

#[test]
fn counterexample_rust_valid_bits_can_break_locus_invariant() {
    // repr(transparent), an unrestricted u32, and inhabited alignment-1 ZST:
    // this transmute is valid Rust in this MIRROR, not a Locus-valid construction.
    // It exercises assumed.unsafe.invariants, not a safe export vulnerability.
    let forged = unsafe { std::mem::transmute::<u32, Small>(500) };
    assert_eq!(forged.value(), 500);
}
