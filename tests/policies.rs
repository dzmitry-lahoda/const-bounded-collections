use const_bounded_collections::*;
use std::alloc::System;
use std::panic::{AssertUnwindSafe, catch_unwind};

#[test]
fn fixed_vectors_release_capacity_and_filter_into_checked_vectors() {
    let zero = FixedVec::<String, 0, System>::default();
    assert!(zero.into_empty_allowed().is_empty());

    let mut input = Vec::with_capacity_in(32, System);
    input.extend([1u8, 2, 3]);
    let mut fixed: FixedVec<u8, 3, System> = input.try_into().unwrap();
    let old_capacity = fixed.capacity();
    fixed.shrink_to_fit();
    assert!(fixed.capacity() < old_capacity);
    assert_eq!(fixed.as_array(), &[1, 2, 3]);

    let mapped: EmptyBoundedVec<u16, 3, System> = fixed
        .clone()
        .filter_mapped(|n| (n != 2).then_some(u16::from(n)));
    assert_eq!(mapped, [1, 3]);
    let ptr = fixed.as_slice().as_ptr();
    let mut filtered: EmptyBoundedVec<u8, 3, System> = fixed.filtered(|&n| n > 1);
    assert_eq!(filtered.as_slice().as_ptr(), ptr);
    assert_eq!(filtered, [2, 3]);
    filtered.push(4).unwrap();
    assert_eq!(filtered.push(5), Err(PushError(5)));
}

#[test]
fn changing_bounds_uses_the_destinations_growth_policy() {
    let mut data = EmptyBoundedVec::<u8, 3, System>::with_capacity_in(8, System);
    assert!(data.capacity() >= 8);
    data.push(1).unwrap();
    let ptr = data.as_slice().as_ptr();
    let wider: EmptyBoundedVec<_, 8, System> = data.widen();
    let smaller: EmptyBoundedVec<_, 1, System> = wider.try_narrow().unwrap();
    let mut unlimited: EmptyVec<_, System> = smaller.widen();
    unlimited.push(2);
    assert_eq!(unlimited.as_slice().as_ptr(), ptr);
    let too_small: Result<EmptyBoundedVec<_, 1, System>, _> = unlimited.try_narrow();
    assert!(too_small.is_err());

    let pair: BoundedVec<u8, 2, 4> = [2, 3].into();
    let mut positive: AtLeastVec<_, 2> = pair.widen();
    positive.push(4);
    let mut one: NonEmptyVec<_> = positive.widen();
    one.push(5);
    let mut checked: BoundedVec<_, 1, { usize::MAX }> = one.try_narrow().unwrap();
    checked.push(6).unwrap();
    assert_eq!(checked, [2, 3, 4, 5, 6]);
}

#[test]
fn custom_allocator_construction_and_optional_conversion() {
    let allocator = System;
    let items = NonEmptyVec::new_in(7, &allocator);
    assert!(std::ptr::eq(*items.allocator(), &allocator));
    let data = NonEmptyBoundedVec::<_, 1, 3, System>::with_capacity_in(5, 2, System);
    assert!(data.capacity() >= 5);
    let items: Vec<_, System> = Some(data).to_vec();
    assert_eq!(items, [2]);
    let fixed: FixedVec<u8, 2> = [1, 2].into();
    assert_eq!(Some(fixed).to_vec(), [1, 2]);
    assert!(None::<EmptyVec<u8, System>>.to_vec().is_empty());
    type Pair = BoundedVec<u8, 2, 3>;
    assert!(Pair::opt_empty_vec(vec![]).unwrap().is_none());
    assert!(Pair::opt_empty_vec(vec![1]).is_err());
    assert_eq!(Pair::opt_empty_vec(vec![1, 2]).unwrap().to_vec(), [1, 2]);
}

#[test]
fn equality_uses_elements_across_bounds_and_allocators() {
    let a: FixedVec<String, 2, System> = ["a".into(), "b".into()].into();
    let b: BoundedVec<&str, 2, 4> = ["a", "b"].into();
    let raw = vec!["a", "b"];
    assert_eq!(a, b);
    assert_eq!(b, a);
    assert_eq!(a, raw);
    assert_eq!(raw, a);
    assert_eq!(a, raw[..]);
    assert_eq!(raw.as_slice(), a);
    assert_eq!(a, &["a", "b"]);
    assert_ne!(["b", "a"], a);
    assert_ne!(a, ["a"]);
}

