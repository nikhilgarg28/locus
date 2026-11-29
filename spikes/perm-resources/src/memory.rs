//! Initialized-prefix owner over real raw allocation. Its permission is ZST.
//! Safety here follows from this module's private representation and Rust code,
//! not from checking Locus proofs. Raw primitives are deliberately not public.
use crate::Perm;
use std::alloc::{Layout, alloc, dealloc};
use std::marker::PhantomData;
use std::ptr::NonNull;

pub struct Memory<T>(PhantomData<T>);

pub struct Buffer<T> {
    ptr: NonNull<T>,
    len: usize,
    cap: usize,
    permission: Perm<Memory<T>>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum AllocError {
    Layout,
    Exhausted,
}

/// Single initialized allocation: pointer + ZST, with no length/capacity words.
pub struct Owned<T> {
    ptr: NonNull<T>,
    permission: Perm<Memory<T>>,
}
impl<T> Owned<T> {
    pub fn try_new(value: T) -> Result<Self, (AllocError, T)> {
        let layout = Layout::new::<T>();
        let ptr = if layout.size() == 0 {
            NonNull::dangling()
        } else {
            // SAFETY: valid nonzero layout, null explicitly returned as failure.
            match NonNull::new(unsafe { alloc(layout) }.cast::<T>()) {
                Some(ptr) => ptr,
                None => return Err((AllocError::Exhausted, value)),
            }
        };
        // SAFETY: fresh aligned allocation (or aligned ZST pointer).
        unsafe {
            ptr.as_ptr().write(value);
        }
        Ok(Self {
            ptr,
            permission: Perm::after_contract(),
        })
    }
    pub fn get(&self) -> &T {
        let _ = &self.permission;
        // SAFETY: initialized owned value, shared owner borrow.
        unsafe { self.ptr.as_ref() }
    }
    pub fn get_mut(&mut self) -> &mut T {
        let _ = &mut self.permission;
        // SAFETY: initialized owned value, exclusive owner borrow.
        unsafe { self.ptr.as_mut() }
    }
    pub fn into_inner(self) -> T {
        // Executable encoding of the unresolved Locus dismantling boundary.
        let owner = std::mem::ManuallyDrop::new(self);
        // SAFETY: consume one initialized value, suppress its owner's destructor.
        let value = unsafe { owner.ptr.as_ptr().read() };
        let layout = Layout::new::<T>();
        if layout.size() != 0 {
            // SAFETY: value moved out; allocation/layout match.
            unsafe {
                dealloc(owner.ptr.as_ptr().cast(), layout);
            }
        }
        value
    }
}
impl<T> Drop for Owned<T> {
    fn drop(&mut self) {
        // On T::drop panic, leak allocation rather than repeat Drop or free early.
        unsafe {
            self.ptr.as_ptr().drop_in_place();
        }
        let layout = Layout::new::<T>();
        if layout.size() != 0 {
            unsafe {
                dealloc(self.ptr.as_ptr().cast(), layout);
            }
        }
    }
}

impl<T> Buffer<T> {
    pub fn try_with_capacity(cap: usize) -> Result<Self, AllocError> {
        let layout = Layout::array::<T>(cap).map_err(|_| AllocError::Layout)?;
        let ptr = if layout.size() == 0 {
            NonNull::dangling()
        } else {
            // SAFETY: layout is nonzero and valid; null is handled.
            NonNull::new(unsafe { alloc(layout) }.cast::<T>()).ok_or(AllocError::Exhausted)?
        };
        Ok(Self {
            ptr,
            len: 0,
            cap,
            permission: Perm::after_contract(),
        })
    }

    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn capacity(&self) -> usize {
        self.cap
    }
    pub fn address(&self) -> usize {
        self.ptr.as_ptr() as usize
    }

    pub fn try_push(&mut self, value: T) -> Result<(), (AllocError, T)> {
        if self.len == self.cap {
            let Some(cap) = self.cap.max(1).checked_mul(2) else {
                return Err((AllocError::Layout, value));
            };
            let mut replacement = match Self::try_with_capacity(cap) {
                Ok(b) => b,
                Err(e) => return Err((e, value)),
            };
            // SAFETY: separate allocations; only initialized prefix is copied.
            // The old len is cleared before its owner is dropped. No T is cloned.
            unsafe {
                std::ptr::copy_nonoverlapping(
                    self.ptr.as_ptr(),
                    replacement.ptr.as_ptr(),
                    self.len,
                );
            }
            replacement.len = self.len;
            self.len = 0;
            std::mem::swap(self, &mut replacement);
        }
        // SAFETY: len < cap and slot is uninitialized. This has no T callback.
        unsafe {
            self.ptr.as_ptr().add(self.len).write(value);
        }
        self.len += 1;
        Ok(())
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        // SAFETY: former last slot initialized, now removed from owned prefix.
        Some(unsafe { self.ptr.as_ptr().add(self.len).read() })
    }

