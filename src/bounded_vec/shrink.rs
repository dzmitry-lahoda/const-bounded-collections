use super::*;
use core::ops::RangeBounds;
use witnesses::CanDedup;

impl<T, const L: usize, const U: usize, Lower: CanDedup, Upper, A: Allocator>
    BoundedVec<T, L, U, Range<Lower, Upper>, A>
{
    /// Removes adjacent duplicates in place for a minimum length of zero or one.
    /// For larger minimum lengths, use `try_dedup`.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Comparison or destructor panics can leave some duplicates
    /// removed. A nonempty vector keeps at least one item.
    ///
    /// ```compile_fail
    /// use const_bounded_collections::BoundedVec;
    /// let mut data: BoundedVec<u8, 2, 4> = [1, 1].into();
    /// data.dedup();
    /// ```
    pub fn dedup(&mut self)
    where
        T: PartialEq,
    {
        self.inner.dedup();
    }

    /// Removes adjacent duplicates in place, comparing the later item first
    /// as in [`Vec::dedup_by`].
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** A predicate or destructor panic can leave elements
    /// modified or removed. A nonempty vector keeps at least one item.
    pub fn dedup_by(&mut self, same_bucket: impl FnMut(&mut T, &mut T) -> bool) {
        self.inner.dedup_by(same_bucket);
    }

    /// Removes adjacent items with equal keys in place.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** A key, comparison or destructor panic can leave elements
    /// modified or removed. A nonempty vector keeps at least one item.
    pub fn dedup_by_key<K: PartialEq>(&mut self, key: impl FnMut(&mut T) -> K) {
        self.inner.dedup_by_key(key);
    }
}

impl<T, const L: usize, const U: usize, Lower, Upper, A: Allocator>
    BoundedVec<T, L, U, Range<Lower, Upper>, A>
{
    fn check_removal(&self, index: usize) -> Result<(), BoundedVecOutOfBounds> {
        if index >= self.len() {
            return Err(BoundedVecOutOfBounds::InvalidIndex {
                index,
                len: self.len(),
            });
        }
        check_len::<L, U>(self.len() - 1)
    }

    /// Removes an item in order, checking the index before the minimum length.
    pub fn try_remove(&mut self, index: usize) -> Result<T, BoundedVecOutOfBounds> {
        self.check_removal(index)?;
        Ok(self.inner.remove(index))
    }

    /// Replaces the indexed item with the last, checking the index before the minimum length.
    pub fn try_swap_remove(&mut self, index: usize) -> Result<T, BoundedVecOutOfBounds> {
        self.check_removal(index)?;
        Ok(self.inner.swap_remove(index))
    }
}

impl<T, const U: usize, Upper, A: Allocator> BoundedVec<T, 0, U, Range<AllowsEmpty, Upper>, A> {
    /// Removes the last element, returning `None` if empty.
    pub fn pop(&mut self) -> Option<T> {
        self.inner.pop()
    }

    /// Removes an element and shifts the following elements left.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics before mutation if `index >= self.len()`.
    #[track_caller]
    pub fn remove(&mut self, index: usize) -> T {
        self.inner.remove(index)
    }

    /// Removes an element by replacing it with the last element.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics before mutation if `index >= self.len()`.
    #[track_caller]
    pub fn swap_remove(&mut self, index: usize) -> T {
        self.inner.swap_remove(index)
    }

    /// Keeps at most the first `len` elements.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** A destructor may panic after shortening the vector.
    pub fn truncate(&mut self, len: usize) {
        self.inner.truncate(len);
    }

    /// Drops all items without releasing the allocation.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** A destructor may panic after the vector is cleared.
    ///
    /// ```compile_fail
    /// use const_bounded_collections::BoundedVec;
    /// let mut data: BoundedVec<u8, 1, 2> = [1].into();
    /// data.clear();
    /// ```
    pub fn clear(&mut self) {
        self.inner.clear();
    }

    /// Keeps the elements for which `keep` returns true, in order.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** If the predicate or a destructor panics, some
    /// elements may already have been removed.
    pub fn retain(&mut self, keep: impl FnMut(&T) -> bool) {
        self.inner.retain(keep);
    }
}

