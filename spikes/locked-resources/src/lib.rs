//! Rust ownership/concurrency mirror plus MATERIALIZED resource descriptions.
//! Not Locus erasure, a memory bridge, or a concurrency/resource soundness proof.
#![forbid(unsafe_code)]

pub mod algebra;
use algebra::Piece;
use std::marker::PhantomData;
use std::sync::Arc;

/// No constructor outside this module, Copy, Clone, or Drop. PhantomData<T>
/// retains the typed authority's conservative ownership/auto-trait restrictions.
pub struct MemoryPermit<T> {
    _owns: PhantomData<T>,
}

/// Vec supplies actual allocation safety here. The ZST models ownership shape,
/// not a proven Locus physical correspondence. No raw pointer API is exposed.
pub struct Buffer<T> {
    values: Vec<T>,
    _permit: MemoryPermit<T>,
}

impl<T> Buffer<T> {
    fn new(values: Vec<T>) -> Self {
        Self {
            values,
            _permit: MemoryPermit { _owns: PhantomData },
        }
    }
}

#[derive(Debug)]
struct Instance;

#[derive(Debug)]
struct Authority {
    instance: Arc<Instance>,
    exact: usize,
}

/// Non-Copy runtime model of a lower-bound fragment. Identity and bound are
/// instrumented data in this experiment; Locus would erase their descriptions.
#[derive(Debug)]
pub struct Fragment {
    instance: Arc<Instance>,
    lower: usize,
}

impl Fragment {
    pub fn lower_bound(&self) -> usize {
        self.lower
    }

    /// Frame-preserving weakening needs no lock or access to authority.
    pub fn weaken(&mut self, lower: usize) -> Result<(), InvalidFragment> {
        if lower > self.lower {
            return Err(InvalidFragment::Strengthening);
        }
        self.lower = lower;
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum InvalidFragment {
    WrongInstance,
    OutOfRange,
    Strengthening,
}

/// Ordinary sealed payload for Mutex. Its invariant concerns its OWN fields:
/// authoritative length equals the real initialized sequence length.
pub struct BufferState<T> {
    buffer: Buffer<T>,
    auth: Authority,
    ready: bool,
}

impl<T> BufferState<T> {
    pub fn new(values: Vec<T>) -> Self {
        let exact = values.len();
        Self {
            buffer: Buffer::new(values),
            auth: Authority {
                instance: Arc::new(Instance),
                exact,
            },
            ready: false,
        }
    }
    pub fn invariant_holds(&self) -> bool {
        self.buffer.values.len() == self.auth.exact
    }
    pub fn len(&self) -> usize {
        self.buffer.values.len()
    }
    pub fn is_empty(&self) -> bool {
        self.buffer.values.is_empty()
    }
    pub fn ready(&self) -> bool {
        self.ready
    }
    pub fn set_ready(&mut self, ready: bool) {
        self.ready = ready;
    }

    /// Hand-lowered edit boundary. All callbacks and the final invariant check
    /// are inside protection. The function is private; callers cannot forget or
    /// disarm the protection, inspect an incomplete State, or retain field loans.
    fn edit<R>(&mut self, f: impl FnOnce(&mut Vec<T>, &mut Authority) -> R) -> R {
        struct AbortIfEscaped(bool);
        impl Drop for AbortIfEscaped {
            fn drop(&mut self) {
                if self.0 {
                    std::process::abort();
                }
            }
        }
        let mut protection = AbortIfEscaped(true);
        let result = f(&mut self.buffer.values, &mut self.auth);
        assert!(self.invariant_holds());
        protection.0 = false;
        result
    }

    pub fn append(&mut self, value: T) -> Fragment {
        self.edit(|values, auth| {
            values.push(value);
            auth.exact = values.len();
            Fragment {
                instance: Arc::clone(&auth.instance),
                lower: auth.exact,
            }
        })
    }

    /// Materialized model of minting a persistent lower fragment from authority.
    /// The Locus implementation owes an update-and-split proof, not just a copy.
    pub fn fragment(&mut self, lower: usize) -> Result<Fragment, InvalidFragment> {
        if lower > self.len() {
            return Err(InvalidFragment::OutOfRange);
        }
        Ok(Fragment {
            instance: Arc::clone(&self.auth.instance),
            lower,
        })
    }

    pub fn validate(&self, fragment: &Fragment) -> Result<(), InvalidFragment> {
        if !Arc::ptr_eq(&self.auth.instance, &fragment.instance) {
            return Err(InvalidFragment::WrongInstance);
        }
        let auth = Piece::authority(self.auth.exact);
        let lower = Piece::lower(fragment.lower);
        assert_ne!(auth, lower); // different constructors refute sameness here
        if auth.join(lower).valid() {
            Ok(())
        } else {
            Err(InvalidFragment::OutOfRange)
        }
    }

    pub fn get(&self, fragment: &Fragment, index: usize) -> Result<&T, InvalidFragment> {
        self.validate(fragment)?;
        if index >= fragment.lower {
            return Err(InvalidFragment::OutOfRange);
        }
        Ok(&self.buffer.values[index])
    }

    pub fn into_values(self) -> Vec<T> {
        self.buffer.values
    }

    /// Only for the child-process abort test. It breaks the materialized
    /// invariant and unwinds inside edit; it cannot return an invalid State.
    #[doc(hidden)]
    pub fn abort_probe(&mut self, value: T) {
        self.edit(|values, _auth| {
            values.push(value);
            panic!("inside protected edit");
        });
    }
}
