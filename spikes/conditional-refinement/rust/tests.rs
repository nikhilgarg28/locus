use conditional_probe::*;
use std::hash::{BuildHasher, Hash, Hasher};

#[test]
fn native_relay_accepts_ordinary_500() {
    assert_eq!(Relay.read_one(&mut Ordinary(500)), 500);
    assert_eq!(Relay.read_one(&mut Small(7)), 3);
}

#[test]
fn key_matches_both_models_for_sample_states() {
    for seed in [0, 1, 555, u64::MAX] {
        for id in [0, 256, u32::MAX] {
            for kind in [0, 17, 255] {
                let k = Key { id, kind };
                let mut tagged = Tagged(seed);
                let mut sum = ByteSum(seed);
                k.hash(&mut tagged);
                k.hash(&mut sum);
                assert_eq!(tagged.0, run(seed, &trace(&k), tagged_step));
                assert_eq!(sum.0, run(seed, &trace(&k), sum_step));
            }
        }
    }
}

#[test]
fn native_only_hasher_is_usable() {
    let k = Key { id: 42, kind: 3 };
    let mut h = std::collections::hash_map::DefaultHasher::new();
    k.hash(&mut h);
    let mut reference = std::collections::hash_map::DefaultHasher::new();
    reference.write_u32(42);
    reference.write_u8(3);
    assert_eq!(h.finish(), reference.finish());
}

#[test]
fn default_write_u32_requires_its_own_correspondence() {
    let mut h = ByteSum(0);
    h.write_u32(256);
    assert_eq!(h.finish(), 1);
    assert_ne!(h.finish(), 256); // A word-add model would be wrong.
    assert_eq!(
        sum_step(7, &Event::U32(256)),
        sum_step(7, &Event::Bytes(256u32.to_ne_bytes().to_vec()))
    );
}

#[test]
fn one_hasher_can_hide_wrong_event_order() {
    let a = vec![Event::U32(12), Event::U8(3)];
    let b = vec![Event::U8(3), Event::U32(12)];
    assert_eq!(run(0, &a, sum_step), run(0, &b, sum_step));
    assert_ne!(run(0, &a, tagged_step), run(0, &b, tagged_step));
}

#[test]
fn concatenation_composes_at_sample_inputs() {
    let a = trace(&Key { id: 1, kind: 2 });
    let b = trace(&Key { id: 3, kind: 4 });
    let mut ab = a.clone();
    ab.extend(b.clone());
    assert_eq!(
        run(19, &ab, tagged_step),
        run(run(19, &a, tagged_step), &b, tagged_step)
    );
}

#[test]
fn builders_supply_equal_initial_states_and_hash_one() {
    let b = Seeded(77);
    let key = Key { id: 12, kind: 4 };
    assert_eq!(b.build_hasher().0, b.build_hasher().0);
    assert_eq!(b.hash_one(key), run(77, &trace(&key), tagged_step));
    assert_ne!(Seeded(78).hash_one(key), b.hash_one(key));
}

#[test]
fn implementation_level_native_bound_stays_weak() {
    assert!(Wrapper(NativeEqOnly(5)) == Wrapper(NativeEqOnly(5)));
    assert!(Wrapper(5u32) == Wrapper(5u32));
}

#[test]
fn string_and_str_native_paths_match_for_this_recorder() {
    let s = String::from("locus");
    let mut a = Recorder::default();
    let mut b = Recorder::default();
    s.hash(&mut a);
    s.as_str().hash(&mut b);
    assert_eq!(a.0, b.0);
    // This does not certify StdText for arbitrary refined hashers.
}

#[test]
fn erasure_does_not_prove_sealed_invariant() {
    let (n, _erased_proof) = erase_only_bad_sealed(&mut Ordinary(500));
    assert!(n >= 4);
}

#[test]
fn catching_panic_exposes_partial_state_in_rust() {
    let mut h = PanicsAfterWrite {
        state: 0,
        invariant: true,
    };
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| h.write(&[1, 2])));
    assert!(outcome.is_err());
    assert_eq!(h.state, 2);
    assert!(!h.invariant); // Locus's existing invariant rules must reject this model.
}

#[test]
fn whole_value_replacement_preserves_invariant_on_unwind() {
    struct Valid {
        count: u32,
        complement: u32,
    }
    let mut value = Valid {
        count: 0,
        complement: u32::MAX,
    };
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        value = Valid {
            count: 7,
            complement: u32::MAX - 7,
        };
        panic!("after valid whole-value replacement");
    }));
    assert!(outcome.is_err());
    assert_eq!(value.count + value.complement, u32::MAX);
}

#[test]
fn future_loop_runtime_body_remains_native() {
    let keys = [Key { id: 1, kind: 2 }, Key { id: 3, kind: 4 }];
    let mut h = Tagged(11);
    for k in &keys {
        k.hash(&mut h);
    }
    let events: Vec<_> = keys.iter().flat_map(trace).collect();
    assert_eq!(h.finish(), run(11, &events, tagged_step));
}
