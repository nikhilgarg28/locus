//! A mutex can transport a non-Copy ZST. It does not restore arbitrary invariants.
use crate::{Exclusive, Perm, fresh_exclusive};
use std::sync::Mutex;
pub struct ProtectedCounter {
    inner: Mutex<(u64, Perm<Exclusive>)>,
}
impl Default for ProtectedCounter {
    fn default() -> Self {
        Self {
            inner: Mutex::new((0, fresh_exclusive())),
        }
    }
}
impl ProtectedCounter {
    pub fn increment(&self) {
        let mut g = self.inner.lock().unwrap();
        g.0 += 1;
    }
    pub fn value(&self) -> u64 {
        self.inner.lock().unwrap().0
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mutex_transfers_exclusive_access_to_the_package() {
        let c = std::sync::Arc::new(ProtectedCounter::default());
        let mut threads = Vec::new();
        for _ in 0..4 {
            let c = c.clone();
            threads.push(std::thread::spawn(move || {
                for _ in 0..250 {
                    c.increment();
                }
            }));
        }
        for t in threads {
            t.join().unwrap();
        }
        assert_eq!(c.value(), 1000);
    }
    #[test]
    fn poison_recovery_does_not_reestablish_a_logical_invariant() {
        let m = Mutex::new((50_u32, 50_u32, fresh_exclusive()));
        let result = std::panic::catch_unwind(|| {
            let mut g = m.lock().unwrap();
            g.0 = 20; // intended invariant a+b=100 is now broken
            panic!("before restoring b");
        });
        assert!(result.is_err());
        let g = match m.lock() {
            Ok(_) => panic!("expected poison"),
            Err(e) => e.into_inner(),
        };
        assert_ne!(g.0 + g.1, 100); // counterexample to an unconditional lock contract
    }
    #[test]
    fn forgotten_guard_keeps_authority_unavailable() {
        let m = Mutex::new(fresh_exclusive());
        std::mem::forget(m.lock().unwrap());
        assert!(matches!(
            m.try_lock(),
            Err(std::sync::TryLockError::WouldBlock)
        ));
    }
}
