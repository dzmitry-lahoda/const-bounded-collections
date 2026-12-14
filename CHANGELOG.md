# Change Log
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](http://keepachangelog.com/)
and this project adheres to [Semantic Versioning](http://semver.org/).

<!-- next-header -->
## [Unreleased] - ReleaseDate
- Use the destination type to select bounds and growth in `widen` and `try_narrow`. Explicit generic arguments now include the target witness.
- Support `shrink_to_fit` and filtering on fixed vectors, and `Default` for zero-length fixed vectors.
- Add allocator-aware constructors, optional conversions for every witness and equality across bounds, allocators, vectors, slices and arrays.
- Add `try_swap_remove` and `swap_remove_or_panic`. Checked operations return errors for invalid indices and ranges. All truncation methods now take `usize`.
- Make `is_full`, `remaining_capacity`, `removable_len` and `is_at_lower_bound` const. Omit `maxItems` for full-range JSON schemas.
- Switch from `arbitrary` to `proptest` for Proptest strategies. The `arbitrary` feature now implements `arbitrary::Arbitrary`. Both features can be enabled together.
- Support custom allocators on stable Rust 1.100 and later. Remove `nightly` from your dependency features.
- Bounded growth now returns a `Result`. Full-range vectors retain standard `Vec` growth.
- Remove `AsMut<Vec<…>>`. Use `as_mut_slice()` for length-preserving edits.
- Nonempty `drain` now consumes the vector and returns two possibly empty vectors. Use `try_drain` for checked in-place removal.
- Add `EmptyVec`, `AtLeastVec`, `FixedVec` and conversions that preserve the original allocation.
- Keep full-range types independent of serialization features and check decoded lengths.
- Validate positive bounds with `kitness`. Explicit bounds must fit in `u32` for Borsh and JSON schema generation. Serde accepts the full `usize` range.
- Remove the unused `witnesses::FixedSmall` type.
- Add `witnesses::EmptyFullRange` and `witnesses::NonEmptyFullRange<L>`. The raw `OneOrMore` witness remains available under `witnesses::bounds`.
- Expose `witnesses::CanDedup` as a sealed trait for generic code that deduplicates vectors in place.
- Add const accessors, `from_vec_preserving_input` and const ownership transfers with the global allocator. Use `into_vec` with custom allocators.
- Report length differences in `got_smaller_by` and `got_larger_by`, including when adding lengths would overflow.
- Add checked growth, clamped draining, checked deduplication, slice operations and capacity management.
- Separate `borsh_schema` from `borsh`. Add `panic` for explicit panicking operations and `nondeterministic` for unstable sorts.
 
## [0.7.1] - 2022-08-01
### Added
- fix `Abrbitrary` impl to honor upper(U) and lower(L) bounds;

## [0.7.0] - 2022-07-26


### Added
- `Abrbitrary` impl behind `arbitrary` feature;
- `BoundedVec::opt_empty_vec()` - empty `Vec<T>` to `Option<BoundedVec<T>>`;
- `Option<BoundedVec>::to_vec()` to get `Vec<T>`;

## [0.6.0] - 2022-04-21

### Added
- `NonEmptyVec` type alias;

## [0.5.0] - 2021-10-14

### Added
- `serde` optional feature;

## [0.4.0] - 2021-08-04

### Added
- `AsRef`, `AsMut`, `Hash`, `Ord`, `PartialOrd` impl for BoundedVec;
- `Error` impl for BoundedVecOutOfBounds;

## [0.3.0] - 2021-06-09

### Added 
- `IntoIter` impl for `BoundedVec`;
- `BoundedVec::enumerated` (return new instance with indices included);
- `BoundedVec::split_last` (return last and all the rest of the elements);

## [0.2.0] - 2021-05-11

### Added
- `BoundedVec::try_mapped`,  `BoundedVec::try_mapped_ref`;

## [0.1.0] - 2021-05-10

- initial `BoundedVec` implementation including `mapped()`, `first()`, `last()`, to/from array/`Vec`;

<!-- next-url -->
[Unreleased]: https://github.com/n1xyz/const-bounded-collections/compare/v0.7.1...HEAD
[0.7.1]: https://github.com/n1xyz/const-bounded-collections/compare/v0.7.0...v0.7.1
[0.7.0]: https://github.com/n1xyz/const-bounded-collections/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/n1xyz/const-bounded-collections/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/n1xyz/const-bounded-collections/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/n1xyz/const-bounded-collections/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/n1xyz/const-bounded-collections/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/n1xyz/const-bounded-collections/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/n1xyz/const-bounded-collections/compare/v0.0.0...v0.1.0