impl<T, const U: usize, Upper> BoundedVec<T, 0, U, Range<AllowsEmpty, Upper>> {
    /// Removes a range using [`Vec::drain`]. Available with [`Global`] on stable Rust.
    ///
    /// Forgetting the iterator can remove elements outside the range. For this
    /// reason a nonempty vector uses a consuming `drain` or an eager `try_drain`.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Invalid ranges panic before removal. Dropping the iterator can
    /// propagate a destructor panic after partial removal.
    ///
    /// ```compile_fail
    /// use const_bounded_collections::NonEmptyVec;
    /// let v: NonEmptyVec<u8> = [1].into();
    /// let _ = v.drain(..);
    /// let _ = v.first(); // the original guarantee was consumed
    /// ```
    #[track_caller]
    pub fn drain(&mut self, range: impl RangeBounds<usize>) -> alloc::vec::Drain<'_, T> {
        self.inner.drain(range)
    }
}

impl<T, const L: usize, const U: usize, Upper, A: Allocator>
    BoundedVec<T, L, U, Range<AtLeast<L>, Upper>, A>
{
    /// Number of items that can be removed without violating the minimum.
    pub const fn removable_len(&self) -> usize {
        self.len() - L
    }

    /// Whether removing one more element would violate the minimum length.
    pub const fn is_at_lower_bound(&self) -> bool {
        self.len() == L
    }

    /// Removes the last element, or returns a lower-bound error without mutation.
    pub fn pop(&mut self) -> Result<T, BoundedVecOutOfBounds> {
        check_len::<L, U>(self.len() - 1)?;
        Ok(access::guaranteed(self.inner.pop()))
    }

    /// Equivalent to [`pop`](Self::pop). Returns an error at the minimum length.
    pub fn try_pop(&mut self) -> Result<T, BoundedVecOutOfBounds> {
        self.pop()
    }

    /// Removes the indexed item in order. An invalid index or a lower-bound
    /// violation leaves the vector unchanged.
    pub fn remove(&mut self, index: usize) -> Result<T, BoundedVecOutOfBounds> {
        self.try_remove(index)
    }

    /// Replaces the indexed item with the last. An invalid index or a lower-bound
    /// violation leaves the vector unchanged.
    pub fn swap_remove(&mut self, index: usize) -> Result<T, BoundedVecOutOfBounds> {
        self.try_swap_remove(index)
    }

    /// Keeps at most the first `len` items. Rejects `len < L` without mutation.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** A destructor can panic after the vector has been
    /// shortened. At least `L` items remain.
    pub fn truncate(&mut self, len: usize) -> Result<(), BoundedVecOutOfBounds> {
        check_len::<L, U>(len.min(self.len()))?;
        self.inner.truncate(len);
        Ok(())
    }

    /// Equivalent to [`truncate`](Self::truncate).
    /// A target below `L` leaves the vector unchanged and returns an error.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** A destructor may panic after truncation. At least `L` items remain.
    pub fn try_truncate(&mut self, len: usize) -> Result<(), BoundedVecOutOfBounds> {
        self.truncate(len)
    }

    /// Keeps exactly the first `L` items.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** A destructor can panic after the length has changed to `L`.
    pub fn truncate_to_min(&mut self) {
        self.inner.truncate(L);
    }

    /// Evaluates `keep` once per item. If too few items would remain, returns
    /// a lower-bound error without removing or reordering any items.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** A predicate, allocator clone or capacity panic happens before mutation.
    /// A destructor can panic after the retained items have been moved into
    /// place. The length remains within bounds.
    pub fn retain(&mut self, mut keep: impl FnMut(&T) -> bool) -> Result<(), BoundedVecOutOfBounds>
    where
        A: Clone,
    {
        // Record decisions before modifying the vector. Move survivors into a
        // stable prefix before dropping anything, including on unwind.
        let mut decisions = Vec::with_capacity_in(self.len(), self.allocator().clone());
        let mut kept = 0;
        for item in &self.inner {
            let retain = keep(item);
            kept += usize::from(retain);
            decisions.push(retain);
        }
        check_len::<L, U>(kept)?;
        let mut next = 0;
        for (index, retain) in decisions.into_iter().enumerate() {
            if retain {
                self.inner.swap(index, next);
                next += 1;
            }
        }
        self.inner.truncate(kept);
        Ok(())
    }

    /// Equivalent to [`retain`](Self::retain). Returns an error without removing
    /// any items if fewer than `L` would remain.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** A predicate, allocator clone or capacity panic happens before
    /// removal. A destructor can panic after removal. At least `L` items remain.
    pub fn try_retain(&mut self, keep: impl FnMut(&T) -> bool) -> Result<(), BoundedVecOutOfBounds>
    where
        A: Clone,
    {
        self.retain(keep)
    }
}

