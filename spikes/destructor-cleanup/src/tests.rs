use crate::memory::audit::{self, Event};
use crate::{AllocError, Buffer, Owned};
use std::cell::Cell;
use std::marker::PhantomPinned;
use std::panic::{AssertUnwindSafe, catch_unwind};

#[derive(Debug)]
struct Tracer {
    id: usize,
    panic: bool,
    address: Cell<*const Tracer>,
    _pin: PhantomPinned,
}
impl Tracer {
    fn new(id: usize, panic: bool) -> Self {
        Self {
            id,
            panic,
            address: Cell::new(std::ptr::null()),
            _pin: PhantomPinned,
        }
    }
    fn remember(&self) {
        self.address.set(self);
    }
}
impl Drop for Tracer {
    fn drop(&mut self) {
        if !self.address.get().is_null() {
            assert!(std::ptr::eq(self.address.get(), self), "pointee moved");
        }
        audit::record(Event::Element(self.id));
        if self.panic {
            panic!("element {}", self.id);
        }
    }
}
fn elements() -> Vec<usize> {
    audit::events()
        .into_iter()
        .filter_map(|e| {
            if let Event::Element(i) = e {
                Some(i)
            } else {
                None
            }
        })
        .collect()
}
fn released() -> usize {
    audit::events()
        .iter()
        .filter(|e| matches!(e, Event::Released(..)))
        .count()
}
fn retired() -> usize {
    audit::events()
        .iter()
        .filter(|e| matches!(e, Event::Retired))
        .count()
}
fn buffer(len: usize, cap: usize, panic_at: Option<usize>) -> Buffer<Tracer> {
    let mut b = Buffer::with_capacity(cap).unwrap();
    for i in 0..len {
        b.push(Tracer::new(i, Some(i) == panic_at)).unwrap();
    }
    b
}
fn panic_case(index: usize) {
    audit::reset();
    let b = buffer(3, 11, Some(index));
    for e in b.iter() {
        e.remember();
    }
    let result = catch_unwind(AssertUnwindSafe(|| drop(b.pin())));
    assert!(result.is_err());
    assert_eq!(elements(), vec![0, 1, 2]);
    assert_eq!(released(), 1);
    assert_eq!(retired(), 1);
    assert_eq!(audit::live_count(), 0);
    let events = audit::events();
    let last_element = events
        .iter()
        .rposition(|e| matches!(e, Event::Element(_)))
        .unwrap();
    let clear = events
        .iter()
        .position(|e| matches!(e, Event::Cleared(3)))
        .unwrap();
    let release = events
        .iter()
        .position(|e| matches!(e, Event::Released(..)))
        .unwrap();
    assert!(last_element < clear && clear < release);
}
#[test]
fn panic_first() {
    panic_case(0);
}
#[test]
fn panic_middle() {
    panic_case(1);
}
#[test]
fn panic_last() {
    panic_case(2);
}
#[test]
fn normal_two_elements_release_after_drops() {
    audit::reset();
    drop(buffer(2, 8, None));
    assert_eq!(elements(), vec![0, 1]);
    assert_eq!(released(), 1);
    assert_eq!(retired(), 1);
    let events = audit::events();
    assert!(
        events.iter().position(|e| *e == Event::Cleared(2)).unwrap()
            < events
                .iter()
                .position(|e| matches!(e, Event::Released(..)))
                .unwrap()
    );
}
#[test]
fn empty_nonzero_capacity_is_released() {
    audit::reset();
    drop(Buffer::<u64>::with_capacity(19).unwrap());
    assert_eq!(elements(), vec![]);
    assert_eq!(released(), 1);
    assert!(audit::events().contains(&Event::Released(19 * 8, 8)));
}
#[test]
fn zero_capacity_has_no_allocator_call() {
    audit::reset();
    drop(Buffer::<u64>::with_capacity(0).unwrap());
    assert_eq!(released(), 0);
    assert_eq!(retired(), 1);
    assert_eq!(audit::live_count(), 0);
}
#[test]
fn capacity_not_length_controls_layout() {
    audit::reset();
    let mut b = Buffer::with_capacity(64).unwrap();
    b.push(1u32).unwrap();
    b.push(2).unwrap();
    drop(b);
    assert!(audit::events().contains(&Event::Released(64 * 4, 4)));
}
#[test]
fn over_aligned_layout() {
    #[repr(align(128))]
    struct Aligned;
    #[repr(align(128))]
    struct NonZero(u8);
    audit::reset();
    let mut b = Buffer::with_capacity(7).unwrap();
    b.push(NonZero(9)).ok().unwrap();
    assert_eq!(b[0].0, 9);
    drop(b);
    assert!(audit::events().contains(&Event::Released(7 * 128, 128)));
    let z = Buffer::<Aligned>::with_capacity(3).unwrap();
    drop(z);
    assert_eq!(released(), 1);
}
#[test]
fn layout_overflow_rejected_without_allocation() {
    audit::reset();
    assert!(matches!(
        Buffer::<u64>::with_capacity(usize::MAX),
        Err(AllocError::Layout)
    ));
    assert!(audit::events().is_empty());
}
#[test]
fn owned_normal() {
    audit::reset();
    drop(Owned::new(Tracer::new(0, false)).unwrap());
    assert_eq!(elements(), vec![0]);
    assert_eq!(released(), 1);
}
#[test]
fn owned_panic_releases() {
    audit::reset();
    let owner = Owned::new(Tracer::new(0, true)).unwrap();
    assert!(catch_unwind(AssertUnwindSafe(|| drop(owner))).is_err());
    assert_eq!(elements(), vec![0]);
    assert_eq!(released(), 1);
    assert_eq!(retired(), 1);
}
#[test]
fn owned_pinned_address() {
    audit::reset();
    let owner = Owned::new(Tracer::new(0, false)).unwrap().pin();
    owner.as_ref().get_ref().remember();
    drop(owner);
    assert_eq!(elements(), vec![0]);
    assert_eq!(released(), 1);
}
#[test]
fn pinned_buffer_normal() {
    audit::reset();
    let b = buffer(3, 8, None).pin();
    for e in b.as_ref().get_ref() {
        e.remember();
    }
    drop(b);
    assert_eq!(elements(), vec![0, 1, 2]);
    assert_eq!(released(), 1);
}
#[test]
fn consuming_owned_suppresses_outer_drop() {
    audit::reset();
    let value = Owned::new(Tracer::new(4, false)).unwrap().into_inner();
    assert_eq!(released(), 1);
    assert!(elements().is_empty());
    assert!(!audit::events().contains(&Event::OuterDrop));
    drop(value);
    assert_eq!(elements(), vec![4]);
}
#[test]
fn clear_unwind_can_reuse_buffer_in_rust() {
    audit::reset();
    let mut b = buffer(3, 8, Some(1));
    assert!(catch_unwind(AssertUnwindSafe(|| b.clear())).is_err());
    assert!(b.is_empty());
    assert_eq!(elements(), vec![0, 1, 2]);
    assert_eq!(released(), 0);
    b.push(Tracer::new(9, false)).unwrap();
    drop(b);
    assert_eq!(elements(), vec![0, 1, 2, 9]);
    assert_eq!(released(), 1);
}
#[test]
fn drop_at_unwind_does_not_retry_element() {
    audit::reset();
    let mut b = buffer(3, 8, Some(2));
    assert!(catch_unwind(AssertUnwindSafe(|| b.drop_last())).is_err());
    assert_eq!(b.len(), 2);
    drop(b);
    assert_eq!(elements(), vec![2, 0, 1]);
    assert_eq!(released(), 1);
}
#[test]
fn pop_moves_without_dropping_twice() {
    audit::reset();
    let mut b = buffer(2, 8, None);
    let value = b.pop().unwrap();
    drop(b);
    drop(value);
    assert_eq!(elements(), vec![0, 1]);
    assert_eq!(released(), 1);
}
#[test]
fn element_fields_drop_before_release_even_when_body_panics() {
    struct Field;
    impl Drop for Field {
        fn drop(&mut self) {
            audit::record(Event::Element(101));
        }
    }
    struct Parent {
        _field: Field,
        _nonzero: u8,
    }
    impl Drop for Parent {
        fn drop(&mut self) {
            audit::record(Event::Element(100));
            panic!("parent");
        }
    }
    audit::reset();
    let mut b = Buffer::with_capacity(2).unwrap();
    b.push(Parent {
        _field: Field,
        _nonzero: 0,
    })
    .ok()
    .unwrap();
    assert!(catch_unwind(AssertUnwindSafe(|| drop(b))).is_err());
    assert_eq!(elements(), vec![100, 101]);
    assert_eq!(released(), 1);
}
thread_local! { static ZST_COUNT: Cell<usize> = const {Cell::new(0)}; static ZST_PANIC: Cell<Option<usize>> = const {Cell::new(None)}; }
#[repr(align(64))]
#[derive(Debug)]
struct Zst;
impl Drop for Zst {
    fn drop(&mut self) {
        let i = ZST_COUNT.with(|c| {
            let i = c.get();
            c.set(i + 1);
            i
        });
        audit::record(Event::Element(i));
        if ZST_PANIC.with(|p| p.get() == Some(i)) {
            panic!("zst");
        }
    }
}
fn zst_case(panic: Option<usize>) {
    audit::reset();
    ZST_COUNT.with(|c| c.set(0));
    ZST_PANIC.with(|p| p.set(panic));
    let mut b = Buffer::with_capacity(usize::MAX).unwrap();
    for _ in 0..4 {
        b.push(Zst).unwrap();
    }
    let result = catch_unwind(AssertUnwindSafe(|| drop(b)));
    assert_eq!(result.is_err(), panic.is_some());
    assert_eq!(elements(), vec![0, 1, 2, 3]);
    assert_eq!(released(), 0);
    assert_eq!(retired(), 1);
    assert_eq!(audit::live_count(), 0);
    ZST_PANIC.with(|p| p.set(None));
}
#[test]
fn zst_all_destructors_run() {
    zst_case(None);
}
#[test]
fn zst_remaining_destructors_run_after_panic() {
    zst_case(Some(1));
}
#[test]
fn zst_permission_and_native_sized_buffer() {
    assert_eq!(std::mem::size_of::<crate::tokens::Perm<u32>>(), 0);
    assert_eq!(
        std::mem::size_of::<Buffer<u32>>(),
        3 * std::mem::size_of::<usize>()
    );
    assert_eq!(
        std::mem::size_of::<Owned<u32>>(),
        std::mem::size_of::<usize>()
    );
    assert_eq!(
        std::mem::size_of::<Option<Owned<u32>>>(),
        std::mem::size_of::<usize>()
    );
    assert_eq!(
        std::mem::size_of::<Owned<Zst>>(),
        std::mem::size_of::<usize>()
    );
    assert_eq!(
        std::mem::size_of::<Option<Owned<Zst>>>(),
        std::mem::size_of::<usize>()
    );
}

