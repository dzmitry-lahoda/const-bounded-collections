use super::*;
use core::cmp::Ordering;

// Compare only the contents, independent of the witnesses, bounds and allocators.
macro_rules! slice_eq {
    ([$($params:tt)*] $left:ty, $right:ty) => {
        impl<T: PartialEq<B>, B, const L: usize, const U: usize, W, A: Allocator, $($params)*>
            PartialEq<$right> for $left
        {
            /// # Panics
            ///
            /// **Panic-unsafe.** Propagates panics from element comparisons.
            fn eq(&self, other: &$right) -> bool {
                self[..] == other[..]
            }
        }
    };
}

slice_eq!([const MIN: usize, const MAX: usize, V, C: Allocator]
    BoundedVec<T, L, U, W, A>, BoundedVec<B, MIN, MAX, V, C>);
slice_eq!([C: Allocator] BoundedVec<T, L, U, W, A>, Vec<B, C>);
slice_eq!([C: Allocator] Vec<T, C>, BoundedVec<B, L, U, W, A>);
slice_eq!([] BoundedVec<T, L, U, W, A>, [B]);
slice_eq!([] [T], BoundedVec<B, L, U, W, A>);
slice_eq!([] BoundedVec<T, L, U, W, A>, &[B]);
slice_eq!([] &[T], BoundedVec<B, L, U, W, A>);
slice_eq!([] BoundedVec<T, L, U, W, A>, &mut [B]);
slice_eq!([] &mut [T], BoundedVec<B, L, U, W, A>);
slice_eq!([const N: usize] BoundedVec<T, L, U, W, A>, [B; N]);
slice_eq!([const N: usize] [T; N], BoundedVec<B, L, U, W, A>);
slice_eq!([const N: usize] BoundedVec<T, L, U, W, A>, &[B; N]);
slice_eq!([const N: usize] &[T; N], BoundedVec<B, L, U, W, A>);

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
