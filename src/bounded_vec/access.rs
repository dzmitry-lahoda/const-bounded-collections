use super::*;
use core::borrow::{Borrow, BorrowMut};
use core::num::NonZeroUsize;
use core::ops::{Index, IndexMut};
use core::slice::{Iter, IterMut, SliceIndex};

// Only used when a length proof or a checked range guarantees success.
#[allow(
    clippy::expect_used,
    reason = "the caller has already proved the length"
)]
pub(super) const fn guaranteed<T>(value: Option<T>) -> T {
    value.expect("verified length invariant")
}

impl<T, const L: usize, const U: usize, W, A: Allocator> BoundedVec<T, L, U, W, A> {
    /// Returns the current length. Only possibly empty vectors expose `is_empty`.
    #[allow(clippy::len_without_is_empty)]
    pub const fn len(&self) -> usize {
        self.inner.len()
    }

    /// Returns a mutable slice for operations such as sorting, swapping and reversing.
    pub const fn as_mut_slice(&mut self) -> &mut [T] {
        self.inner.as_mut_slice()
    }

    /// Returns a reference to underlying `Vec`
    ///
    /// # Example
    /// ```
    /// use const_bounded_collections::BoundedVec;
    /// use std::convert::TryInto;
    ///
    /// let data: BoundedVec<_, 2, 8> = vec![1u8, 2].try_into().unwrap();
    /// assert_eq!(data.as_vec(), &vec![1u8,2]);
    /// ```
    pub const fn as_vec(&self) -> &Vec<T, A> {
        &self.inner
    }

    /// Extracts a slice containing the entire vector.
    ///
    /// # Example
    /// ```
    /// use const_bounded_collections::BoundedVec;
    /// use std::convert::TryInto;
    ///
    /// let data: BoundedVec<_, 2, 8> = vec![1u8, 2].try_into().unwrap();
    /// assert_eq!(data.as_slice(), &[1u8,2]);
    /// ```
    pub const fn as_slice(&self) -> &[T] {
        self.inner.as_slice()
    }

    /// Returns a reference for an element at index or `None` if out of bounds
    ///
    /// # Example
    ///
    /// ```
    /// use const_bounded_collections::BoundedVec;
    /// let data: BoundedVec<u8, 2, 8> = [1u8,2].into();
    /// let elem = *data.get(1).unwrap();
    /// assert_eq!(elem, 2);
    /// ```
    pub const fn get(&self, index: usize) -> Option<&T> {
        if index < self.len() {
            Some(&self.as_slice()[index])
        } else {
            None
        }
    }

    /// Returns a mutable reference for an element at index or `None` if out of bounds
    ///
    /// # Example
    ///
    /// ```
    /// use const_bounded_collections::BoundedVec;
    /// let mut data: BoundedVec<u8, 2, 8> = [1u8,2].into();
    /// let elem = *data.get_mut(1).unwrap();
    /// assert_eq!(elem, 2);
    /// ```
    pub const fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        if index < self.len() {
            Some(&mut self.as_mut_slice()[index])
        } else {
            None
        }
    }

    /// Returns an iterator
    pub fn iter(&self) -> Iter<'_, T> {
        self.inner.iter()
    }

    /// Returns an iterator that allows to modify each value
    pub fn iter_mut(&mut self) -> IterMut<'_, T> {
        self.inner.iter_mut()
    }
}

impl<T, const U: usize, Upper, A: Allocator> BoundedVec<T, 0, U, Range<AllowsEmpty, Upper>, A> {
    /// Whether there are no elements.
    pub const fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    /// Borrows the first element, if present.
    pub const fn first(&self) -> Option<&T> {
        self.as_slice().first()
    }

    /// Mutably borrows the first element, if present.
    pub const fn first_mut(&mut self) -> Option<&mut T> {
        self.as_mut_slice().first_mut()
    }

