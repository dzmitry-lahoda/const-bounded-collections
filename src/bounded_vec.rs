use alloc::alloc::{Allocator, Global};
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::fmt;
use core::hash::{Hash, Hasher};
use thiserror::Error;

mod access;
mod capacity;
mod constructors;
mod conversions;
#[cfg(any(
    feature = "serde",
    feature = "borsh",
    feature = "proptest",
    feature = "arbitrary"
))]
mod features;
mod growth;
mod shrink;
mod slice_ops;
mod transform;
pub mod witnesses;

pub use conversions::OptBoundedVecToVec;
pub use growth::{InsertError, PushError};
use proof::Witness;
use witnesses::{AllowsEmpty, AtLeast, Full, Limited, Range};

/// A vector whose length stays in the inclusive range `L..=U`.
///
/// The default witness requires `L > 0`. Use [`EmptyBoundedVec`] for a zero minimum,
/// [`NonEmptyVec`] or [`EmptyVec`] for full-range growth and [`FixedVec`] to
/// disable resizing. Mutable access to the contents is restricted to slices.
///
/// Borsh and JSON schema generation require explicit bounds to fit in `u32`.
/// This is checked at compile time when the operation is used. Serde supports
/// the full `usize` range. Borsh also checks the actual length at serialization time.
///
/// ```compile_fail
/// use const_bounded_collections::BoundedVec;
/// let mut v: BoundedVec<u8, 1, 4> = [7].into();
/// let raw: &mut Vec<u8> = v.as_mut();
/// raw.clear();
/// ```
///
/// # Type Parameters
///
/// * `W` - proof of valid bounds that selects the available methods
/// * `A` - allocator of the underlying vector, defaulting to [`Global`]
///
/// # Panics
///
/// **Panic-unsafe.** Cloning propagates panics from element or allocator clones and capacity
/// overflow. The original vector retains its length and order.
#[derive(Clone)]
pub struct BoundedVec<
    T,
    const L: usize,
    const U: usize,
    W = witnesses::NonEmpty<L, U>,
    A: Allocator = Global,
> {
    inner: Vec<T, A>,
    witness: W,
}

// Deriving these traits would require the allocator itself to implement them.
impl<T: fmt::Debug, const L: usize, const U: usize, W: fmt::Debug, A: Allocator> fmt::Debug
    for BoundedVec<T, L, U, W, A>
{
    /// # Panics
    ///
    /// **Panic-unsafe.** A panic from a formatter can leave partial output.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BoundedVec")
            .field("inner", &self.inner)
            .field("witness", &self.witness)
            .finish()
    }
}

impl<T: PartialEq, const L: usize, const U: usize, W, A: Allocator> PartialEq
    for BoundedVec<T, L, U, W, A>
{
    /// # Panics
    ///
    /// **Panic-unsafe.** Propagates element comparison panics without changing either vector.
    fn eq(&self, other: &Self) -> bool {
        self.inner == other.inner
    }
}

impl<T: Eq, const L: usize, const U: usize, W, A: Allocator> Eq for BoundedVec<T, L, U, W, A> {}

impl<T: PartialOrd, const L: usize, const U: usize, W, A: Allocator> PartialOrd
    for BoundedVec<T, L, U, W, A>
{
    /// # Panics
    ///
    /// **Panic-unsafe.** Propagates element comparison panics without changing either vector.
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.inner.partial_cmp(&other.inner)
    }
}

impl<T: Ord, const L: usize, const U: usize, W, A: Allocator> Ord for BoundedVec<T, L, U, W, A> {
    /// # Panics
    ///
    /// **Panic-unsafe.** Propagates element comparison panics without changing either vector.
    fn cmp(&self, other: &Self) -> Ordering {
        self.inner.cmp(&other.inner)
    }
}

impl<T: Hash, const L: usize, const U: usize, W, A: Allocator> Hash for BoundedVec<T, L, U, W, A> {
    /// # Panics
    ///
    /// **Panic-unsafe.** A panic while hashing an element may leave the hasher partially updated.
    fn hash<H: Hasher>(&self, state: &mut H) {
        // Borrow<[T]> requires the same hash as the borrowed slice.
        self.as_slice().hash(state);
    }
}

