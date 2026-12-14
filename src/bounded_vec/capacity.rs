use super::*;
use alloc::collections::TryReserveError;

impl<T, const L: usize, const U: usize, W, A: Allocator> BoundedVec<T, L, U, W, A> {
    /// Allocated element capacity, which can exceed the logical upper bound.
    pub const fn capacity(&self) -> usize {
        self.inner.capacity()
    }

    /// Returns the allocator of the underlying vector.
    pub fn allocator(&self) -> &A {
        self.inner.allocator()
    }

    /// Releases spare capacity where possible without changing the length or bounds.
    pub fn shrink_to_fit(&mut self) {
        self.inner.shrink_to_fit();
    }
}

impl<T, const L: usize, const U: usize, Lower, Upper, A: Allocator>
    BoundedVec<T, L, U, Range<Lower, Upper>, A>
{
    /// Reserves storage for at least `additional` more items. The length
    /// limit stays at `U` even if the allocation is larger.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Capacity overflow panics without changing the contents.
    #[track_caller]
    pub fn reserve(&mut self, additional: usize) {
        self.inner.reserve(additional);
    }

    /// Reserves storage without deliberately overallocating. This leaves
    /// the logical upper bound unchanged.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Capacity overflow panics without changing the contents.
    #[track_caller]
    pub fn reserve_exact(&mut self, additional: usize) {
        self.inner.reserve_exact(additional);
    }

    /// Like [`Self::reserve`], returning an error on overflow or allocation failure.
    pub fn try_reserve(&mut self, additional: usize) -> Result<(), TryReserveError> {
        self.inner.try_reserve(additional)
    }

    /// Like [`Self::reserve_exact`], returning an error on overflow or allocation failure.
    pub fn try_reserve_exact(&mut self, additional: usize) -> Result<(), TryReserveError> {
        self.inner.try_reserve_exact(additional)
    }
}
