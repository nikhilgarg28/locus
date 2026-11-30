use locked_resources_spike::algebra::Piece;

fn universe() -> Vec<Piece> {
    let mut values = vec![Piece::Conflict];
    for lower in 0..=4 {
        values.push(Piece::Defined { exact: None, lower });
        for exact in 0..=4 {
            values.push(Piece::Defined {
                exact: Some(exact),
                lower,
            });
        }
    }
    values
}

#[test]
fn finite_algebra_unit_commutativity_associativity_and_valid_part() {
    let values = universe();
    assert_eq!(values.len(), 31);
    for &a in &values {
        assert_eq!(a.join(Piece::empty()), a);
        for &b in &values {
            assert_eq!(a.join(b), b.join(a));
            if a.join(b).valid() {
                assert!(a.valid() && b.valid());
            }
            for &c in &values {
                assert_eq!(a.join(b).join(c), a.join(b.join(c)));
            }
        }
    }
}

#[test]
fn finite_growth_and_weakening_preserve_every_sampled_frame() {
    for old in 0..=4 {
        for new in old..=4 {
            for frame in universe() {
                if Piece::authority(old).join(frame).valid() {
                    assert!(Piece::authority(new).join(frame).valid());
                }
                if Piece::lower(new).join(frame).valid() {
                    assert!(Piece::lower(old).join(frame).valid());
                }
            }
        }
    }
}

#[test]
fn shrinking_authority_has_a_counterexample_frame() {
    for old in 1..=4 {
        let frame = Piece::lower(old);
        assert!(Piece::authority(old).join(frame).valid());
        assert!(!Piece::authority(old - 1).join(frame).valid());
    }
}

#[test]
fn minting_lower_piece_has_update_then_split_shape() {
    for n in 0..=4 {
        for k in 0..=n {
            let old = Piece::authority(n);
            let combined = old.join(Piece::lower(k));
            for frame in universe() {
                if old.join(frame).valid() {
                    assert!(combined.join(frame).valid());
                }
            }
            assert_eq!(combined, Piece::authority(n).join(Piece::lower(k)));
        }
    }
}

#[test]
fn aliased_authority_needs_shared_validation_disjunction() {
    let a = Piece::authority(2);
    assert!(!a.join(a).valid());
    let shared_rule = |x: Piece, y: Piece| x.join(y).valid() || x == y;
    assert!(shared_rule(a, a));
    let fragment = Piece::lower(1);
    assert_ne!(a, fragment);
    assert!(shared_rule(a, fragment) && a.join(fragment).valid());
}
