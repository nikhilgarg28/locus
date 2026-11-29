use crate::tokens::{Perm, abandon_in_place};
use std::alloc::{Layout, alloc, dealloc};
use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::ops::{Deref, DerefMut};
use std::pin::Pin;
use std::ptr::{self, NonNull};

pub(crate) struct Memory<T>(PhantomData<T>);

// Real capacity is retained. The logical permission cannot supply a layout.
// PhantomData<T> also retains T's lifetimes, ownership and drop-check obligations.
pub(crate) struct Allocation<T> {
    ptr: NonNull<T>,
    cap: usize,
    marker: PhantomData<T>,
}
#[derive(Debug, PartialEq, Eq)]
pub enum AllocError {
    Layout,
    Exhausted,
}

impl<T> Allocation<T> {
    fn new(cap: usize) -> Result<Self, AllocError> {
        let layout = Layout::array::<T>(cap).map_err(|_| AllocError::Layout)?;
        let ptr = if layout.size() == 0 {
            NonNull::dangling()
        } else {
            // SAFETY: valid nonzero layout; null is an explicit error.
            NonNull::new(unsafe { alloc(layout) }.cast::<T>()).ok_or(AllocError::Exhausted)?
        };
        #[cfg(test)]
        if layout.size() != 0 {
            audit::allocated(ptr.as_ptr().addr(), layout);
        }
        Ok(Self {
            ptr,
            cap,
            marker: PhantomData,
        })
    }
    fn layout(&self) -> Layout {
        // SAFETY: new validated exactly this immutable capacity and type.
        unsafe { Layout::array::<T>(self.cap).unwrap_unchecked() }
    }
}

// This guard is private to the bridge. It does NOT expose a public free operation
// that may discard live pinned values. It is reached after slice drop glue has
// finished all elements, normally or by propagating one panic. Abort/divergence
// have no completed outcome. No user code lies between guard setup and drop glue.
struct Release<'a, T> {
    allocation: &'a Allocation<T>,
    permission: &'a mut Perm<Memory<T>>,
}
impl<T> Drop for Release<'_, T> {
    fn drop(&mut self) {
        // SAFETY: destroy_in_place's private sequencing guarantees no live T.
        unsafe {
            free_in_place(self.allocation, self.permission);
        }
    }
}

// The event is instrumentation of a proposed semantic transition. A ZST does not
// itself encode or prove the logical prefix state; the separate model tests it.
struct PrefixFinished<'a, T> {
    _permission: &'a mut Perm<Memory<T>>,
    len: usize,
}
impl<T> Drop for PrefixFinished<'_, T> {
    fn drop(&mut self) {
        #[cfg(test)]
        audit::record(audit::Event::Cleared(self.len));
        let _ = self.len;
    }
}

/// Requires: matching whole allocation authority, prefix initialized, rest empty,
/// len <= cap, no loans. Only private owners establish this in the Rust probe.
unsafe fn destroy_in_place<T>(a: &Allocation<T>, p: &mut Perm<Memory<T>>, len: usize) {
    let release = Release {
        allocation: a,
        permission: p,
    };
    // SAFETY: inherited preconditions. Prefix cleanup completes before Release
    // runs, including when a single element destructor unwinds out of the slice.
    unsafe {
        drop_prefix_at(a, &mut *release.permission, len);
    }
}

unsafe fn drop_prefix_at<T>(a: &Allocation<T>, p: &mut Perm<Memory<T>>, len: usize) {
    let _finished = PrefixFinished {
        _permission: p,
        len,
    };
    // SAFETY: len initialized elements, nonnull aligned pointer including ZST/0.
    // Rust slice drop glue continues with remaining elements after one panic.
    unsafe {
        ptr::drop_in_place(ptr::slice_from_raw_parts_mut(a.ptr.as_ptr(), len));
    }
}

unsafe fn drop_at<T>(a: &Allocation<T>, p: &mut Perm<Memory<T>>, index: usize) {
    let _finished = PrefixFinished {
        _permission: p,
        len: 1,
    };
    // SAFETY: caller establishes this initialized, exclusively held slot.
    unsafe {
        ptr::drop_in_place(a.ptr.as_ptr().add(index));
    }
}

