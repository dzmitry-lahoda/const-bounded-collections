extern crate std;

use alloc::vec;
use alloc::vec::Vec;
use std::alloc::System;

use super::*;

#[test]
fn borrowed_allocator_survives_mapping_and_conversion() {
    let allocator = System;
    let mut items = Vec::new_in(&allocator);
    items.extend([1u8, 2]);
    let ptr = items.as_ptr();
    let mut data: NonEmptyBoundedVec<_, 2, 4, &System> = items.try_into().unwrap();
    assert_eq!(data.as_vec().as_ptr(), ptr);
    data.push(3).unwrap();
    for item in &mut data {
        *item *= 2;
    }
    assert_eq!(data, data.clone());
    assert_eq!(data.iter().sum::<u8>(), 12);

    let mapped = data.mapped_ref(|&x| u16::from(x));
    let mapped = mapped.try_mapped_ref(|&x| u8::try_from(x)).unwrap();
    let mapped = mapped.mapped(u16::from).try_mapped(u8::try_from).unwrap();
    assert_eq!(mapped, data);
    let items: Vec<_, &System> = mapped.enumerated().into();
    assert_eq!(items, [(0, 2), (1, 4), (2, 6)]);
    assert_eq!(data.into_iter().collect::<Vec<_>>(), [2, 4, 6]);
}

#[test]
fn custom_allocator_respects_bounds() {
    let mut data = EmptyBoundedVec::<u8, 1, System>::default();
    assert!(data.is_empty());
    data.push(1).unwrap();
    let mut items: Vec<_, System> = data.into_vec();
    assert!(NonEmptyBoundedVec::<_, 2, 3, System>::from_vec(items.clone()).is_err());
    items.push(2);
    assert!(EmptyBoundedVec::<_, 1, System>::from_vec(items).is_err());

    fn assert_traits<T: Ord + core::hash::Hash>() {}
    assert_traits::<NonEmptyVec<u8>>();
    assert_traits::<NonEmptyVec<u8, System>>();
}

#[cfg(feature = "borsh")]
#[test]
fn allocator_does_not_change_encoding() {
    let data: NonEmptyBoundedVec<u8, 2, 8, System> = [1, 2].into();
    assert_eq!(borsh::to_vec(&data).unwrap(), [2, 1, 2]);
}

#[cfg(feature = "serde")]
#[test]
fn serialize_with_custom_allocator() {
    let data: NonEmptyBoundedVec<u8, 2, 8, System> = [1, 2].into();
    assert_eq!(serde_json::to_string(&data).unwrap(), "[1,2]");
}

#[cfg(any(feature = "borsh", feature = "serde", feature = "arbitrary"))]
mod features;
mod policies;
