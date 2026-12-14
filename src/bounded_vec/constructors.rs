use super::*;

impl<T, const L: usize, const U: usize, W: Witness<L, U>, A: Allocator> BoundedVec<T, L, U, W, A> {
    /// Wraps a vector without reallocating. Invalid type bounds fail at compile time.
    ///
    /// # Errors
    ///
    /// Returns the violated bound if the length falls outside `L..=U`.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** On rejection the input is dropped, which can propagate a destructor panic.
    ///
    /// ```
    /// use const_bounded_collections::{BoundedVec, EmptyBoundedVec};
    /// assert!(BoundedVec::<u8, 2, 8>::from_vec(vec![1, 2]).is_ok());
    /// assert!(EmptyBoundedVec::<u8, 8>::from_vec(vec![]).is_ok());
    /// ```
    pub fn from_vec(items: Vec<T, A>) -> Result<Self, BoundedVecOutOfBounds> {
        Self::from_vec_preserving_input(items).map_err(|(_, error)| error)
    }

    /// Checks the length and returns the original vector along with the error on
    /// rejection. Both outcomes preserve the allocation, allocator and elements.
    pub const fn from_vec_preserving_input(
        items: Vec<T, A>,
    ) -> Result<Self, (Vec<T, A>, BoundedVecOutOfBounds)> {
        match check_len::<L, U>(items.len()) {
            Ok(()) => Ok(Self {
                inner: items,
                witness: W::PROOF,
            }),
            Err(error) => Err((items, error)),
        }
    }
}

impl<T, const L: usize, const U: usize, W: Witness<L, U>, A: Allocator> TryFrom<Vec<T, A>>
    for BoundedVec<T, L, U, W, A>
{
    type Error = BoundedVecOutOfBounds;

    /// # Panics
    ///
    /// **Panic-unsafe.** A destructor may panic when a rejected vector is dropped.
    fn try_from(value: Vec<T, A>) -> Result<Self, Self::Error> {
        Self::from_vec(value)
    }
}

impl<T, const L: usize, const U: usize, W: Witness<L, U>, A: Allocator + Default> From<[T; L]>
    for BoundedVec<T, L, U, W, A>
{
    /// # Panics
    ///
    /// **Panic-unsafe.** Propagates a panic from the allocator's default constructor.
    fn from(arr: [T; L]) -> Self {
        let mut inner = Vec::with_capacity_in(L, A::default());
        inner.extend(arr);
        Self {
            inner,
            witness: W::PROOF,
        }
    }
}

impl<T, A: Allocator + Default> Default for FixedVec<T, 0, A> {
    /// # Panics
    ///
    /// **Panic-unsafe.** Propagates a panic from the allocator's default constructor.
    fn default() -> Self {
        [].into()
    }
}

impl<T, const U: usize, Upper, A: Allocator + Default> Default
    for BoundedVec<T, 0, U, Range<AllowsEmpty, Upper>, A>
where
    Range<AllowsEmpty, Upper>: Witness<0, U>,
{
    /// # Panics
    ///
    /// **Panic-unsafe.** Propagates a panic from the allocator's default constructor.
    fn default() -> Self {
        Self::new_in(A::default())
    }
}

impl<T, const U: usize, Upper, A: Allocator> BoundedVec<T, 0, U, Range<AllowsEmpty, Upper>, A>
where
    Range<AllowsEmpty, Upper>: Witness<0, U>,
{
    /// Creates an empty vector without allocating.
    pub fn new_in(allocator: A) -> Self {
        Self {
            inner: Vec::new_in(allocator),
            witness: Range::PROOF,
        }
    }

    /// Creates an empty vector with space for at least `capacity` elements.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics if the allocation would exceed `isize::MAX` bytes.
    pub fn with_capacity_in(capacity: usize, allocator: A) -> Self {
        Self {
            inner: Vec::with_capacity_in(capacity, allocator),
            witness: Range::PROOF,
        }
    }
}

impl<T, const U: usize, Upper> BoundedVec<T, 0, U, Range<AllowsEmpty, Upper>>
where
    Range<AllowsEmpty, Upper>: Witness<0, U>,
{
    /// Creates an empty vector with the global allocator.
    pub const fn new() -> Self {
        Self {
            inner: Vec::new(),
            witness: Range::PROOF,
        }
    }

    /// Creates an empty vector with at least the requested allocation capacity.
    /// Reserving more than `U` elements does not increase the length limit.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics if the allocation would exceed `isize::MAX` bytes.
    pub fn with_capacity(capacity: usize) -> Self {
        Self::with_capacity_in(capacity, Global)
    }
}

impl<T, const U: usize, Upper> BoundedVec<T, 1, U, Range<AtLeast<1>, Upper>>
where
    Range<AtLeast<1>, Upper>: Witness<1, U>,
{
    /// Creates a vector containing just `first`.
    pub fn new(first: T) -> Self {
        Self::new_in(first, Global)
    }

    /// Creates a vector containing `first` with capacity for at least
    /// `capacity` elements in total. The length limit remains `U`.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics if the allocation would exceed `isize::MAX` bytes.
    pub fn with_capacity(capacity: usize, first: T) -> Self {
        Self::with_capacity_in(capacity, first, Global)
    }
}

impl<T, const U: usize, Upper, A: Allocator> BoundedVec<T, 1, U, Range<AtLeast<1>, Upper>, A>
where
    Range<AtLeast<1>, Upper>: Witness<1, U>,
{
    /// Creates a vector containing just `first` in the supplied allocator.
    pub fn new_in(first: T, allocator: A) -> Self {
        Self::with_capacity_in(1, first, allocator)
    }

    /// Creates a vector containing `first` with room for at least `capacity` items in total.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics if the allocation would exceed `isize::MAX` bytes.
    pub fn with_capacity_in(capacity: usize, first: T, allocator: A) -> Self {
        let mut inner = Vec::with_capacity_in(capacity.max(1), allocator);
        inner.push(first);
        Self {
            inner,
            witness: Range::PROOF,
        }
    }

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

impl<T, const L: usize, const U: usize, Upper, A: Allocator>
    BoundedVec<T, L, U, Range<AtLeast<L>, Upper>, A>
{
    /// Returns `None` for empty input and validates both bounds otherwise.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Dropping a rejected input can propagate a destructor panic.
    pub fn opt_empty_vec(v: Vec<T, A>) -> Result<Option<Self>, BoundedVecOutOfBounds>
    where
        Range<AtLeast<L>, Upper>: Witness<L, U>,
    {
        if v.is_empty() {
            Ok(None)
        } else {
            Self::from_vec(v).map(Some)
        }
    }
}