unsafe fn free_in_place<T>(a: &Allocation<T>, p: &mut Perm<Memory<T>>) {
    let layout = a.layout();
    if layout.size() != 0 {
        // SAFETY: matching allocation/layout, all slots dead, no surviving loans.
        unsafe {
            dealloc(a.ptr.as_ptr().cast(), layout);
        }
        #[cfg(test)]
        audit::released(a.ptr.as_ptr().addr(), layout);
    }
    // Runtime no-op. The candidate logical contract additionally retires the
    // binding and leaves empty() at its original instance, not a fresh one.
    abandon_in_place(p);
    #[cfg(test)]
    audit::record(audit::Event::Retired);
}

pub struct Buffer<T> {
    allocation: Allocation<T>,
    len: usize,
    permission: Perm<Memory<T>>,
}
// SAFETY: private representation exclusively owns every T; no access survives
// an owner borrow. Sharing exposes only &[T]. Descriptor itself is not public.
unsafe impl<T: Send> Send for Buffer<T> {}
unsafe impl<T: Sync> Sync for Buffer<T> {}
impl<T> Buffer<T> {
    pub fn with_capacity(cap: usize) -> Result<Self, AllocError> {
        Ok(Self {
            allocation: Allocation::new(cap)?,
            len: 0,
            permission: Perm::after_contract(),
        })
    }
    pub fn push(&mut self, value: T) -> Result<(), T> {
        if self.len == self.allocation.cap {
            return Err(value);
        }
        // SAFETY: vacant slot inside allocation, exclusive owner access.
        unsafe {
            self.allocation.ptr.as_ptr().add(self.len).write(value);
        }
        self.len += 1;
        Ok(())
    }
    pub fn capacity(&self) -> usize {
        self.allocation.cap
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn pin(self) -> Pin<Self> {
        // SAFETY: heap elements never move on dropping this pointer wrapper;
        // Pin prevents extraction/mutable slice access for !Unpin elements.
        unsafe { Pin::new_unchecked(self) }
    }
    pub fn clear(&mut self) {
        let len = self.len;
        self.len = 0;
        // SAFETY: old prefix is initialized. On unwind slice glue has dropped it
        // all before caller regains this owner. This tests Rust behavior only:
        // Locus's nonterminal invariant/acquisition policy is NOT implemented.
        unsafe {
            drop_prefix_at(&self.allocation, &mut self.permission, len);
        }
    }
    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        // SAFETY: move out last initialized slot exactly once.
        Some(unsafe { self.allocation.ptr.as_ptr().add(self.len).read() })
    }
    pub fn drop_last(&mut self) {
        if self.len == 0 {
            return;
        }
        self.len -= 1;
        // SAFETY: this slot was initialized; shortening the prefix makes unwind
        // recovery not retry it. As clear, this is not a verified Locus method.
        unsafe {
            drop_at(&self.allocation, &mut self.permission, self.len);
        }
    }
}
impl<T> Deref for Buffer<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        unsafe { std::slice::from_raw_parts(self.allocation.ptr.as_ptr(), self.len) }
    }
}
impl<T> DerefMut for Buffer<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        unsafe { std::slice::from_raw_parts_mut(self.allocation.ptr.as_ptr(), self.len) }
    }
}
impl<T> Drop for Buffer<T> {
    fn drop(&mut self) {
        #[cfg(test)]
        audit::record(audit::Event::OuterDrop);
        unsafe {
            destroy_in_place(&self.allocation, &mut self.permission, self.len);
        }
    }
}