/// A rejected length, index, or range.
#[derive(Error, PartialEq, Eq, Debug, Clone)]
pub enum BoundedVecOutOfBounds {
    /// The requested position is invalid for the operation.
    #[error("invalid index {index} for length {len}")]
    InvalidIndex {
        /// Requested position.
        index: usize,
        /// Current length.
        len: usize,
    },
    /// The requested range is reversed, overflows, or exceeds the current length.
    #[error("invalid range for length {len}")]
    InvalidRange {
        /// Current length.
        len: usize,
    },
    /// The allocator could not reserve space for another element.
    #[error("unable to reserve space for another element")]
    ReservationFailed,
    /// The length is below the minimum.
    #[error("Lower bound violation: smaller by {got_smaller_by} than {lower_bound}")]
    LowerBoundError {
        /// L (lower bound)
        lower_bound: usize,
        /// Number of items missing.
        got_smaller_by: usize,
    },
    /// The length exceeds the maximum.
    #[error("Upper bound violation: larger by {got_larger_by} than {upper_bound}")]
    UpperBoundError {
        /// U (upper bound)
        upper_bound: usize,
        /// Number of excess items.
        got_larger_by: usize,
    },
}

/// The trait lives in a private module so only this crate can supply proofs.
/// Constructors, conversions and decoders all use the same set of valid types.
mod proof {
    pub trait Witness<const L: usize, const U: usize>: Copy + core::fmt::Debug + 'static {
        const PROOF: Self;

        // An explicit usize::MAX differs from the full-range growth policy.
        #[cfg(any(feature = "borsh", feature = "schemars"))]
        const HAS_EXPLICIT_MAX: bool = true;

        #[cfg(feature = "borsh")]
        const BORSH_BOUNDS: () = if Self::HAS_EXPLICIT_MAX {
            kitness::usize::assert_fits_u32::<U>()
        } else {
            kitness::usize::assert_fits_u32::<L>()
        };

        #[cfg(feature = "schemars")]
        const SCHEMA_BOUNDS: () = {
            assert!(L <= u32::MAX as usize, "`minItems` must fit in `u32`");
            assert!(
                !Self::HAS_EXPLICIT_MAX || U <= u32::MAX as usize,
                "`maxItems` must fit in `u32`"
            );
        };
    }
}

// Preserve the upper-bound policy when changing only the lower bound.
type PossiblyEmpty<T, const U: usize, Upper, A> = BoundedVec<T, 0, U, Range<AllowsEmpty, Upper>, A>;
type AtLeastOne<T, const U: usize, Upper, A> = BoundedVec<T, 1, U, Range<AtLeast<1>, Upper>, A>;

/// A possibly empty vector with a checked upper bound.
pub type EmptyBoundedVec<T, const U: usize, A = Global> =
    BoundedVec<T, 0, U, witnesses::Empty<U>, A>;

/// A nonempty vector with checked lower and upper bounds.
pub type NonEmptyBoundedVec<T, const L: usize, const U: usize, A = Global> =
    BoundedVec<T, L, U, witnesses::NonEmpty<L, U>, A>;

/// A possibly empty vector with standard `Vec` growth.
pub type EmptyVec<T, A = Global> = BoundedVec<T, 0, { usize::MAX }, witnesses::EmptyFullRange, A>;

/// A vector with a positive minimum length and standard `Vec` growth.
pub type AtLeastVec<T, const L: usize, A = Global> =
    BoundedVec<T, L, { usize::MAX }, witnesses::NonEmptyFullRange<L>, A>;

/// A nonempty vector with standard `Vec` growth.
pub type NonEmptyVec<T, A = Global> = AtLeastVec<T, 1, A>;

/// A vector of exactly `N` elements, including the case `N == 0`.
///
/// ```compile_fail
/// use const_bounded_collections::FixedVec;
/// let mut pair: FixedVec<u8, 2> = [1, 2].into();
/// pair.push(3);
/// ```
pub type FixedVec<T, const N: usize, A = Global> = BoundedVec<T, N, N, witnesses::Fixed<N>, A>;

const fn check_len<const L: usize, const U: usize>(
    got: usize,
) -> Result<(), BoundedVecOutOfBounds> {
    if got < L {
        Err(BoundedVecOutOfBounds::LowerBoundError {
            lower_bound: L,
            got_smaller_by: L - got,
        })
    } else if got > U {
        Err(BoundedVecOutOfBounds::UpperBoundError {
            upper_bound: U,
            got_larger_by: got - U,
        })
    } else {
        Ok(())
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