    /// Borrows the last element, if present.
    pub const fn last(&self) -> Option<&T> {
        self.as_slice().last()
    }

    /// Mutably borrows the last element, if present.
    pub const fn last_mut(&mut self) -> Option<&mut T> {
        self.as_mut_slice().last_mut()
    }

    /// Splits off a reference to the first element, or returns `None` if empty.
    pub const fn split_first(&self) -> Option<(&T, &[T])> {
        self.as_slice().split_first()
    }

    /// Mutably borrows the first element and the rest, if present.
    pub const fn split_first_mut(&mut self) -> Option<(&mut T, &mut [T])> {
        self.as_mut_slice().split_first_mut()
    }

    /// Splits off a reference to the last element, or returns `None` if empty.
    pub const fn split_last(&self) -> Option<(&T, &[T])> {
        self.as_slice().split_last()
    }

    /// Mutably borrows the last element and the rest, if present.
    pub const fn split_last_mut(&mut self) -> Option<(&mut T, &mut [T])> {
        self.as_mut_slice().split_last_mut()
    }

    /// Borrows a minimum element, if present.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Propagates comparison panics without changing the vector.
    pub fn min_element(&self) -> Option<&T>
    where
        T: Ord,
    {
        self.iter().min()
    }

    /// Borrows a maximum element, if present.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Propagates comparison panics without changing the vector.
    pub fn max_element(&self) -> Option<&T>
    where
        T: Ord,
    {
        self.iter().max()
    }

    /// Reduces the elements from left to right, or returns `None` if empty.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Propagates a panic from `f`. The vector is consumed.
    pub fn reduce(self, f: impl FnMut(T, T) -> T) -> Option<T> {
        self.into_iter().reduce(f)
    }
}

// Only witnesses with a positive lower bound can use these accessors.
impl<T, const L: usize, const U: usize, Upper, A: Allocator>
    BoundedVec<T, L, U, Range<AtLeast<L>, Upper>, A>
{
    /// Returns the length with its nonzero guarantee.
    ///
    /// ```compile_fail
    /// use const_bounded_collections::NonEmptyVec;
    /// let v: NonEmptyVec<u8> = [1].into();
    /// v.is_empty();
    /// ```
    pub const fn non_zero_len(&self) -> NonZeroUsize {
        guaranteed(NonZeroUsize::new(self.len()))
    }

    /// Borrows the first element.
    pub const fn first(&self) -> &T {
        guaranteed(self.as_slice().first())
    }

    /// Mutably borrows the first element.
    pub const fn first_mut(&mut self) -> &mut T {
        guaranteed(self.as_mut_slice().first_mut())
    }

    /// Borrows the last element.
    pub const fn last(&self) -> &T {
        guaranteed(self.as_slice().last())
    }

    /// Mutably borrows the last element.
    pub const fn last_mut(&mut self) -> &mut T {
        guaranteed(self.as_mut_slice().last_mut())
    }

    /// Borrows the first element and the remaining slice.
    pub const fn split_first(&self) -> (&T, &[T]) {
        guaranteed(self.as_slice().split_first())
    }

    /// Mutably borrows the first element and the remaining slice.
    pub const fn split_first_mut(&mut self) -> (&mut T, &mut [T]) {
        guaranteed(self.as_mut_slice().split_first_mut())
    }

    /// Borrows the last element and the preceding slice.
    pub const fn split_last(&self) -> (&T, &[T]) {
        guaranteed(self.as_slice().split_last())
    }

    /// Mutably borrows the last element and the preceding slice.
    pub const fn split_last_mut(&mut self) -> (&mut T, &mut [T]) {
        guaranteed(self.as_mut_slice().split_last_mut())
    }

    /// Borrows a minimum element.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Propagates comparison panics without changing the vector.
    pub fn min_element(&self) -> &T
    where
        T: Ord,
    {
        guaranteed(self.iter().min())
    }

    /// Borrows a maximum element.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Propagates comparison panics without changing the vector.
    pub fn max_element(&self) -> &T
    where
        T: Ord,
    {
        guaranteed(self.iter().max())
    }

    /// Reduces the elements from left to right.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Propagates a panic from `f`. The vector is consumed.
    pub fn reduce(self, f: impl FnMut(T, T) -> T) -> T {
        guaranteed(self.into_iter().reduce(f))
    }
}