// This body has no observation trait bound. The same monomorphized source
// serves closures, foreign values and observed scalars. Rust test only.
fn native_round_trip<T>(value: T) -> T {
    let mut b = Buffer::with_capacity(2).unwrap();
    assert!(b.push(value).is_ok());
    b.pop().unwrap()
}

#[test]
fn closure_without_snapshot_is_destroyed_in_buffer() {
    audit::reset();
    let dropped = Cell::new(0);
    struct Captured<'a>(&'a Cell<usize>);
    impl Drop for Captured<'_> {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }
    let captured = Captured(&dropped);
    let callback = move || {
        let _keep_capture = &captured;
        42u32
    };
    let mut b = Buffer::with_capacity(1).unwrap();
    assert!(b.push(callback).is_ok());
    assert_eq!(b[0](), 42);
    drop(b);
    assert_eq!(dropped.get(), 1);
    assert_eq!(audit::live_count(), 0);
    assert_eq!(released(), 1);
}

#[test]
fn same_native_body_handles_closure_and_u32() {
    audit::reset();
    let input = 37;
    let callback = native_round_trip(move || input + 5);
    assert_eq!(callback(), 42);
    assert_eq!(native_round_trip(91u32), 91);
    assert_eq!(audit::live_count(), 0);
    assert_eq!(released(), 2);
}