    pub fn as_slice(&self) -> &[T] {
        // SAFETY: initialized prefix, aligned nonnull pointer even for zero size.
        unsafe { std::slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
    }

    /// One parent borrow yields two disjoint range carriers. Neither owns free.
    pub fn split_mut(&mut self, mid: usize) -> (Range<'_, T>, Range<'_, T>) {
        assert!(mid <= self.len); // proxy for the Locus bound proof
        let _parent = &mut self.permission;
        let left = self.ptr;
        // SAFETY: mid <= initialized length, hence within/one past allocation.
        let right = unsafe { NonNull::new_unchecked(self.ptr.as_ptr().add(mid)) };
        (
            Range {
                ptr: left,
                len: mid,
                loan: PhantomData,
                permission: Perm::after_contract(),
            },
            Range {
                ptr: right,
                len: self.len - mid,
                loan: PhantomData,
                permission: Perm::after_contract(),
            },
        )
    }
}

/// Lending keeps allocation ownership with Buffer. Even forgetting a Range is
/// harmless: it has no Drop-time restoration duty and lends only initialized T.
pub struct Range<'a, T> {
    ptr: NonNull<T>,
    len: usize,
    loan: PhantomData<&'a mut T>,
    permission: Perm<Memory<T>>,
}
impl<T> Range<'_, T> {
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        let _ = &mut self.permission;
        // SAFETY: private disjoint construction and exclusive borrow of Range.
        unsafe { std::slice::from_raw_parts_mut(self.ptr.as_ptr(), self.len) }
    }
}

impl<T> Drop for Buffer<T> {
    fn drop(&mut self) {
        // If T::drop panics, remaining initialized values and allocation leak.
        // No deallocation occurs under surviving values; no second drop occurs.
        while let Some(value) = self.pop() {
            drop(value);
        }
        let layout = Layout::array::<T>(self.cap).expect("validated layout");
        if layout.size() != 0 {
            // SAFETY: originally allocated with this layout, all values removed.
            unsafe {
                dealloc(self.ptr.as_ptr().cast(), layout);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn single_owner_borrow_and_consume() {
        let mut p = Owned::try_new(String::from("a")).ok().unwrap();
        p.get_mut().push('b');
        assert_eq!(p.get(), "ab");
        assert_eq!(p.into_inner(), "ab");
        assert_eq!(Owned::try_new(()).ok().unwrap().into_inner(), ());
    }
    #[test]
    fn single_owner_layout_matches_box_on_this_target() {
        assert_eq!(
            std::mem::size_of::<Owned<u32>>(),
            std::mem::size_of::<Box<u32>>()
        );
        assert_eq!(
            std::mem::size_of::<Option<Owned<u32>>>(),
            std::mem::size_of::<Option<Box<u32>>>()
        );
    }
    #[test]
    fn push_pop_growth_and_two_loans() {
        let mut b = Buffer::try_with_capacity(0).unwrap();
        for i in 0..128 {
            b.try_push(i).unwrap();
        }
        let (mut a, mut c) = b.split_mut(65);
        a.as_mut_slice()[1] = 900;
        c.as_mut_slice()[0] = 901;
        assert_eq!(b.as_slice()[1], 900);
        assert_eq!(b.as_slice()[65], 901);
        assert_eq!(b.pop(), Some(127));
    }
    #[test]
    fn noncopy_elements_are_moved_and_dropped_once() {
        use std::cell::Cell;
        struct Count<'a>(&'a Cell<usize>);
        impl Drop for Count<'_> {
            fn drop(&mut self) {
                self.0.set(self.0.get() + 1);
            }
        }
        let count = Cell::new(0);
        {
            let mut b = Buffer::try_with_capacity(1).unwrap();
            for _ in 0..50 {
                assert!(b.try_push(Count(&count)).is_ok());
            }
            drop(b.pop());
            assert_eq!(count.get(), 1);
        }
        assert_eq!(count.get(), 50);
    }
    #[test]
    fn zero_sized_addresses_do_not_identify_allocations() {
        let mut a = Buffer::<()>::try_with_capacity(4).unwrap();
        let b = Buffer::<()>::try_with_capacity(4).unwrap();
        assert_eq!(a.address(), b.address());
        for _ in 0..4 {
            a.try_push(()).unwrap();
        }
        let (mut l, mut r) = a.split_mut(2);
        assert_eq!(l.as_mut_slice().len(), 2);
        assert_eq!(r.as_mut_slice().len(), 2);
    }
    #[test]
    fn forgetting_a_range_does_not_require_ghost_cleanup() {
        let mut b = Buffer::try_with_capacity(2).unwrap();
        b.try_push(1).unwrap();
        b.try_push(2).unwrap();
        let (mut l, r) = b.split_mut(1);
        l.as_mut_slice()[0] = 7;
        std::mem::forget(l);
        std::mem::forget(r);
        assert_eq!(b.as_slice(), &[7, 2]);
    }
    #[test]
    fn allocation_layout_failure_is_recoverable() {
        assert!(matches!(
            Buffer::<u64>::try_with_capacity(usize::MAX),
            Err(AllocError::Layout)
        ));
    }
    #[test]
    fn owner_layout_matches_three_word_vector_on_this_target() {
        assert_eq!(
            std::mem::size_of::<Buffer<u32>>(),
            3 * std::mem::size_of::<usize>()
        );
    }
}
