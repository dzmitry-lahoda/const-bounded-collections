# Audit: Gaps, Inconsistencies, and Misses (`278c7bb`)

Audit of `integrate-bounded-vec-api` (`278c7bb`, merging `develop` `db61c2b` and `bounded-vec-api-refactor` `b466eca`) organized across **features**, **modules**, **impls**, **semantics**, and **tests / tooling hygiene**.

---

## 1. Features (`Cargo.toml`, `src/bounded_vec/features.rs`)

### 1.1 Leaked implicit `proptest` Cargo feature
- **Location:** `Cargo.toml:17`, `Cargo.toml:24`
- **Issue:** `arbitrary = ["proptest"]` omits the `dep:` prefix (unlike `dep:serde`, `dep:schemars`, and `dep:borsh`). Because `dep:proptest` is never referenced in `[features]`, Cargo synthesizes an undocumented 8th public feature named `proptest` (`"proptest": ["dep:proptest"]`).
- **Impact:** Enabling `--features proptest` compiles the `proptest` dependency without enabling `#[cfg(feature = "arbitrary")]` (`Arbitrary` is not implemented), and inflates `--feature-powerset` from 72 to 73 combinations.
- **Fix:** Change line 24 to `arbitrary = ["dep:proptest"]`.

### 1.2 `JsonSchema` (`schemars`) emits platform-dependent `usize::MAX` on full-range aliases
- **Location:** `src/bounded_vec/features.rs:233-257` (compare with `BorshSchema` at `src/bounded_vec/features.rs:118-149`)
- **Issue:** `Range<AllowsEmpty, Full>` (`EmptyVec`) and `Range<AtLeast<L>, Full>` (`NonEmptyVec`, `AtLeastVec`) override `Witness::WIRE_BOUNDS` so they can be used with `serde`, `schemars`, `borsh`, and `borsh_schema`. While `BorshSchema` clamps `U` via `U.min(u32::MAX as usize)`, `JsonSchema` formats `schema_name()` as `BoundedVec{T}Min{L}Max{U}` and emits `"maxItems": U` verbatim.
- **Impact:**
  - Generated JSON schemas for `EmptyVec`, `NonEmptyVec`, and `AtLeastVec` depend on target pointer width (`18446744073709551615` on 64-bit vs `4294967295` on 32-bit).
  - On 64-bit targets, `18446744073709551615` (`u64::MAX`) exceeds IEEE-754 `MAX_SAFE_INTEGER` (`2^53 - 1`), losing precision in standard JS/JSON validators, whereas unbounded-above arrays (`Vec<T>`) normally omit `maxItems` (and `minItems` when `L == 0`).

### 1.3 Misleading `kitness` compile-time diagnostic under `serde` without `schemars`
- **Location:** `Cargo.toml:22`, `src/bounded_vec.rs:150-151`, `src/bounded_vec/features.rs:208, 221`
- **Issue:** `serde = ["dep:serde", "kitness/json"]` checks `W::WIRE_BOUNDS` (`kitness::usize::assert_fits_u32::<U>()`) during `Serialize` and `Deserialize` even when `schemars` is disabled. On failure, `kitness` panics with ``"`schemars` encodes `maxLength` as u32, so `MAX` must be less than or equal to `u32::MAX`"`` (referencing `schemars` when only `serde` is enabled, and `maxLength` instead of array `maxItems`).

### 1.4 Unpublishable `git` dependency on `kitness`
- **Location:** `Cargo.toml:19`
- **Issue:** `kitness` is specified purely as `{ git = "https://github.com/dzmitry-lahoda/kitness", rev = "46d0ade..." }` without a crates.io `version`.
- **Impact:** Blocks `cargo publish` / `cargo release` until `kitness` is published and versioned.

---

## 2. Modules (`src/bounded_vec.rs`, `src/bounded_vec/*`)

### 2.1 Dead `FixedSmall` struct in `witnesses`
- **Location:** `src/bounded_vec/witnesses.rs:40-42`
- **Issue:** `pub struct FixedSmall<const C: u8>(());` has a private field, no constructor function, no `proof::Witness` implementation, and zero references anywhere in the crate (stale remnant from `origin/develop` that was removed on `bounded-vec-api-refactor` but survived on `develop`).
- **Fix:** Remove `FixedSmall` (or wire it to a `Witness` impl and constructor if planned).

