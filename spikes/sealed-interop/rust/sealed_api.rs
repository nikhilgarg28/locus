//! Manual mirror of an eligible Locus Rust export. The proof marker has no law.
#![forbid(unsafe_code)]

#[derive(Clone, Copy)]
struct ErasedProof;

// repr(transparent) is chosen for this mirror, not required by the Locus design.
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct Small {
    value: u32,
    _bounded: ErasedProof,
}

impl Small {
    // Native callers can establish the precondition by a runtime branch.
    pub fn try_new(value: u32) -> Option<Self> {
        if value < 100 {
            Some(Self {
                value,
                _bounded: ErasedProof,
            })
        } else {
            None
        }
    }

    pub fn reduced(value: u32) -> Self {
        Self {
            value: value % 100,
            _bounded: ErasedProof,
        }
    }

    // The Locus accessor also returns a meta proof; this export returns u32.
    pub fn value(&self) -> u32 {
        self.value
    }

    // pub(locus) is represented here by crate privacy, not public erasure.
    // This is NOT a claim that Rust has checked its proof-dependent body.
    #[allow(dead_code)]
    pub(crate) fn from_proven(value: u32) -> Self {
        Self {
            value,
            _bounded: ErasedProof,
        }
    }
}

// A real non-Copy payload: native iteration must move it, not clone its proof.
pub struct OwnedSmall {
    inner: Box<Small>,
}
impl OwnedSmall {
    pub fn reduced(value: u32) -> Self {
        Self {
            inner: Box::new(Small::reduced(value)),
        }
    }
    pub fn value(&self) -> u32 {
        self.inner.value()
    }
}

// Public sealed children can be replaced if the parent has no relation between
// them. Privacy of Small's OWN representation still applies.
pub struct Envelope {
    pub item: Small,
}

// A condition involving both children requires hiding both, not just the proof.
pub struct OrderedPair {
    low: Small,
    high: Small,
    _ordered: ErasedProof,
}
impl OrderedPair {
    pub fn new(low: Small, high: Small) -> Option<Self> {
        if low.value() <= high.value() {
            Some(Self {
                low,
                high,
                _ordered: ErasedProof,
            })
        } else {
            None
        }
    }
    pub fn values(&self) -> (u32, u32) {
        (self.low.value(), self.high.value())
    }
}