#[test]
fn checked_indices_return_errors_without_mutation() {
    let mut data: BoundedVec<u8, 2, 4> = [1, 2].into();
    let invalid = BoundedVecOutOfBounds::InvalidIndex { index: 3, len: 2 };
    assert_eq!(data.try_insert(3, 5), Err((5, invalid.clone())));
    assert_eq!(data.try_remove(3), Err(invalid.clone()));
    assert_eq!(data.try_swap_remove(3), Err(invalid));
    assert_eq!(
        data.try_swap_remove(0),
        Err(BoundedVecOutOfBounds::LowerBoundError {
            lower_bound: 2,
            got_smaller_by: 1,
        })
    );
    assert_eq!(data, [1, 2]);
    data.try_insert(2, 3).unwrap();
    assert_eq!(data.try_swap_remove(0), Ok(1));
    assert_eq!(data, [3, 2]);

    let mut empty = EmptyVec::<u8>::new();
    assert!(empty.try_insert(1, 1).is_err());
    assert!(empty.try_remove(0).is_err());
    assert!(empty.try_swap_remove(0).is_err());
}

#[cfg(feature = "panic")]
#[test]
fn swap_remove_or_panic_checks_before_mutation() {
    let mut data = NonEmptyVec::new(1);
    data.push(2);
    assert_eq!(data.swap_remove_or_panic(0), 1);
    for index in [0, 1] {
        assert!(catch_unwind(AssertUnwindSafe(|| data.swap_remove_or_panic(index))).is_err());
        assert_eq!(data, [2]);
    }
}

#[test]
fn witnesses_search_dedup_and_reservation() {
    let _: witnesses::NonEmpty<1, 6> = witnesses::non_empty();
    let _: witnesses::Empty<6> = witnesses::empty();
    let mut data: BoundedVec<u8, 1, 6> = vec![1, 1, 2, 3, 4].try_into().unwrap();
    assert_eq!(data.binary_search_by(|n| n.cmp(&3)), Ok(3));
    assert_eq!(data.binary_search_by_key(&5, |n| *n), Err(5));
    data.dedup_by(|a, b| *a == *b);
    data.dedup_by_key(|n| *n / 2);
    assert_eq!(data, [1, 2, 4]);
    let mut empty: EmptyBoundedVec<_, 6> = data.into_empty_allowed();
    empty.reserve_exact(10);
    assert!(empty.capacity() >= 13);
    empty.try_reserve(20).unwrap();
    empty.try_reserve_exact(40).unwrap();
    assert!(empty.capacity() >= 43);
    assert!(empty.try_reserve_exact(usize::MAX).is_err());
    assert_eq!(empty.remaining_capacity(), 3);
}

#[test]
fn empty_and_nonempty_accessors_have_distinct_returns() {
    let mut optional = EmptyBoundedVec::<u8, 2>::default();
    assert_eq!(optional.first_mut(), None);
    assert_eq!(optional.split_last_mut(), None);
    optional.push(1).unwrap();
    *optional.first_mut().unwrap() += 1;
    assert_eq!(optional.last(), Some(&2));

    let mut required: AtLeastVec<u8, 2> = [1, 2].into();
    assert_eq!(required.non_zero_len().get(), 2);
    *required.first_mut() += 1;
    let (last, rest) = required.split_last_mut();
    *last += rest[0];
    assert_eq!(required.as_slice(), &[2, 4]);
}

#[test]
fn bounded_growth_checks_the_logical_limit() {
    let mut data = EmptyBoundedVec::<u8, 2>::from_vec(Vec::with_capacity(16)).unwrap();
    assert_eq!(data.insert(1, 3), Err(InsertError::InvalidIndex(3)));
    data.push(2).unwrap();
    assert_eq!(data.remaining_capacity(), 1);
    data.insert(0, 1).unwrap();
    assert!(data.is_full());
    assert_eq!(data.push(3), Err(PushError(3)));
    assert_eq!(data.insert(1, 4), Err(InsertError::Full(4)));
    assert_eq!(data.as_slice(), &[1, 2]);
}