### 2.2 Broken top-level `witnesses::OneOrMore` re-export
- **Location:** `src/bounded_vec/witnesses.rs:12`
- **Issue:** `pub use kitness::usize::{Fixed, OneOrMore, fixed};` re-exports `kitness::usize::OneOrMore` (= `kitness::usize::NonEmpty<1, { usize::MAX }>`) directly under `const_bounded_collections::witnesses::OneOrMore`. Unlike `Fixed<N>` (which implements `proof::Witness<N, N>` at line 72) and `witnesses::NonEmpty` / `witnesses::Empty` (which are `Range<...>` aliases), `kitness::usize::NonEmpty` **does not implement `proof::Witness`**.
- **Impact:** `BoundedVec<T, 1, { usize::MAX }, witnesses::OneOrMore>` cannot be constructed and exposes none of the nonempty/growth methods (`NonEmptyVec` actually uses `Range<AtLeast<1>, Full>`). Raw `kitness` types are already exposed under `witnesses::bounds`.
- **Fix:** Either redefine `pub type OneOrMore = Range<AtLeast<1>, Full>;` (matching `NonEmptyVec`) or drop `OneOrMore` from line 12 so it lives only under `witnesses::bounds::OneOrMore`.

### 2.3 Missing `witnesses` aliases for full-range policies
- **Location:** `src/bounded_vec/witnesses.rs:34-39`
- **Issue:** `witnesses` provides `NonEmpty<L, U>` (`Range<AtLeast<L>, Limited<U>>`) and `Empty<U>` (`Range<AllowsEmpty, Limited<U>>`), plus `Fixed<N>`, but provides no named aliases in `witnesses` for the full-range witnesses `Range<AtLeast<L>, Full>` (used by `AtLeastVec` / `NonEmptyVec`) and `Range<AllowsEmpty, Full>` (used by `EmptyVec`).

### 2.4 Misplaced methods across internal submodules
- **Locations:**
  - `src/bounded_vec/slice_ops.rs:228-267`: `reserve`, `reserve_exact`, `try_reserve`, `try_reserve_exact`, and `shrink_to_fit` are `Vec` allocation capacity operations (not slice operations), while `capacity()` lives in `src/bounded_vec.rs:338` and `with_capacity()` lives in `src/bounded_vec/growth.rs:29, 53`.
  - Constructors are split across three modules: `from_vec*`, `Empty::new`, `Empty::new_in`, `Default`, `From<[T; L]>`, `TryFrom<Vec>` in `src/bounded_vec.rs:204-305`; `Empty::with_capacity`, `AtLeast<1>::new`, `AtLeast<1>::with_capacity`, `from_head_tail` in `src/bounded_vec/growth.rs:19-83`; and `opt_empty_vec` in `src/bounded_vec/transform.rs:120`.
  - Conversions are split across `src/bounded_vec.rs` (`to_vec`, `into_vec`, `take_vec`, `OptBoundedVecToVec`), `src/bounded_vec/access.rs:198` (`FixedVec::into_array`), and `src/bounded_vec/transform.rs` (`widen`, `try_narrow`, `try_fixed`, `into_empty_allowed`, `try_non_empty`).

### 2.5 Unexplained public-in-private `CanDedup` trait bound in rustdoc
- **Location:** `src/bounded_vec/shrink.rs:5-13`
- **Issue:** `pub trait CanDedup {}` sits directly inside private `mod shrink` (unlike `Witness`, which is isolated in `mod proof` with an explicit sealing comment at `src/bounded_vec.rs:142-145`). Rustdoc renders `impl<..., Lower: CanDedup, ...>` on `dedup`, `dedup_by`, and `dedup_by_key` with an unlinked `CanDedup` trait that external generic code cannot name.

---

## 3. Impls (Trait & Inherent Implementations)

### 3.1 `FixedVec` gaps (`shrink_to_fit`, `Default`, transformations)
- **Locations:** `src/bounded_vec/slice_ops.rs:228-266`, `src/bounded_vec.rs:268-279`, `src/bounded_vec/transform.rs:54-96`
- **Issues:**
  - `FixedVec<T, N, A>` exposes `capacity()` and can wrap an over-allocated `Vec` via `from_vec`, `TryFrom`, or `try_fixed` ("Keeps the allocation and disables resizing"), yet `shrink_to_fit(&mut self)` is gated on `Range<Lower, Upper>`, preventing `FixedVec` from releasing spare capacity.
  - `FixedVec<T, 0, A>` does not implement `Default` (`Default` is only implemented for `Range<AllowsEmpty, Upper>`).
  - `FixedVec<T, N, A>` lacks `into_empty_allowed`, `filtered`, and `filter_mapped` (which require `Range<Lower, Upper>`, though `EmptyBoundedVec<T, N, A>` is a natural target for `FixedVec`).

