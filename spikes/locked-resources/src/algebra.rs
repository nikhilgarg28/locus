//! Executable finite-model vocabulary, not logical axioms or a kernel proof.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Piece {
    Conflict,
    Defined { exact: Option<usize>, lower: usize },
}

impl Piece {
    pub const fn empty() -> Self {
        Self::Defined {
            exact: None,
            lower: 0,
        }
    }
    pub const fn authority(n: usize) -> Self {
        Self::Defined {
            exact: Some(n),
            lower: 0,
        }
    }
    pub const fn lower(n: usize) -> Self {
        Self::Defined {
            exact: None,
            lower: n,
        }
    }
    pub fn join(self, other: Self) -> Self {
        match (self, other) {
            (Self::Defined { exact: a, lower: x }, Self::Defined { exact: b, lower: y }) => {
                if a.is_some() && b.is_some() {
                    Self::Conflict
                } else {
                    Self::Defined {
                        exact: a.or(b),
                        lower: x.max(y),
                    }
                }
            }
            _ => Self::Conflict,
        }
    }
    pub fn valid(self) -> bool {
        match self {
            Self::Conflict => false,
            Self::Defined { exact: None, .. } => true,
            Self::Defined {
                exact: Some(n),
                lower,
            } => lower <= n,
        }
    }
}