#[test]
fn bounded_bulk_growth_rejects_partial_changes() {
    let mut data: BoundedVec<u8, 1, 5> = [1].into();
    let mut source = vec![2, 3, 4, 5, 6];
    assert!(data.append(&mut source).is_err());
    assert_eq!(source, [2, 3, 4, 5, 6]);
    assert!(data.extend_from_slice(&source).is_err());
    assert!(data.extend((2..=6).filter(|_| true)).is_err());
    assert_eq!(data.as_slice(), &[1]);
    data.extend([2]).unwrap();
    data.extend_from_slice(&[3]).unwrap();
    let mut tail = vec![4, 5];
    data.append(&mut tail).unwrap();
    assert!(tail.is_empty());
    assert_eq!(data.as_slice(), &[1, 2, 3, 4, 5]);
}

#[test]
fn full_range_growth_and_unrestricted_shrinking() {
    let mut data = EmptyVec::new();
    data.push(1);
    data.insert(0, 0);
    data.extend([2, 3]);
    data.extend_from_slice(&[4]);
    data.append(&mut vec![5]);
    data.retain(|x| *x != 1);
    assert_eq!(data.remove(0), 0);
    assert_eq!(data.swap_remove(0), 2);
    assert_eq!(data.pop(), Some(4));
    data.truncate(1);
    assert_eq!(data.drain(..).collect::<Vec<_>>(), [5]);
    assert_eq!(data.pop(), None);
    data.push(6);
    data.clear();
    assert!(data.is_empty());
}

#[test]
fn shrinking_respects_the_minimum_length() {
    let mut data: BoundedVec<u8, 2, 6> = [1, 2].into();
    assert!(data.pop().is_err());
    assert!(data.remove(0).is_err());
    assert!(data.swap_remove(1).is_err());
    assert!(data.truncate(1).is_err());
    assert!(data.retain(|x| *x == 2).is_err());
    assert!(data.try_drain(0..1).is_err());
    assert_eq!(data.as_slice(), &[1, 2]);
    data.extend([3, 4, 5, 6]).unwrap();
    assert_eq!(data.removable_len(), 4);
    assert_eq!(data.try_drain(0..2).unwrap().as_slice(), &[1, 2]);
    data.retain(|x| *x != 4).unwrap();
    data.truncate_to_min();
    assert!(data.is_at_lower_bound());
    assert_eq!(data.as_slice(), &[3, 5]);
}

#[test]
fn iterator_panic_can_keep_a_prefix_within_bounds() {
    let mut data: BoundedVec<u8, 1, 3> = [1].into();
    let iter = [2, 3].into_iter().inspect(|x| assert_ne!(*x, 3));
    assert!(catch_unwind(AssertUnwindSafe(|| data.extend(iter))).is_err());
    assert_eq!(data.as_slice(), &[1, 2]);
}

#[test]
fn panicking_predicate_leaves_nonempty_vector_intact() {
    let mut data: AtLeastVec<u8, 2> = [1, 2].into();
    data.push(3);
    let result = catch_unwind(AssertUnwindSafe(|| {
        data.retain(|x| {
            assert_ne!(*x, 3);
            false
        })
    }));
    assert!(result.is_err());
    assert_eq!(data.as_slice(), &[1, 2, 3]);
}

#[test]
fn full_range_insert_panics_before_mutating_on_invalid_index() {
    let mut data: NonEmptyVec<u8> = [1].into();
    assert!(catch_unwind(AssertUnwindSafe(|| data.insert(2, 9))).is_err());
    assert_eq!(data.as_slice(), &[1]);
}

#[test]
fn full_range_overflow_panics_but_a_declared_limit_returns_an_error() {
    let mut full = EmptyVec::from_vec(vec![(); usize::MAX]).unwrap();
    assert!(catch_unwind(AssertUnwindSafe(|| full.push(()))).is_err());
    assert_eq!(full.len(), usize::MAX);
    let mut bounded = EmptyBoundedVec::<(), { usize::MAX }>::from_vec(full.into_vec()).unwrap();
    assert_eq!(bounded.push(()), Err(PushError(())));
}