impl<T: Clone, const L: usize, const U: usize, Upper, A: Allocator + Clone>
    BoundedVec<T, L, U, Range<AtLeast<L>, Upper>, A>
{
    /// Removes adjacent duplicates on a clone. Returns an error without replacing
    /// the original if fewer than `L` items would remain.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Cloning or comparison can panic before replacement.
    /// A destructor can panic before or after replacement. The bounds always hold.
    pub fn try_dedup(&mut self) -> Result<(), BoundedVecOutOfBounds>
    where
        T: PartialEq,
    {
        self.try_dedup_by(|a, b| a == b)
    }

    /// Runs [`Vec::dedup_by`] on a clone, comparing the later item first. Replaces
    /// the original only if at least `L` items remain. Changes to shared state
    /// inside cloned items cannot be rolled back.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Cloning or predicate panics leave the original in place.
    /// A destructor can panic before or after replacement. The bounds always hold.
    pub fn try_dedup_by(
        &mut self,
        same_bucket: impl FnMut(&mut T, &mut T) -> bool,
    ) -> Result<(), BoundedVecOutOfBounds> {
        let mut candidate = self.inner.clone();
        candidate.dedup_by(same_bucket);
        check_len::<L, U>(candidate.len())?;
        // Install the validated result before dropping any original item.
        core::mem::swap(&mut self.inner, &mut candidate);
        Ok(())
    }

    /// Removes adjacent items with equal keys on a clone. Returns an error
    /// without replacing the original if fewer than `L` items would remain.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Cloning, key or comparison panics happen before replacement.
    /// A destructor can panic before or after replacement. The bounds always hold.
    pub fn try_dedup_by_key<K: PartialEq>(
        &mut self,
        mut key: impl FnMut(&mut T) -> K,
    ) -> Result<(), BoundedVecOutOfBounds> {
        self.try_dedup_by(|a, b| key(a) == key(b))
    }
}

#[cfg(feature = "panic")]
impl<T, const L: usize, const U: usize, Upper, A: Allocator>
    BoundedVec<T, L, U, Range<AtLeast<L>, Upper>, A>
{
    /// Removes and returns the last item.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics before mutation if the length is already `L`.
    #[track_caller]
    pub fn pop_or_panic(&mut self) -> T {
        let Ok(item) = self.pop() else {
            panic!("cannot pop, already at lower bound {L}");
        };
        item
    }

    /// Removes the indexed item and shifts following items left.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics before mutation if `index >= self.len()` or the length is `L`.
    #[track_caller]
    pub fn remove_or_panic(&mut self, index: usize) -> T {
        assert!(index < self.len(), "removal index out of bounds");
        let Ok(item) = self.remove(index) else {
            panic!("cannot remove, already at lower bound {L}");
        };
        item
    }

    /// Replaces the indexed item with the last and returns the removed item.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics before mutation if `index >= self.len()` or the length is `L`.
    #[track_caller]
    pub fn swap_remove_or_panic(&mut self, index: usize) -> T {
        assert!(index < self.len(), "removal index out of bounds");
        let Ok(item) = self.swap_remove(index) else {
            panic!("cannot swap_remove, already at lower bound {L}");
        };
        item
    }

    /// Keeps at most the first `len` items.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** A target below `L` panics before mutation. A destructor
    /// may panic after truncation. At least `L` items remain.
    #[track_caller]
    pub fn truncate_or_panic(&mut self, len: usize) {
        if self.try_truncate(len).is_err() {
            panic!("cannot truncate to {len}, below lower bound {L}");
        }
    }

    /// Keeps the items for which the predicate returns true, in order.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics before removal if fewer than `L` items would remain,
    /// capacity overflows, or the predicate or allocator clone panics. A destructor
    /// may panic after removal. At least `L` items remain.
    #[track_caller]
    pub fn retain_or_panic(&mut self, keep: impl FnMut(&T) -> bool)
    where
        A: Clone,
    {
        if let Err(error) = self.retain(keep) {
            panic!("cannot retain items, {error}");
        }
    }
}

impl<T, const L: usize, const U: usize, Upper, A: Allocator + Clone>
    BoundedVec<T, L, U, Range<AtLeast<L>, Upper>, A>
