use super::*;
use alloc::collections::TryReserveError;

// Delegate to slices without exposing Vec's length-changing methods or
// introducing an optional first/last element on nonempty vectors.
impl<T, const L: usize, const U: usize, W, A: Allocator> BoundedVec<T, L, U, W, A> {
    /// Reverses the elements in place.
    pub const fn reverse(&mut self) {
        self.as_mut_slice().reverse();
    }

    /// Borrows the two halves at `mid`, or returns `None` if `mid > self.len()`.
    pub const fn split_at_checked(&self, mid: usize) -> Option<(&[T], &[T])> {
        self.as_slice().split_at_checked(mid)
    }

    /// Mutably borrows both halves, or returns `None` if `mid > self.len()`.
    pub const fn split_at_mut_checked(&mut self, mid: usize) -> Option<(&mut [T], &mut [T])> {
        self.as_mut_slice().split_at_mut_checked(mid)
    }

    /// Swaps the elements at indices `a` and `b`.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** An invalid index panics before mutation.
    #[cfg(feature = "panic")]
    #[track_caller]
    pub const fn swap(&mut self, a: usize, b: usize) {
        self.as_mut_slice().swap(a, b);
    }

    /// Rotates the elements to the left by `mid` positions.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics before mutation if `mid > self.len()`.
    #[cfg(feature = "panic")]
    #[track_caller]
    pub const fn rotate_left(&mut self, mid: usize) {
        self.as_mut_slice().rotate_left(mid);
    }

    /// Rotates the elements to the right by `k` positions.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics before mutation if `k > self.len()`.
    #[cfg(feature = "panic")]
    #[track_caller]
    pub const fn rotate_right(&mut self, k: usize) {
        self.as_mut_slice().rotate_right(k);
    }

    /// Borrows both halves at `mid`. Either slice may be empty.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics if `mid > self.len()`. For arbitrary indices
    /// use [`Self::split_at_checked`].
    #[cfg(feature = "panic")]
    #[track_caller]
    pub const fn split_at(&self, mid: usize) -> (&[T], &[T]) {
        self.as_slice().split_at(mid)
    }

    /// Mutably borrows both disjoint halves at `mid`. Either slice may be empty.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics before mutation if `mid > self.len()`. For
    /// arbitrary indices use [`Self::split_at_mut_checked`].
    #[cfg(feature = "panic")]
    #[track_caller]
    pub const fn split_at_mut(&mut self, mid: usize) -> (&mut [T], &mut [T]) {
        self.as_mut_slice().split_at_mut(mid)
    }

    /// Overwrites the elements with the contents of `src`.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Different lengths panic before copying any elements.
    #[cfg(feature = "panic")]
    #[track_caller]
    pub const fn copy_from_slice(&mut self, src: &[T])
    where
        T: Copy,
    {
        self.as_mut_slice().copy_from_slice(src);
    }

    /// Finds a match in sorted data or returns the insertion index in `Err`.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Propagates comparison panics without reordering elements.
    pub fn binary_search(&self, x: &T) -> Result<usize, usize>
    where
        T: Ord,
    {
        self.as_slice().binary_search(x)
    }

    /// Searches data sorted according to `compare`.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Propagates comparator panics without reordering elements.
    pub fn binary_search_by<F>(&self, compare: F) -> Result<usize, usize>
    where
        F: FnMut(&T) -> Ordering,
    {
        self.as_slice().binary_search_by(compare)
    }

    /// Searches data sorted by the given key.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** A key extraction or comparison panic leaves the order intact.
    pub fn binary_search_by_key<K, F>(&self, key: &K, f: F) -> Result<usize, usize>
    where
        K: Ord,
        F: FnMut(&T) -> K,
    {
        self.as_slice().binary_search_by_key(key, f)
    }

    /// Sorts the vector, preserving the order of equal elements.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** If comparison panics or violates total ordering,
    /// sorting can panic after reordering elements. All elements remain.
    pub fn sort(&mut self)
    where
        T: Ord,
    {
        self.as_mut_slice().sort();
    }

    /// Sorts with a comparator, preserving the order of equal elements.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** If the comparator panics or violates total ordering,
    /// sorting can panic after reordering elements. All elements remain.
    pub fn sort_by<F>(&mut self, compare: F)
    where
        F: FnMut(&T, &T) -> Ordering,
    {
        self.as_mut_slice().sort_by(compare);
    }

    /// Sorts by key, preserving the order of elements with equal keys.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** A key panic or inconsistent ordering can interrupt
    /// sorting after reordering elements. All elements remain.
    pub fn sort_by_key<K, F>(&mut self, key: F)
    where
        K: Ord,
        F: FnMut(&T) -> K,
    {
        self.as_mut_slice().sort_by_key(key);
    }

    /// Sorts stably, computing each element's key at most once.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Key storage capacity overflow, a key panic or
    /// inconsistent ordering can interrupt sorting. All elements remain.
    pub fn sort_by_cached_key<K, F>(&mut self, key: F)
    where
        K: Ord,
        F: FnMut(&T) -> K,
    {
        self.as_mut_slice().sort_by_cached_key(key);
    }

    /// Sorts in place with unspecified order among equal elements.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** If comparison panics or violates total ordering,
    /// sorting can panic after reordering elements. All elements remain.
    #[cfg(feature = "nondeterministic")]
    pub fn sort_unstable(&mut self)
    where
        T: Ord,
    {
        self.as_mut_slice().sort_unstable();
    }

    /// Sorts by comparison with unspecified order among equal elements.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** If the comparator panics or violates total ordering,
    /// sorting can panic after reordering elements. All elements remain.
    #[cfg(feature = "nondeterministic")]
    pub fn sort_unstable_by<F>(&mut self, compare: F)
    where
        F: FnMut(&T, &T) -> Ordering,
    {
        self.as_mut_slice().sort_unstable_by(compare);
    }

    /// Sorts by key with unspecified order among elements with equal keys.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** A key panic or inconsistent ordering can interrupt
    /// sorting after reordering elements. All elements remain.
    #[cfg(feature = "nondeterministic")]
    pub fn sort_unstable_by_key<K, F>(&mut self, key: F)
    where
        K: Ord,
        F: FnMut(&T) -> K,
    {
        self.as_mut_slice().sort_unstable_by_key(key);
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

    /// Releases spare capacity where possible without changing the length or bounds.
    pub fn shrink_to_fit(&mut self) {
        self.inner.shrink_to_fit();
    }
}