### 3.2 `widen` and `try_narrow` hardcode `NonEmptyBoundedVec` output
- **Location:** `src/bounded_vec/transform.rs:13-42`
- **Issues:**
  - Both return `NonEmptyBoundedVec<T, MIN, MAX, A>` (`Range<AtLeast<MIN>, Limited<MAX>>` with `MIN > 0`).
  - `EmptyBoundedVec<T, U1, A>` cannot `widen` infallibly to `EmptyBoundedVec<T, U2, A>` (`U1 <= U2`) or `EmptyVec<T, A>`, nor `try_narrow` to `EmptyBoundedVec<T, U2, A>`.
  - `BoundedVec<T, L, U, ..., A>` cannot `widen` to `AtLeastVec<T, MIN, A>` / `NonEmptyVec<T, A>` (`Full` growth policy).
  - Calling `.widen::<MIN, { usize::MAX }>()` on an `AtLeastVec<T, L, A>` compiles, **but silently degrades its upper policy from `Full` to `Limited<{ usize::MAX }>`**, changing `.push(...)` from infallible `()` to `Result<(), PushError<T>>` and causing `serde`/`borsh` `WIRE_BOUNDS` to fail at compile time on 64-bit targets.

### 3.3 Missing `swap_remove` counterparts on `AtLeast<L>`
- **Location:** `src/bounded_vec/shrink.rs:153-392`
- **Issue:** On `BoundedVec<T, L, U, Range<AtLeast<L>, Upper>, A>`, `pop`, `remove`, `truncate`, and `retain` all have `try_*` methods (`try_pop`, `try_remove`, `try_truncate`, `try_retain`) and `#[cfg(feature = "panic")] *_or_panic` methods (`pop_or_panic`, `remove_or_panic`, `truncate_or_panic`, `retain_or_panic`), whereas `swap_remove` has neither `try_swap_remove` nor `swap_remove_or_panic`.

### 3.4 Custom `Allocator` constructor & helper parity
- **Locations:** `src/bounded_vec/growth.rs:19-60`, `src/bounded_vec.rs:494-509`
- **Issues:**
  - `EmptyBoundedVec` provides `new()` (`Global`), `new_in(allocator)` (`A`), and `with_capacity(capacity)` (`Global`), and `AtLeast<1>` provides `new(first)` (`Global`) and `with_capacity(capacity, first)` (`Global`), with no `with_capacity_in` or `new_in(first, allocator)` helpers (requiring callers to build a `Vec<T, A>` first).
  - `OptBoundedVecToVec<T, A>` is implemented only for `Option<BoundedVec<T, L, U, Range<AtLeast<L>, Upper>, A>>` rather than all witnesses `W` (excluding `Option<FixedVec<T, N, A>>` and `Option<EmptyBoundedVec<T, U, A>>`).

### 3.5 Restricted `PartialEq` implementations
- **Location:** `src/bounded_vec.rs:78-87`
- **Issue:** `PartialEq` is implemented only against identical `Self` (`BoundedVec<T, L, U, W, A>`), with no `PartialEq<[U]>`, `PartialEq<&[U]>`, `PartialEq<[U; N]>`, `PartialEq<Vec<U, A2>>`, or cross-bound/cross-allocator `BoundedVec` comparisons that `alloc::vec::Vec` supports.

---

## 4. Semantics

### 4.1 Missing `const` on pure bound-inspection getters
- **Locations:** `src/bounded_vec/growth.rs:164-171`, `src/bounded_vec/shrink.rs:144-151`
- **Issue:** Core length and endpoint queries (`len`, `capacity`, `is_empty`, `non_zero_len`, `first*`, `last*`, `split_*`, `get*`, `as_slice*`, `as_array*`) are all `pub const fn`, but four pure arithmetic/comparison getters over `self.len()` are non-`const`:
  - `pub fn is_full(&self) -> bool` (`self.len() == U`)
  - `pub fn remaining_capacity(&self) -> usize` (`U - self.len()`)
  - `pub fn removable_len(&self) -> usize` (`self.len() - L`)
  - `pub fn is_at_lower_bound(&self) -> bool` (`self.len() == L`)
- **Fix:** Mark all four `pub const fn` and include them in `tests/const_api.rs`.

