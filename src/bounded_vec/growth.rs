use super::*;

/// The vector was full. The rejected item is returned to the caller.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("the vector is full")]
pub struct PushError<T>(pub T);

/// A failed insertion returns the item without modifying the vector.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum InsertError<T> {
    /// The insertion index exceeded the current length.
    #[error("insertion index exceeds the length")]
    InvalidIndex(T),
    /// No room remains within the upper bound.
    #[error("the vector is full")]
    Full(T),
}

impl<T, const U: usize, Upper> BoundedVec<T, 0, U, Range<AllowsEmpty, Upper>>
where
    Range<AllowsEmpty, Upper>: Witness<0, U>,
{
    /// Creates an empty vector with at least the requested allocation capacity.
    /// Reserving more than `U` elements does not increase the length limit.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics if the allocation would exceed `isize::MAX` bytes.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            inner: Vec::with_capacity(capacity),
            witness: Range::PROOF,
        }
    }
}

impl<T, const U: usize, Upper> BoundedVec<T, 1, U, Range<AtLeast<1>, Upper>>
where
    Range<AtLeast<1>, Upper>: Witness<1, U>,
{
    /// Creates a vector containing just `first`.
    pub fn new(first: T) -> Self {
        Self::from([first])
    }

    /// Creates a vector containing `first` with capacity for at least
    /// `capacity` elements in total. The length limit remains `U`.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics if the allocation would exceed `isize::MAX` bytes.
    pub fn with_capacity(capacity: usize, first: T) -> Self {
        let mut inner = Vec::with_capacity(capacity.max(1));
        inner.push(first);
        Self {
            inner,
            witness: Range::PROOF,
        }
    }
}

impl<T, const U: usize, Upper, A: Allocator> BoundedVec<T, 1, U, Range<AtLeast<1>, Upper>, A>
where
    Range<AtLeast<1>, Upper>: Witness<1, U>,
{
    /// Prepends `first` to `rest`, reusing its allocator and any spare capacity.
    ///
    /// # Errors
    ///
    /// Returns the excess over `U` if the head and tail do not fit.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Capacity overflow or a rejected element's destructor can panic.
    pub fn from_head_tail(first: T, mut rest: Vec<T, A>) -> Result<Self, BoundedVecOutOfBounds> {
        check_growth(1, rest.len(), U)?;
        rest.insert(0, first);
        Ok(Self {
            inner: rest,
            witness: Range::PROOF,
        })
    }
}

// Compare against the space left instead of adding two lengths. Even a Vec
// of usize::MAX zero-sized elements can report the exact excess this way.
fn check_growth(len: usize, additional: usize, upper: usize) -> Result<(), BoundedVecOutOfBounds> {
    let remaining = upper - len;
    if additional > remaining {
        return Err(BoundedVecOutOfBounds::UpperBoundError {
            upper_bound: upper,
            got_larger_by: additional - remaining,
        });
    }
    Ok(())
}

impl<T, const L: usize, const U: usize, Lower, Upper, A: Allocator>
    BoundedVec<T, L, U, Range<Lower, Upper>, A>
{
    /// Appends an element, returning it and a bounds error if the vector is full.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics before insertion if the allocation would exceed `isize::MAX` bytes.
    pub fn try_push(&mut self, item: T) -> Result<(), (T, BoundedVecOutOfBounds)> {
        if let Err(error) = check_growth(self.len(), 1, U) {
            return Err((item, error));
        }
        self.inner.push(item);
        Ok(())
    }

    /// Inserts an element, returning it and a bounds error if the vector is full.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** If there is room, panics before insertion when
    /// `index > self.len()` or the allocation would exceed `isize::MAX` bytes.
    #[track_caller]
    pub fn try_insert(&mut self, index: usize, item: T) -> Result<(), (T, BoundedVecOutOfBounds)> {
        if let Err(error) = check_growth(self.len(), 1, U) {
            return Err((item, error));
        }
        self.inner.insert(index, item);
        Ok(())
    }

    /// Appends items if they all fit. A bounds error restores the original
    /// contents, although allocation capacity may have grown.
    ///
    /// # Errors
    ///
    /// Rejects an oversized iterator without calling `next` if its lower size
    /// hint proves it cannot fit. Otherwise stops at the first excess element.
    /// The reported excess is exact for exact-size iterators and a lower bound
    /// for other iterators.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** A panic from the iterator, a destructor or a capacity
    /// overflow can leave a prefix appended. The length stays within bounds.
    pub fn try_extend(
        &mut self,
        items: impl IntoIterator<Item = T>,
    ) -> Result<(), BoundedVecOutOfBounds> {
        let iter = items.into_iter();
        let original = self.len();
        check_growth(original, iter.size_hint().0, U)?;
        for item in iter {
            if let Err((_, error)) = self.try_push(item) {
                self.inner.truncate(original);
                return Err(error);
            }
        }
        Ok(())
    }
}

