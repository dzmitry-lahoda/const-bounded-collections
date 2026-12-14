//! Release builds verify these concrete paths at link time. Arbitrary iterators,
//! element destructors and custom allocators can still panic.
use const_bounded_collections::{BoundedVec, EmptyBoundedVec, NonEmptyVec};

#[cfg_attr(not(debug_assertions), no_panic::no_panic)]
fn fallible_growth() -> bool {
    // Zero-sized items exercise the successful path without calling an allocator.
    let mut vector = EmptyBoundedVec::<(), 4>::new();
    vector.try_insert(usize::MAX, ()).is_err()
        && vector.try_remove(0).is_err()
        && vector.try_swap_remove(0).is_err()
        && vector.try_push(()).is_ok()
        && vector.try_extend([(); 2]).is_ok()
        && vector.try_extend([(); 2]).is_err()
        && vector.try_insert(1, ()).is_ok()
        && vector.try_insert(0, ()).is_err()
        && vector.len() == 4
}

#[test]
fn preallocated_growth_preserves_contents_on_rejection() {
    let mut vector = EmptyBoundedVec::<u8, 4>::with_capacity(4);
    assert!(vector.try_push(1).is_ok());
    assert!(vector.try_extend([2, 3]).is_ok());
    assert!(vector.try_extend([4, 5]).is_err());
    assert!(vector.try_insert(1, 4).is_ok());
    assert!(vector.try_insert(0, 5).is_err());
    assert_eq!(vector.as_slice(), [1, 4, 2, 3]);
}

#[cfg_attr(not(debug_assertions), no_panic::no_panic)]
fn accepts_length(input: Vec<u8>) -> bool {
    BoundedVec::<_, 2, 4>::from_vec_preserving_input(input).is_ok()
}

#[cfg_attr(not(debug_assertions), no_panic::no_panic)]
fn rejects_excess_head() -> bool {
    NonEmptyVec::from_head_tail((), vec![(); usize::MAX]).is_err()
}

#[test]
fn checked_growth_and_construction() {
    assert!(fallible_growth());
    assert!(rejects_excess_head());
    assert!(!accepts_length(vec![1]));
    assert!(accepts_length(vec![1, 2]));
    assert!(!accepts_length(vec![1, 2, 3, 4, 5]));
}