#[test]
fn extrema_and_reduction_respect_empty_guarantees() {
    let empty = EmptyVec::<i32>::new();
    assert_eq!(empty.min_element(), None);
    assert_eq!(empty.max_element(), None);
    assert_eq!(empty.reduce(i32::max), None);
    let nonempty: NonEmptyVec<i32> = vec![2, 1, 3].try_into().unwrap();
    assert_eq!(nonempty.min_element(), &1);
    assert_eq!(nonempty.max_element(), &3);
    assert_eq!(nonempty.reduce(i32::max), 3);
}

#[test]
fn consuming_drain_preserves_bounds_allocator_and_order() {
    for start in 0..=4 {
        for end in start..=4 {
            let data: NonEmptyBoundedVec<u8, 4, 5, System> = [0, 1, 2, 3].into();
            let (mut rest, removed): (EmptyBoundedVec<u8, 5, System>, _) = data.drain(start..end);
            let mut expected = vec![0, 1, 2, 3];
            let taken: Vec<_> = expected.drain(start..end).collect();
            assert_eq!(rest.as_slice(), expected);
            assert_eq!(removed.as_slice(), taken);
            rest.push(4).unwrap();
        }
    }

    let data: NonEmptyVec<u8> = [7].into();
    let (rest, mut taken): (EmptyVec<_>, EmptyVec<_>) = data.drain(..);
    assert!(rest.is_empty());
    taken.push(8);
    assert_eq!(taken.as_slice(), &[7, 8]);
}

#[test]
fn in_place_drain_checks_before_mutation() {
    let mut data: BoundedVec<u8, 2, 5> = vec![1, 2, 3, 4].try_into().unwrap();
    assert!(data.try_drain(..).is_err());
    assert_eq!(
        data.try_drain(1..=usize::MAX),
        Err(BoundedVecOutOfBounds::InvalidRange { len: 4 })
    );
    assert_eq!(data.as_slice(), &[1, 2, 3, 4]);
    let removed: EmptyBoundedVec<u8, 5> = data.try_drain(1..=2).unwrap();
    assert_eq!(removed.as_slice(), &[2, 3]);
    core::mem::forget(data.try_drain(0..0).unwrap());
    assert_eq!(data.as_slice(), &[1, 4]);
}

#[test]
fn mapping_preserves_the_witness_and_filtering_weakens_only_the_minimum() {
    let empty: EmptyBoundedVec<u8, 3> = EmptyBoundedVec::new();
    let mapped: EmptyBoundedVec<_, 3> = empty.mapped(u16::from);
    assert!(mapped.try_non_empty().is_err());

    let data: AtLeastVec<u8, 3> = [2, 2, 4].into();
    let unique: NonEmptyVec<_> = data.deduplicated();
    assert_eq!(unique.as_slice(), &[2, 4]);
    let mut result: EmptyVec<_> = unique.filter_mapped(|x| x.checked_sub(5));
    result.push(3);
    let nonempty: NonEmptyVec<_> = result.try_non_empty().unwrap();
    assert_eq!(nonempty.first(), &3);
    assert!(nonempty.filtered(|_| false).is_empty());
}

#[test]
fn changing_bounds_reuses_storage() {
    let data: BoundedVec<u8, 2, 3> = [1, 2].into();
    let ptr = data.as_slice().as_ptr();
    let wider: BoundedVec<u8, 1, 6> = data.widen();
    let rejected: Result<BoundedVec<_, 3, 4>, _> = wider.clone().try_narrow();
    assert!(rejected.is_err());
    let narrower: BoundedVec<u8, 2, 3> = wider.try_narrow().unwrap();
    let mut pair: FixedVec<u8, 2> = narrower.try_fixed().unwrap();
    assert_eq!(pair.as_array().as_ptr(), ptr);
    pair.as_mut_array().reverse();
    let mapped: FixedVec<u16, 2> = pair.mapped(u16::from);
    assert_eq!(mapped.into_array(), [2, 1]);

    let zero: FixedVec<u8, 0> = [].into();
    assert_eq!(zero.into_array(), [0u8; 0]);
}

#[test]
fn full_range_extends_from_borrowed_elements() {
    let items = [vec![2], vec![3]];
    let mut data = NonEmptyVec::new(vec![1]);
    data.extend(&items);
    assert_eq!(&data[1..], &items);
}
