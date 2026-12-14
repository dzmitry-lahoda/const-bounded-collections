# const-bounded-collections

`BoundedVec` wraps a Rust `Vec` with inclusive length bounds. The crate requires
Rust 1.100 or newer and supports `#![no_std]` with `alloc`.

| Type | Length | Adding elements | Removing elements |
| --- | --- | --- | --- |
| `EmptyBoundedVec<T, U>` | `0..=U` | Returns `Result` | Like `Vec` |
| `BoundedVec<T, L, U>` | `L..=U`, positive `L` | Returns `Result` | Checks `L` |
| `EmptyVec<T>` | `0..=usize::MAX` | Like `Vec` | Like `Vec` |
| `NonEmptyVec<T>` | `1..=usize::MAX` | Like `Vec` | Keeps at least one |
| `AtLeastVec<T, L>` | `L..=usize::MAX`, positive `L` | Like `Vec` | Checks `L` |
| `FixedVec<T, N>` | Exactly `N` | Unavailable | Unavailable |

An explicit upper bound is always checked, even when `U` is `usize::MAX`.
Use the full-range aliases for standard `Vec` growth, which panics on
capacity overflow. Serialization features do not change these policies.

## Choosing a minimum length

Nonempty vectors return references directly from `first` and `last`.
Possibly empty vectors return `Option` and also provide `is_empty` and `clear`.
All vectors offer `as_mut_slice()` for operations such as sorting, reversing
and swapping elements without changing the length. The range witnesses use
[kitness](https://github.com/dzmitry-lahoda/kitness) to validate positive
bounds at compile time. `FixedVec` uses the same `Vec` storage as the other types.

```rust
use const_bounded_collections::{BoundedVec, EmptyBoundedVec, PushError};

let mut items: BoundedVec<u8, 2, 3> = [1, 2].into();
items.push(3).unwrap();
assert_eq!(items.push(4), Err(PushError(4)));
assert_eq!(*items.first(), 1);

// Keep the original minimum. Rejection leaves the contents untouched.
assert!(items.try_drain(..).is_err());
assert_eq!(items.as_slice(), &[1, 2, 3]);

// Give up the minimum. Both results can now be empty.
let (rest, taken): (EmptyBoundedVec<_, 3>, _) = items.drain(..);
assert_eq!(rest.first(), None);
assert_eq!(taken.as_slice(), &[1, 2, 3]);
```

For nonempty input, `drain` consumes the vector and returns `(remaining, removed)`.
Both outputs retain the original upper bound. To keep the minimum in place,
use `try_drain` to reject an excessive removal or `drain_clamped` to shorten
the range at the end. For possibly empty input, `drain` borrows the vector
and returns the standard `Vec` drain iterator.

## Changing bounds

Give `widen` or `try_narrow` a destination type to select the new bounds and
growth policy. Both reuse the allocation. Widening requires the destination
range to contain the source range. Narrowing checks the opposite relationship
at compile time and the actual length at runtime.

```rust
use const_bounded_collections::{BoundedVec, EmptyBoundedVec, NonEmptyVec};

let pair: BoundedVec<u8, 2, 4> = [1, 2].into();
let mut items: NonEmptyVec<_> = pair.widen();
items.push(3);
let limited: EmptyBoundedVec<_, 3> = items.into_empty_allowed().try_narrow().unwrap();
assert_eq!(limited, [1, 2, 3]);
```

`FixedVec<T, N>` supports `shrink_to_fit`. Its `into_empty_allowed`, `filtered`
and `filter_mapped` methods return resizable vectors with a checked maximum of
`N`. The zero-length case implements `Default` when the allocator does.

## Checked growth and removal

`try_push` and `try_insert` return the rejected value and an error if the
vector is full or allocation fails. `try_insert`, `try_remove` and
`try_swap_remove` check the index first and return an error without mutation
if it is invalid. `try_drain` rejects invalid ranges the same way. All
truncation methods accept `usize`, including zero.

`try_extend` rejects oversized iterators before reading an item
when the size hint proves they cannot fit. Otherwise it restores the original
contents on a bounds error. Capacity can increase in the process.

Bounds errors report the number of missing or excess items in
`got_smaller_by` or `got_larger_by`. If an iterator's size is unknown,
`try_extend` stops at the first excess item.

`dedup` and its variants are available when the minimum is zero or one.
Nonempty vectors also support `try_dedup`, which checks a clone before
replacing the contents. Use `deduplicated` to consume the vector and keep
a minimum of one without cloning.

## Panic safety

The API docs mark operations that can unwind as **Panic-unsafe** under
**Panics**. A bounds error leaves the original contents intact. A panic can
leave partial changes, such as items already appended by a panicking iterator.
The length stays within the declared bounds in either case. All methods are
safe Rust.

## Allocators

Bounded vectors use `Global` by default. For a minimum of zero or one, pass the
allocator last to `new_in` or `with_capacity_in`. For any supported bounds, pass
a `Vec<T, A>` to `from_vec` or `try_into` to keep the original allocation.

```rust
use const_bounded_collections::NonEmptyBoundedVec;
use std::alloc::System;

let mut items = Vec::new_in(System);
items.extend([1u8, 2]);
let data: NonEmptyBoundedVec<u8, 2, 4, System> = items.try_into().unwrap();
let doubled: Vec<u8, System> = data.mapped(|x| x * 2).into_vec();
assert_eq!(doubled, [2, 4]);
```

`from_vec_preserving_input` returns the original vector and the error on
rejection. It works in const contexts, as do length, endpoint and slice
accessors. `into_vec` recovers the allocation for any allocator. With
`Global`, `to_vec` also works in const contexts, and possibly empty vectors
can transfer the allocation in place with `take_vec`.

Mapping, enumeration and nonempty draining require a cloneable allocator.
The standard borrowing `drain` iterator requires `Global` on Rust 1.100.

## Crate features

No features are enabled by default.

| Feature | Effect |
| --- | --- |
| `serde` | Adds Serde serialization and deserialization. |
| `schemars` | Enables `serde` and generates JSON schemas with item count bounds. |
| `borsh` | Adds binary encoding and decoding with a one-, two- or four-byte length prefix. |
| `borsh_schema` | Enables `borsh` and adds schema generation. |
| `proptest` | Implements `proptest::arbitrary::Arbitrary` for property testing. |
| `arbitrary` | Implements `arbitrary::Arbitrary<'a>` for generation from input bytes. |
| `panic` | Adds explicit `*_or_panic` mutations and panicking slice operations such as `swap` and `split_at`. |
| `nondeterministic` | Adds `sort_unstable*` methods that may reorder items with equal keys. |

Enabling `panic` keeps bounded `push`, `insert` and `extend` fallible. No
feature exposes a mutable reference to the underlying `Vec`. Stable sorts
are always available, as are slice operations through `as_mut_slice()`.

Enable `proptest` and `arbitrary` independently or together. Both generate
vectors with the `Global` allocator. The `arbitrary` implementation requires
at least `L` input bytes for a vector with minimum length `L`.

Serde and Borsh can serialize vectors with any allocator. Deserialization
uses `Global`. Serde accepts bounds across the full `usize` range. Borsh
and JSON schema generation check at compile time that explicit bounds fit
in `u32`. Full-range types omit `maxItems` from JSON schemas. Borsh rejects
actual lengths above `u32::MAX` and zero-sized elements.

## Development

Run `nix run .#check` for the feature matrix, release panic checks and
formatting. See the [changelog](CHANGELOG.md) and [contributing guide](CONTRIBUTING.md).

This crate builds on [bounded-vec](https://github.com/ergoplatform/bounded-vec)
and draws inspiration from [vec1](https://github.com/rustonaut/vec1).
