//! Executable generic API with runtime descriptors (not the ZST lowering).
//! Resource laws must be proved in Locus; this Rust trait cannot enforce them.
//! This module grants NO memory/file authority. No unsafe code is used here.
use std::sync::atomic::{AtomicU64, Ordering};

pub trait Resource: Clone + Eq {
    fn empty() -> Self;
    fn join(a: &Self, b: &Self) -> Self;
    fn valid(&self) -> bool;
}

static NEXT: AtomicU64 = AtomicU64::new(0);
fn fresh() -> u64 {
    let mut old = NEXT.load(Ordering::Relaxed);
    loop {
        let next = old.checked_add(1).expect("audit identity space exhausted");
        match NEXT.compare_exchange_weak(old, next, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => return old,
            Err(actual) => old = actual,
        }
    }
}

pub struct AuditPerm<R: Resource> {
    instance: u64,
    holding: u64,
    piece: R,
}

impl<R: Resource> AuditPerm<R> {
    pub fn create(piece: R) -> Option<Self> {
        if !piece.valid() {
            return None;
        }
        Some(Self {
            instance: fresh(),
            holding: fresh(),
            piece,
        })
    }
    pub fn piece(&self) -> &R {
        &self.piece
    }
    pub fn instance(&self) -> u64 {
        self.instance
    }
    pub fn split(self, a: R, b: R) -> Result<(Self, Self), Self> {
        if R::join(&a, &b) != self.piece {
            return Err(self);
        }
        Ok((
            Self {
                instance: self.instance,
                holding: fresh(),
                piece: a,
            },
            Self {
                instance: self.instance,
                holding: fresh(),
                piece: b,
            },
        ))
    }
    pub fn join(self, other: Self) -> Result<Self, (Self, Self)> {
        if self.instance != other.instance {
            return Err((self, other));
        }
        let piece = R::join(&self.piece, &other.piece);
        if !piece.valid() {
            return Err((self, other));
        }
        Ok(Self {
            instance: self.instance,
            holding: fresh(),
            piece,
        })
    }
    /// A production proof API must establish separation without these IDs.
    pub fn validate_pair(&self, other: &Self) -> bool {
        self.instance == other.instance
            && self.holding != other.holding
            && R::join(&self.piece, &other.piece).valid()
    }
    /// Diagnostic simulator ONLY. Checks precisely the supplied finite frames.
    /// Not the proposed production API: Locus requires forall-frame evidence.
    pub fn update_in_finite_model(self, new: R, frames: &[R]) -> Result<Self, Self> {
        if frames
            .iter()
            .any(|f| R::join(&self.piece, f).valid() && !R::join(&new, f).valid())
        {
            return Err(self);
        }
        Ok(Self {
            instance: self.instance,
            holding: fresh(),
            piece: new,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExclusiveState {
    Empty,
    Own(bool),
    Invalid,
}
impl Resource for ExclusiveState {
    fn empty() -> Self {
        Self::Empty
    }
    fn join(a: &Self, b: &Self) -> Self {
        match (a, b) {
            (Self::Invalid, _) | (_, Self::Invalid) => Self::Invalid,
            (Self::Empty, x) | (x, Self::Empty) => x.clone(),
            _ => Self::Invalid,
        }
    }
    fn valid(&self) -> bool {
        *self != Self::Invalid
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Slots {
    Piece { exact: Option<u64>, lower: u64 },
    Invalid,
}
impl Resource for Slots {
    fn empty() -> Self {
        Self::Piece {
            exact: None,
            lower: 0,
        }
    }
    fn join(a: &Self, b: &Self) -> Self {
        match (a, b) {
            (
                Self::Piece {
                    exact: a,
                    lower: al,
                },
                Self::Piece {
                    exact: b,
                    lower: bl,
                },
            ) if a.is_none() || b.is_none() => Self::Piece {
                exact: a.or(*b),
                lower: (*al).max(*bl),
            },
            _ => Self::Invalid,
        }
    }
    fn valid(&self) -> bool {
        match self {
            Self::Invalid => false,
            Self::Piece { exact, lower } => exact.is_none_or(|n| *lower <= n),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shares {
    Empty,
    Piece { quarters: Quarters, value: bool },
    Invalid,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quarters {
    One = 1,
    Two = 2,
    Three = 3,
    Four = 4,
}
impl Resource for Shares {
    fn empty() -> Self {
        Self::Empty
    }
    fn join(a: &Self, b: &Self) -> Self {
        match (a, b) {
            (Self::Invalid, _) | (_, Self::Invalid) => Self::Invalid,
            (Self::Empty, x) | (x, Self::Empty) => x.clone(),
            (
                Self::Piece {
                    quarters: a,
                    value: av,
                },
                Self::Piece {
                    quarters: b,
                    value: bv,
                },
            ) => {
                let q = match *a as u8 + *b as u8 {
                    2 => Some(Quarters::Two),
                    3 => Some(Quarters::Three),
                    4 => Some(Quarters::Four),
                    _ => None,
                };
                match q {
                    Some(q) if av == bv => Self::Piece {
                        quarters: q,
                        value: *av,
                    },
                    _ => Self::Invalid,
                }
            }
        }
    }
    fn valid(&self) -> bool {
        *self != Self::Invalid
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fractional_split_join_and_failed_split_preserve_ownership() {
        let half = Shares::Piece {
            quarters: Quarters::Two,
            value: false,
        };
        let p = AuditPerm::create(Shares::Piece {
            quarters: Quarters::Four,
            value: false,
        })
        .unwrap();
        let p = p.split(half.clone(), Shares::Empty).err().unwrap();
        let (a, b) = p.split(half.clone(), half).ok().unwrap();
        assert!(a.validate_pair(&b));
        assert!(!a.validate_pair(&a));
        let whole = a.join(b).ok().unwrap();
        assert_eq!(
            *whole.piece(),
            Shares::Piece {
                quarters: Quarters::Four,
                value: false
            }
        );
    }
    #[test]
    fn arena_lower_bound_can_duplicate() {
        let piece = Slots::Piece {
            exact: None,
            lower: 7,
        };
        let p = AuditPerm::create(piece.clone()).unwrap();
        let (a, b) = p.split(piece.clone(), piece).ok().unwrap();
        assert!(a.validate_pair(&b));
    }
    #[test]
    fn distinct_instances_rejected_and_both_tokens_returned() {
        let a = AuditPerm::create(ExclusiveState::Own(false)).unwrap();
        let b = AuditPerm::create(ExclusiveState::Empty).unwrap();
        let (a, b) = a.join(b).err().unwrap();
        assert_ne!(a.instance(), b.instance());
    }
    #[test]
    fn exclusive_update_is_not_an_external_effect() {
        let frames = [
            ExclusiveState::Empty,
            ExclusiveState::Own(false),
            ExclusiveState::Own(true),
            ExclusiveState::Invalid,
        ];
        let p = AuditPerm::create(ExclusiveState::Own(false)).unwrap();
        let p = p
            .update_in_finite_model(ExclusiveState::Own(true), &frames)
            .ok()
            .unwrap();
        assert_eq!(*p.piece(), ExclusiveState::Own(true)); // no OS operation occurred
    }
}
