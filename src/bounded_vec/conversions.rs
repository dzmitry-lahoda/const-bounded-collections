use super::*;

impl<T, const L: usize, const U: usize, W, A: Allocator> BoundedVec<T, L, U, W, A> {
    /// Removes the length constraints without reallocating.
    pub fn into_vec(self) -> Vec<T, A> {
        self.inner
    }

    /// Changes to wider bounds without reallocating. The destination type selects
    /// both bounds and the growth policy. Narrower bounds fail at compile time.
    ///
    /// ```
    /// use const_bounded_collections::{BoundedVec, EmptyVec, NonEmptyVec};
    /// let pair: BoundedVec<u8, 2, 4> = [1, 2].into();
    /// let mut items: NonEmptyVec<_> = pair.widen();
    /// items.push(3);
    /// let all: EmptyVec<_> = items.widen();
    /// ```
    ///
    /// ```compile_fail
    /// use const_bounded_collections::BoundedVec;
    /// let v: BoundedVec<u8, 1, 4> = [1].into();
    /// let _: BoundedVec<u8, 2, 4> = v.widen();
    /// ```
    pub fn widen<const MIN: usize, const MAX: usize, Target: Witness<MIN, MAX>>(
        self,
    ) -> BoundedVec<T, MIN, MAX, Target, A> {
        const {
            assert!(
                MIN <= L && U <= MAX,
                "target does not cover the source bounds"
            );
        }
        BoundedVec {
            inner: self.inner,
            witness: Target::PROOF,
        }
    }

    /// Checks the current length against the destination bounds, reusing the allocation.
    /// Use `widen` to relax a bound.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Dropping the vector on rejection can propagate a destructor panic.
    pub fn try_narrow<const MIN: usize, const MAX: usize, Target: Witness<MIN, MAX>>(
        self,
    ) -> Result<BoundedVec<T, MIN, MAX, Target, A>, BoundedVecOutOfBounds> {
        const {
            assert!(
                L <= MIN && MAX <= U,
                "target is not within the source bounds"
            );
        }
        self.inner.try_into()
    }

    /// Keeps the allocation and disables resizing if there are exactly `N` items.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Dropping the vector on rejection can propagate a destructor panic.
    pub fn try_fixed<const N: usize>(self) -> Result<FixedVec<T, N, A>, BoundedVecOutOfBounds> {
        self.inner.try_into()
    }
}

impl<T, const L: usize, const U: usize, Lower, Upper, A: Allocator>
    BoundedVec<T, L, U, Range<Lower, Upper>, A>
where
    Range<AllowsEmpty, Upper>: Witness<0, U>,
{
    /// Relaxes the minimum to zero, keeping the allocation and growth policy.
    pub fn into_empty_allowed(self) -> PossiblyEmpty<T, U, Upper, A> {
        BoundedVec {
            inner: self.inner,
            witness: Range::PROOF,
        }
    }
}

impl<T, const U: usize, Upper, A: Allocator> PossiblyEmpty<T, U, Upper, A>
where
    Range<AtLeast<1>, Upper>: Witness<1, U>,
{
    /// Checks for at least one element, preserving the upper bound and allocation.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Dropping the allocator on rejection can propagate a destructor panic.
    pub fn try_non_empty(self) -> Result<AtLeastOne<T, U, Upper, A>, BoundedVecOutOfBounds> {
        self.inner.try_into()
    }
}

impl<T, const N: usize, A: Allocator> FixedVec<T, N, A> {
    /// Enables resizing from zero to `N` while keeping the allocation.
    pub fn into_empty_allowed(self) -> EmptyBoundedVec<T, N, A> {
        BoundedVec {
            inner: self.inner,
            witness: witnesses::empty(),
        }
    }

    /// Moves the elements into an array and releases the allocation.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** The allocator's destructor may panic when the input is consumed.
    pub fn into_array(self) -> [T; N] {
        access::guaranteed(self.inner.try_into().ok())
    }
}

impl<T, const U: usize, Upper> BoundedVec<T, 0, U, Range<AllowsEmpty, Upper>>
where
    Range<AllowsEmpty, Upper>: Witness<0, U>,
{
    /// Transfers the entire allocation to the caller, leaving an empty vector.
    #[allow(
        clippy::mem_replace_with_default,
        reason = "mem::take is not const-stable"
    )]
    pub const fn take_vec(&mut self) -> Vec<T> {
        core::mem::replace(&mut self.inner, Vec::new())
    }
}

impl<T, const L: usize, const U: usize, W: Copy> BoundedVec<T, L, U, W> {
    /// Extracts the vector without cloning. For custom allocators use [`Self::into_vec`].
    #[allow(
        clippy::mem_replace_with_default,
        reason = "mem::take is not const-stable"
    )]
    pub const fn to_vec(mut self) -> Vec<T> {
        let inner = core::mem::replace(&mut self.inner, Vec::new());
        // The replacement has no allocation, and the Copy witness needs no drop.
        core::mem::forget(self);
        inner
    }
}

impl<T, const L: usize, const U: usize, W, A: Allocator> From<BoundedVec<T, L, U, W, A>>
    for Vec<T, A>
{
    fn from(v: BoundedVec<T, L, U, W, A>) -> Self {
        v.inner
    }
}

/// Converts an optional bounded vector into a vector with the same allocator type.
pub trait OptBoundedVecToVec<T, A: Allocator = Global> {
    /// Convert an optional bounded vector to a `Vec`, using an empty vector for `None`.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** For `None`, propagates a panic from the allocator's default constructor.
    fn to_vec(self) -> Vec<T, A>;
}

impl<T, const L: usize, const U: usize, W, A: Allocator + Default> OptBoundedVecToVec<T, A>
    for Option<BoundedVec<T, L, U, W, A>>
{
    fn to_vec(self) -> Vec<T, A> {
        self.map_or_else(|| Vec::new_in(A::default()), BoundedVec::into_vec)
    }
}
