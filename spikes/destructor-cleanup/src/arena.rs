//! Runtime diagnostic mirror of ArenaState, not erased resource semantics.
//! exact/instance are deliberately observable audit state for the experiment.
use crate::tokens::{Perm, split_off, update_in_place};
pub struct Slots;
struct State<T> {
    items: Vec<T>,
    root: Perm<Slots>,
    exact: usize,
}
pub struct Arena<T> {
    state: State<T>,
}
pub struct Handle {
    pub index: usize,
    _lower: Perm<Slots>,
}
struct AbortOnUnwind(bool);
impl Drop for AbortOnUnwind {
    fn drop(&mut self) {
        if self.0 {
            std::process::abort();
        }
    }
}
impl<T> Arena<T> {
    pub fn new() -> Self {
        Self {
            state: State {
                items: Vec::new(),
                root: Perm::after_contract(),
                exact: 0,
            },
        }
    }
    pub fn len(&self) -> usize {
        self.state.items.len()
    }
    pub fn is_empty(&self) -> bool {
        self.state.items.is_empty()
    }
    pub fn alloc(&mut self, value: T) -> Handle {
        self.alloc_probe(value, false)
    }
    pub fn alloc_probe(&mut self, value: T, panic_inside: bool) -> Handle {
        assert_eq!(self.state.exact, self.state.items.len()); // frozen entry relation
        let r = &mut self.state; // ONE acquisition of the entire related group
        let mut guard = AbortOnUnwind(true); // hand-lowered I01 policy, call only
        let h = alloc_state(r, value, panic_inside);
        guard.0 = false;
        assert_eq!(self.state.exact, self.state.items.len()); // immediate obligation
        h
    }
}
impl<T> Default for Arena<T> {
    fn default() -> Self {
        Self::new()
    }
}
fn alloc_state<T>(s: &mut State<T>, value: T, panic_inside: bool) -> Handle {
    let index = s.items.len();
    s.items.push(value);
    if panic_inside {
        panic!("between related updates");
    }
    update_in_place(&mut s.root); // audit counterpart of the erased growth update
    s.exact += 1;
    let lower = split_off(&mut s.root);
    Handle {
        index,
        _lower: lower,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grouped_helper_restores_relation() {
        let mut a = Arena::new();
        for i in 0..20 {
            assert_eq!(a.alloc(i).index, i);
            assert_eq!(a.len(), i + 1);
        }
    }
    #[test]
    fn unguarded_helper_can_leave_relation_broken() {
        let mut state = State {
            items: Vec::new(),
            root: Perm::after_contract(),
            exact: 0,
        };
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| alloc_state(
                &mut state, 7, true
            )))
            .is_err()
        );
        assert_eq!(state.items.len(), 1);
        assert_eq!(state.exact, 0);
        // Plain audit data has no proof field: this is why I01's guard is required.
    }
}