impl<T, const L: usize, const U: usize, Lower, A: Allocator>
    BoundedVec<T, L, U, Range<Lower, Limited<U>>, A>
{
    /// Whether the length has reached the logical upper bound.
    pub fn is_full(&self) -> bool {
        self.len() == U
    }

    /// How many more elements the bounds allow, regardless of allocation.
    pub fn remaining_capacity(&self) -> usize {
        U - self.len()
    }

    /// Appends an item or returns it in [`PushError`] if full.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics before insertion if the allocation would exceed `isize::MAX` bytes.
    pub fn push(&mut self, item: T) -> Result<(), PushError<T>> {
        self.try_push(item).map_err(|(item, _)| PushError(item))
    }

    /// Inserts at `index`. An invalid index or full vector returns the item.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics before insertion if the allocation would exceed `isize::MAX` bytes.
    pub fn insert(&mut self, index: usize, item: T) -> Result<(), InsertError<T>> {
        if index > self.len() {
            return Err(InsertError::InvalidIndex(item));
        }
        self.try_insert(index, item)
            .map_err(|(item, _)| InsertError::Full(item))
    }

    /// Appends items using [`Self::try_extend`]. A bounds error leaves the
    /// original contents intact, though the allocation may have grown.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** A panic from the iterator, a destructor or a capacity
    /// overflow can leave a prefix appended. The length stays within bounds.
    pub fn extend(
        &mut self,
        items: impl IntoIterator<Item = T>,
    ) -> Result<(), BoundedVecOutOfBounds> {
        self.try_extend(items)
    }

    /// Moves all items from `other`. On a bounds error neither vector changes.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics before moving items if the allocation would exceed `isize::MAX` bytes.
    pub fn append(&mut self, other: &mut Vec<T, A>) -> Result<(), BoundedVecOutOfBounds> {
        check_growth(self.len(), other.len(), U)?;
        self.inner.append(other);
        Ok(())
    }

    /// Clones the slice onto the end. A bounds error occurs before cloning.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Capacity overflow can panic. If `T::clone` panics,
    /// some clones may already have been appended, within the upper bound.
    pub fn extend_from_slice(&mut self, items: &[T]) -> Result<(), BoundedVecOutOfBounds>
    where
        T: Clone,
    {
        check_growth(self.len(), items.len(), U)?;
        self.inner.extend_from_slice(items);
        Ok(())
    }

    /// Appends an item, panicking if the vector is full.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics before insertion at the upper bound or on capacity overflow.
    #[cfg(feature = "panic")]
    #[track_caller]
    pub fn push_or_panic(&mut self, item: T) {
        if self.try_push(item).is_err() {
            panic!("Cannot push item: already at upper bound {U}");
        }
    }

    /// Inserts an item, panicking if the vector is full.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics before insertion at the upper bound,
    /// if `index > self.len()` or on capacity overflow.
    #[cfg(feature = "panic")]
    #[track_caller]
    pub fn insert_or_panic(&mut self, index: usize, item: T) {
        if self.try_insert(index, item).is_err() {
            panic!("Cannot insert item: already at upper bound {U}");
        }
    }

    /// Appends items one at a time, panicking at the first excess element.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** If an item would exceed the upper bound, capacity
    /// overflows or the iterator panics, previously appended items remain.
    #[cfg(feature = "panic")]
    #[track_caller]
    pub fn extend_or_panic(&mut self, items: impl IntoIterator<Item = T>) {
        for item in items {
            self.push_or_panic(item);
        }
    }
}

impl<T, const L: usize, Lower, A: Allocator>
    BoundedVec<T, L, { usize::MAX }, Range<Lower, Full>, A>
{
    /// Appends an item with standard [`Vec::push`] behavior.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics before insertion on length or allocation capacity overflow.
    #[track_caller]
    pub fn push(&mut self, item: T) {
        self.inner.push(item);
    }

    /// Inserts an item with standard [`Vec::insert`] behavior.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics before insertion if `index > self.len()` or capacity overflows.
    #[track_caller]
    pub fn insert(&mut self, index: usize, item: T) {
        self.inner.insert(index, item);
    }

    /// Moves all items from `other` and leaves it empty.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics before moving items on length or allocation capacity overflow.
    #[track_caller]
    pub fn append(&mut self, other: &mut Vec<T, A>) {
        self.inner.append(other);
    }

    /// Appends a clone of each item.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Capacity overflow can panic. If `T::clone` panics,
    /// a prefix of the slice may already have been appended.
    #[track_caller]
    pub fn extend_from_slice(&mut self, items: &[T])
    where
        T: Clone,
    {
        self.inner.extend_from_slice(items);
    }
}

/// Only full-range vectors implement infallible iterator extension.
impl<T, const L: usize, Lower, A: Allocator> Extend<T>
    for BoundedVec<T, L, { usize::MAX }, Range<Lower, Full>, A>
{
    /// # Panics
    ///
    /// **Panic-unsafe.** On capacity overflow or an iterator panic, items
    /// already appended can remain in the vector.
    fn extend<I: IntoIterator<Item = T>>(&mut self, items: I) {
        self.inner.extend(items);
    }
}

/// Full-range vectors can also extend from borrowed elements.
impl<'a, T: Clone + 'a, const L: usize, Lower, A: Allocator> Extend<&'a T>
    for BoundedVec<T, L, { usize::MAX }, Range<Lower, Full>, A>
{
    /// # Panics
    ///
    /// **Panic-unsafe.** A panic from the iterator, cloning or capacity overflow
    /// can leave a prefix appended.
    fn extend<I: IntoIterator<Item = &'a T>>(&mut self, items: I) {
        self.inner.extend(items.into_iter().cloned());
    }
}