### 4.2 `insert` vs `try_insert` / `remove` out-of-bounds index asymmetry
- **Locations:** `src/bounded_vec/growth.rs:121-127, 187-193`, `src/bounded_vec/shrink.rs:169-200`
- **Issue:**
  - On `Limited<U>`, `insert(index, item)` returns `Err(InsertError::InvalidIndex(item))` without panicking when `index > self.len()`, whereas `try_insert(index, item)` panics when `index > self.len()` (if `self.len() < U`). Although documented (`README.md:54-57`), having the `try_*` method panic on invalid indices while `insert` returns `Result` is easy to misread.
  - Conversely, on `AtLeast<L>`, both `remove(index)` and `try_remove(index)` panic on `index >= self.len()` even when `self.len() == L`.

### 4.3 `truncate` vs `try_truncate` / `truncate_or_panic` parameter asymmetry
- **Location:** `src/bounded_vec/shrink.rs:208, 220, 370`
- **Issue:** On `Range<AtLeast<L>, Upper>`, `truncate(&mut self, len: usize)` accepts `usize`, whereas `try_truncate(&mut self, len: NonZeroUsize)` and `truncate_or_panic(&mut self, len: NonZeroUsize)` require `NonZeroUsize`.

---

## 5. Test Coverage, CI, and Repository Metadata

### 5.1 Untested public functions and trait methods
- **Locations:** `src/tests*`, `tests/*`
- **Misses:** The following public items have zero direct calls across unit and integration tests:
  1. `BoundedVec::opt_empty_vec` (`src/bounded_vec/transform.rs:120`) and `OptBoundedVecToVec::to_vec` (`src/bounded_vec.rs:500`)
  2. `witnesses::non_empty` and `witnesses::empty` (`src/bounded_vec/witnesses.rs:77, 82`)
  3. `BoundedVec::into_empty_allowed` directly (`src/bounded_vec/transform.rs:60`; only hit indirectly via `drain` / `filtered`)
  4. `BoundedVec::binary_search_by` and `BoundedVec::binary_search_by_key` (`src/bounded_vec/slice_ops.rs:110, 122`)
  5. `BoundedVec::dedup_by` and `BoundedVec::dedup_by_key` (`src/bounded_vec/shrink.rs:41, 51`)
  6. `BoundedVec::reserve_exact`, `BoundedVec::try_reserve`, and `BoundedVec::try_reserve_exact` (`src/bounded_vec/slice_ops.rs:249-261`)
  7. `schemars` (`JsonSchema`) and `borsh_schema` (`BorshSchema`) on `EmptyVec`, `NonEmptyVec`, `AtLeastVec`, and `FixedVec` (would have surfaced §1.2 immediately)

### 5.2 `flake.nix` clippy check skips test targets and `-D warnings`
- **Location:** `flake.nix:55`
- **Issue:** `cargo hack clippy --each-feature` checks only the library target without `--all-targets` or `-- -D warnings`, so clippy lints in `src/tests/**` and `tests/*.rs` are not enforced by `nix run .#check`.

### 5.3 Outdated GitHub Actions workflow vs Rust 1.100 / feature matrix
- **Location:** `.github/workflows/`
- **Issues:**
  - Uses deprecated `actions/checkout@v2` and unmaintained `actions-rs/*` actions.
  - Does not run `cargo hack` (`--feature-powerset` / `--each-feature`), so intermediate feature combinations (`borsh` without `borsh_schema`, `serde` without `schemars`, `panic` alone, `nondeterministic` alone) are untested in GitHub CI.
  - `doc-links` runs `cargo doc --document-private-items` without `--all-features`, skipping rustdoc intra-doc link checks in `src/bounded_vec/features.rs`.

### 5.4 Inconsistent repository URLs across project metadata
- **Locations:** `Cargo.toml:8`, `CHANGELOG.md:66-74`, `release.toml:9`, `CONTRIBUTING.md:1`
- **Issues:**
  - `Cargo.toml:8` changed `repository` to `https://github.com/dzmitry-lahoda/const-bounded-collections` in merge commit `278c7bb`, whereas both parent branches (`db61c2b` and `b466eca`) and `origin` point to `https://github.com/n1xyz/const-bounded-collections`.
  - `CHANGELOG.md:66-74` and `release.toml:9` still point compare/release URLs to `https://github.com/ergoplatform/bounded-vec`, and `CONTRIBUTING.md:1` still says `# Contributing to bounded-vec`.