where
    Range<AllowsEmpty, Upper>: Witness<0, U>,
{
    /// Consumes the vector and returns `(remaining, removed)`. Either part
    /// can be empty. Both keep the upper bound and growth policy.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics for a reversed or out-of-bounds range, or if cloning the allocator
    /// panics. The input is consumed.
    ///
    /// ```
    /// use const_bounded_collections::{BoundedVec, EmptyBoundedVec};
    /// let v: BoundedVec<u8, 2, 4> = [1, 2].into();
    /// let (rest, removed): (EmptyBoundedVec<_, 4>, EmptyBoundedVec<_, 4>) = v.drain(..);
    /// assert!(rest.is_empty());
    /// assert_eq!(removed.as_slice(), &[1, 2]);
    /// ```
    #[must_use = "drain consumes the vector and returns (remaining, removed)"]
    #[track_caller]
    pub fn drain(
        self,
        range: impl RangeBounds<usize>,
    ) -> (PossiblyEmpty<T, U, Upper, A>, PossiblyEmpty<T, U, Upper, A>) {
        let mut rest = self.into_empty_allowed();
        let range = checked_range(range, rest.len());
        let removed = rest.extract(range);
        (rest, removed)
    }

    /// Removes a range in place only if at least `L` elements would remain.
    /// Returns the removed items in a possibly empty vector with the same
    /// growth policy. Invalid ranges and lower-bound errors leave the original intact.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Cloning the allocator can panic before mutation.
    #[track_caller]
    pub fn try_drain(
        &mut self,
        range: impl RangeBounds<usize>,
    ) -> Result<PossiblyEmpty<T, U, Upper, A>, BoundedVecOutOfBounds> {
        let range = try_range(range, self.len())
            .ok_or(BoundedVecOutOfBounds::InvalidRange { len: self.len() })?;
        check_len::<L, U>(self.len() - range.len())?;
        Ok(self.extract(range))
    }

    /// Removes as much of `range` as possible while leaving at least `L` items.
    /// If necessary, shortens the range at the end. Removal finishes before
    /// returning the owning iterator, so forgetting it cannot shorten the vector.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** A reversed or out-of-bounds range, or an allocator clone
    /// panic, causes a panic before mutation. Dropping the iterator may panic
    /// when dropping unconsumed items after removal.
    ///
    /// ```
    /// use const_bounded_collections::BoundedVec;
    /// let mut data: BoundedVec<u8, 2, 5> = vec![1, 2, 3, 4, 5].try_into().unwrap();
    /// assert_eq!(data.drain_clamped(1..).collect::<Vec<_>>(), [2, 3, 4]);
    /// assert_eq!(data.as_slice(), &[1, 5]);
    /// assert_eq!(data.drain_clamped(..).next(), None);
    /// ```
    #[track_caller]
    pub fn drain_clamped(
        &mut self,
        range: impl RangeBounds<usize>,
    ) -> <Vec<T, A> as IntoIterator>::IntoIter {
        let range = checked_range(range, self.len());
        let count = range.len().min(self.removable_len());
        self.extract(range.start..range.start + count).into_iter()
    }
}

impl<T, const L: usize, const U: usize, Lower, Upper, A: Allocator + Clone>
    BoundedVec<T, L, U, Range<Lower, Upper>, A>
where
    Range<AllowsEmpty, Upper>: Witness<0, U>,
{
    // Allocate before reordering, then move only the checked suffix. No
    // iterator or user code can observe a length below the required minimum.
    fn extract(&mut self, range: core::ops::Range<usize>) -> PossiblyEmpty<T, U, Upper, A> {
        let count = range.len();
        let inner = if count == self.len() {
            let empty = Vec::new_in(self.allocator().clone());
            core::mem::replace(&mut self.inner, empty)
        } else if range.end == self.len() || count == 0 {
            self.inner.split_off(self.len() - count)
        } else {
            let mut removed = Vec::with_capacity_in(count, self.allocator().clone());
            self.inner[range.start..].rotate_left(count);
            for _ in 0..count {
                removed.push(access::guaranteed(self.inner.pop()));
            }
            removed.reverse();
            removed
        };
        BoundedVec {
            inner,
            witness: Range::PROOF,
        }
    }
}

#[track_caller]
fn checked_range(range: impl RangeBounds<usize>, len: usize) -> core::ops::Range<usize> {
    try_range(range, len).unwrap_or_else(|| panic!("invalid drain range for length {len}"))
}

fn try_range(range: impl RangeBounds<usize>, len: usize) -> Option<core::ops::Range<usize>> {
    use core::ops::Bound::{Excluded, Included, Unbounded};
    let start = match range.start_bound() {
        Unbounded => 0,
        Included(&n) => n,
        Excluded(&n) => n.checked_add(1)?,
    };
    let end = match range.end_bound() {
        Unbounded => len,
        Excluded(&n) => n,
        Included(&n) => n.checked_add(1)?,
    };
    (start <= end && end <= len).then_some(start..end)
}