// Sized/default-allocator single-element descriptor: capacity is known to be 1.
// The owning PhantomData retains T's lifetimes/drop checking, without a word.
// A temporary Allocation is only a borrowed description, never a second owner.
pub struct Owned<T> {
    ptr: NonNull<T>,
    marker: PhantomData<T>,
    permission: Perm<Memory<T>>,
}
unsafe impl<T: Send> Send for Owned<T> {}
unsafe impl<T: Sync> Sync for Owned<T> {}
impl<T> Owned<T> {
    pub fn new(value: T) -> Result<Self, (AllocError, T)> {
        let allocation: Allocation<T> = match Allocation::new(1) {
            Ok(a) => a,
            Err(e) => return Err((e, value)),
        };
        unsafe {
            allocation.ptr.as_ptr().write(value);
        }
        Ok(Self {
            ptr: allocation.ptr,
            marker: PhantomData,
            permission: Perm::after_contract(),
        })
    }
    fn descriptor(&self) -> Allocation<T> {
        Allocation {
            ptr: self.ptr,
            cap: 1,
            marker: PhantomData,
        }
    }
    pub fn pin(self) -> Pin<Self> {
        // SAFETY: heap address stable; destruction is in place; Pin's safe API
        // does not extract this owner when its Target T is !Unpin.
        unsafe { Pin::new_unchecked(self) }
    }
    pub fn into_inner(self) -> T {
        // Candidate consuming-dismantle encoding, not permission to move from
        // &mut self and not an implementation of a Locus dismantle construct.
        let mut owner = ManuallyDrop::new(self);
        let value = unsafe { owner.ptr.as_ptr().read() };
        let owner = &mut *owner;
        let allocation = owner.descriptor();
        unsafe {
            free_in_place(&allocation, &mut owner.permission);
        }
        value
    }
}
impl<T> Deref for Owned<T> {
    type Target = T;
    fn deref(&self) -> &T {
        unsafe { self.ptr.as_ref() }
    }
}
impl<T> DerefMut for Owned<T> {
    fn deref_mut(&mut self) -> &mut T {
        unsafe { self.ptr.as_mut() }
    }
}
impl<T> Drop for Owned<T> {
    fn drop(&mut self) {
        #[cfg(test)]
        audit::record(audit::Event::OuterDrop);
        let allocation = self.descriptor();
        unsafe {
            destroy_in_place(&allocation, &mut self.permission, 1);
        }
    }
}

#[cfg(test)]
pub(crate) mod audit {
    use std::alloc::Layout;
    use std::cell::RefCell;
    use std::collections::HashMap;
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum Event {
        Allocated(usize, usize),
        Released(usize, usize),
        Element(usize),
        Cleared(usize),
        Retired,
        OuterDrop,
    }
    #[derive(Default)]
    struct Audit {
        live: HashMap<usize, Layout>,
        events: Vec<Event>,
    }
    thread_local! { static AUDIT: RefCell<Audit> = RefCell::new(Audit::default()); }
    pub fn record(event: Event) {
        AUDIT.with(|s| s.borrow_mut().events.push(event));
    }
    pub fn reset() {
        AUDIT.with(|s| {
            assert!(s.borrow().live.is_empty());
            *s.borrow_mut() = Audit::default();
        });
    }
    pub fn events() -> Vec<Event> {
        AUDIT.with(|s| s.borrow().events.clone())
    }
    pub fn live_count() -> usize {
        AUDIT.with(|s| s.borrow().live.len())
    }
    pub fn allocated(addr: usize, layout: Layout) {
        AUDIT.with(|s| {
            assert!(s.borrow_mut().live.insert(addr, layout).is_none());
        });
        record(Event::Allocated(layout.size(), layout.align()));
    }
    pub fn released(addr: usize, layout: Layout) {
        AUDIT.with(|s| {
            assert_eq!(s.borrow_mut().live.remove(&addr), Some(layout));
        });
        record(Event::Released(layout.size(), layout.align()));
    }
}

// Negative-control sequence, recovered by the harness so Miri sees no leak.
#[cfg(test)]
pub(crate) fn unguarded_prefix_probe<T>(owner: Buffer<T>) -> (Vec<usize>, usize) {
    let mut owner = ManuallyDrop::new(owner);
    let owner = &mut *owner;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
        drop_prefix_at(&owner.allocation, &mut owner.permission, owner.len);
        free_in_place(&owner.allocation, &mut owner.permission);
    }));
    assert!(result.is_err());
    let dropped = audit::events()
        .into_iter()
        .filter_map(|e| {
            if let audit::Event::Element(i) = e {
                Some(i)
            } else {
                None
            }
        })
        .collect();
    let live = audit::live_count();
    // Slice drop glue completed all T before the caught unwind. Recovery is an
    // external harness operation, absent from the intentionally broken sequence.
    unsafe {
        free_in_place(&owner.allocation, &mut owner.permission);
    }
    (dropped, live)
}
