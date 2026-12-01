//! Deliberately wrong export mirrors. Safe Rust accepts every example here.
//! The Locus source/export checker must reject them for the stated reasons.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Default)]
pub struct Proof(());

pub struct PublicField {
    pub value: u32,
    _proof: Proof,
}
impl PublicField {
    pub fn new() -> Self {
        Self {
            value: 7,
            _proof: Proof(()),
        }
    }
}

pub fn loose_certificate() -> (u32, Proof) {
    (7, Proof(()))
}

pub struct BadSmall {
    value: u32,
    _proof: Proof,
}
impl BadSmall {
    // Bad erasure of from_proven(value, proof_of_bound): Rust has no precondition.
    pub fn from_proven_bad(value: u32) -> Self {
        Self {
            value,
            _proof: Proof(()),
        }
    }
    pub fn value(&self) -> u32 {
        self.value
    }
}

// If the Locus invariant were value > 0, deriving native Default alone would
// manufacture a false erased proof. A Locus derive must establish the invariant.
#[derive(Default)]
pub struct Positive {
    value: u32,
    _positive: Proof,
}
impl Positive {
    pub fn value(&self) -> u32 {
        self.value
    }
}