#[test]
fn empty_type_needs_no_value_or_snapshot_to_drop_buffer() {
    enum Void {}
    audit::reset();
    let b = Buffer::<Void>::with_capacity(0).unwrap();
    drop(b);
    assert_eq!(audit::live_count(), 0);
}

#[test]
fn foreign_value_without_observation_drops_normally() {
    audit::reset();
    let mut b = Buffer::with_capacity(1).unwrap();
    b.push(std::sync::Mutex::new(7u32)).unwrap();
    drop(b);
    assert_eq!(released(), 1);
    assert_eq!(audit::live_count(), 0);
}

#[test]
fn one_word_owner_preserves_overaligned_layout() {
    #[repr(align(128))]
    #[derive(Debug)]
    struct Aligned(u8);
    audit::reset();
    let o = Owned::new(Aligned(7)).unwrap();
    assert_eq!(o.0, 7);
    drop(Some(o));
    assert!(audit::events().contains(&Event::Released(128, 128)));
}
#[test]
fn in_place_skeleton_supports_field_access() {
    struct Owner {
        p: crate::tokens::Perm<u32>,
    }
    let mut owner = Owner {
        p: crate::tokens::Perm::after_contract(),
    };
    crate::tokens::update_in_place(&mut owner.p);
    let q = crate::tokens::split_off(&mut owner.p);
    crate::tokens::join_into(&mut owner.p, q);
    crate::tokens::abandon_in_place(&mut owner.p);
}
#[test]
fn prefix_without_release_guard_leaks_until_harness_recovers() {
    audit::reset();
    let before_recovery = crate::memory::unguarded_prefix_probe(buffer(3, 8, Some(1)));
    assert_eq!(before_recovery, (vec![0, 1, 2], 1));
    assert_eq!(released(), 1);
    assert_eq!(audit::live_count(), 0);
}