impl<T, const N: usize, A: Allocator> FixedVec<T, N, A> {
    /// Borrows the fixed-length contents as an array.
    pub const fn as_array(&self) -> &[T; N] {
        guaranteed(self.as_slice().as_array())
    }

    /// Mutably borrows the fixed-length contents as an array.
    pub const fn as_mut_array(&mut self) -> &mut [T; N] {
        guaranteed(self.as_mut_slice().as_mut_array())
    }
}

impl<T, const L: usize, const U: usize, W, A: Allocator> IntoIterator
    for BoundedVec<T, L, U, W, A>
{
    type Item = T;
    type IntoIter = <Vec<T, A> as IntoIterator>::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        self.inner.into_iter()
    }
}

impl<'a, T, const L: usize, const U: usize, W, A: Allocator> IntoIterator
    for &'a BoundedVec<T, L, U, W, A>
{
    type Item = &'a T;
    type IntoIter = core::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.inner.iter()
    }
}

impl<'a, T, const L: usize, const U: usize, W, A: Allocator> IntoIterator
    for &'a mut BoundedVec<T, L, U, W, A>
{
    type Item = &'a mut T;
    type IntoIter = core::slice::IterMut<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.inner.iter_mut()
    }
}

impl<T, const L: usize, const U: usize, W, A: Allocator> AsRef<Vec<T, A>>
    for BoundedVec<T, L, U, W, A>
{
    fn as_ref(&self) -> &Vec<T, A> {
        &self.inner
    }
}

impl<T, const L: usize, const U: usize, W, A: Allocator> AsRef<[T]> for BoundedVec<T, L, U, W, A> {
    fn as_ref(&self) -> &[T] {
        self.inner.as_ref()
    }
}

impl<T, const L: usize, const U: usize, W, A: Allocator> AsMut<[T]> for BoundedVec<T, L, U, W, A> {
    fn as_mut(&mut self) -> &mut [T] {
        self.inner.as_mut()
    }
}

impl<T, const L: usize, const U: usize, W, A: Allocator> Borrow<[T]> for BoundedVec<T, L, U, W, A> {
    fn borrow(&self) -> &[T] {
        self.as_slice()
    }
}

impl<T, const L: usize, const U: usize, W, A: Allocator> BorrowMut<[T]>
    for BoundedVec<T, L, U, W, A>
{
    fn borrow_mut(&mut self) -> &mut [T] {
        self.as_mut_slice()
    }
}

/// # Panics
///
/// **Panic-unsafe.** Indexing panics for an invalid index or slice range. Use [`BoundedVec::get`]
/// to check an index without panicking.
impl<T, const L: usize, const U: usize, W, A: Allocator, I: SliceIndex<[T]>> Index<I>
    for BoundedVec<T, L, U, W, A>
{
    type Output = I::Output;

    /// # Panics
    ///
    /// **Panic-unsafe.** Panics on an invalid index or range.
    #[track_caller]
    fn index(&self, index: I) -> &Self::Output {
        &self.inner[index]
    }
}

/// # Panics
///
/// **Panic-unsafe.** Mutable indexing panics for an invalid index or slice range before mutation.
impl<T, const L: usize, const U: usize, W, A: Allocator, I: SliceIndex<[T]>> IndexMut<I>
    for BoundedVec<T, L, U, W, A>
{
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics on an invalid index or range before mutation.
    #[track_caller]
    fn index_mut(&mut self, index: I) -> &mut Self::Output {
        &mut self.inner[index]
    }
}
