//! Zero-sized proofs that select the API for a pair of length bounds.
//!
//! Prefer the vector aliases when specifying a collection type. The two ends
//! of a range are independent, so adding an upper limit does not change how
//! the first element is accessed.

use super::Witness;
use core::marker::PhantomData;

/// Raw integer witnesses for interoperability with other kitness collections.
pub use kitness::usize as bounds;
pub use kitness::usize::{Fixed, fixed};

/// The vector may be empty.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub struct AllowsEmpty;

/// The vector always contains at least `L > 0` elements.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub struct AtLeast<const L: usize>;

mod sealed {
    pub trait Sealed {}

    impl Sealed for super::AllowsEmpty {}
    impl Sealed for super::AtLeast<1> {}
}

/// A lower bound preserved by in-place deduplication.
///
/// This trait is sealed. Only [`AllowsEmpty`] and [`AtLeast<1>`](AtLeast)
/// permit removing adjacent duplicates without checking the resulting length.
///
/// ```compile_fail,E0277
/// use const_bounded_collections::witnesses::CanDedup;
/// struct CustomLower;
/// impl CanDedup for CustomLower {}
/// ```
pub trait CanDedup: sealed::Sealed {}

impl CanDedup for AllowsEmpty {}
impl CanDedup for AtLeast<1> {}

/// Growth past `U` returns an error.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub struct Limited<const U: usize>;

/// Growth follows the underlying vector's capacity and panic behavior.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub struct Full;

/// A resizable vector with independent lower and upper bounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub struct Range<Lower, Upper>(PhantomData<(Lower, Upper)>);

/// A positive minimum and a checked maximum.
pub type NonEmpty<const L: usize, const U: usize> = Range<AtLeast<L>, Limited<U>>;

/// A zero minimum and a checked maximum.
pub type Empty<const U: usize> = Range<AllowsEmpty, Limited<U>>;

/// A positive minimum with standard vector growth, used by [`crate::AtLeastVec`].
pub type NonEmptyFullRange<const L: usize> = Range<AtLeast<L>, Full>;

/// A zero minimum with standard vector growth, used by [`crate::EmptyVec`].
pub type EmptyFullRange = Range<AllowsEmpty, Full>;

impl<const L: usize, const U: usize> Witness<L, U> for NonEmpty<L, U> {
    const PROOF: Self = {
        let _ = bounds::non_empty::<L, U>();
        Range(PhantomData)
    };
}

impl<const U: usize> Witness<0, U> for Empty<U> {
    const PROOF: Self = Range(PhantomData);
}

impl<const L: usize> Witness<L, { usize::MAX }> for NonEmptyFullRange<L> {
    const PROOF: Self = {
        let _ = bounds::non_empty::<L, { usize::MAX }>();
        Range(PhantomData)
    };

    #[cfg(any(feature = "borsh", feature = "schemars"))]
    const HAS_EXPLICIT_MAX: bool = false;
}

impl Witness<0, { usize::MAX }> for EmptyFullRange {
    const PROOF: Self = Range(PhantomData);

    #[cfg(any(feature = "borsh", feature = "schemars"))]
    const HAS_EXPLICIT_MAX: bool = false;
}

impl<const N: usize> Witness<N, N> for Fixed<N> {
    const PROOF: Self = fixed::<N>();
}

/// Proves `0 < L <= U`. Invalid bounds fail at compile time.
pub const fn non_empty<const L: usize, const U: usize>() -> NonEmpty<L, U> {
    NonEmpty::<L, U>::PROOF
}

/// Proves that a vector with upper bound `U` may be empty.
pub const fn empty<const U: usize>() -> Empty<U> {
    Empty::<U>::PROOF
}
