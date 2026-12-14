#[cfg(feature = "borsh")]
mod borsh_impl {
    use super::super::{Allocator, BoundedVec, Witness, check_len};
    #[cfg(feature = "borsh_schema")]
    use alloc::collections::BTreeMap;
    use alloc::vec::Vec;
    #[cfg(feature = "borsh_schema")]
    use borsh::BorshSchema;
    use borsh::io::{self, Error, ErrorKind, Read, Write};
    #[cfg(feature = "borsh_schema")]
    use borsh::schema::{Declaration, Definition, add_definition};
    use borsh::{BorshDeserialize, BorshSerialize};

    // Only the length prefix differs from a Borsh Vec. Keep the same width
    // for every value of a type, independent of its current length.
    fn length_width(upper: usize) -> u8 {
        if upper <= usize::from(u8::MAX) {
            1
        } else if upper <= usize::from(u16::MAX) {
            2
        } else {
            4
        }
    }

    /// Explicit bounds must fit the Borsh length prefix.
    #[cfg_attr(
        target_pointer_width = "64",
        doc = r#"
```compile_fail,E0080
use const_bounded_collections::EmptyBoundedVec;
let items = EmptyBoundedVec::<u8, { usize::MAX }>::new();
let _ = borsh::to_vec(&items);
```
"#
    )]
    impl<T: BorshSerialize, const L: usize, const U: usize, W: Witness<L, U>, A: Allocator>
        BorshSerialize for BoundedVec<T, L, U, W, A>
    {
        /// Returns an I/O error for lengths above `u32::MAX` or zero-sized elements.
        ///
        /// # Panics
        ///
        /// **Panic-unsafe.** If the writer or an element serializer panics,
        /// the writer may contain a partial encoding.
        fn serialize<Writer: Write>(&self, writer: &mut Writer) -> io::Result<()> {
            let () = W::BORSH_BOUNDS;
            if size_of::<T>() == 0 {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    "Zero-sized Borsh element",
                ));
            }
            let len = u32::try_from(self.inner.len())
                .map_err(|_| Error::new(ErrorKind::InvalidData, "Length exceeds u32::MAX"))?;
            writer.write_all(&len.to_le_bytes()[..usize::from(length_width(U))])?;
            if let Some(bytes) = T::u8_slice(self.as_slice()) {
                writer.write_all(bytes)?;
            } else {
                for item in self.as_slice() {
                    item.serialize(writer)?;
                }
            }
            Ok(())
        }
    }

    // Restore the standard u32 prefix so Borsh's Vec decoder handles element
    // checks, cautious allocation and byte reads. no_std Read has no chain().
    struct Prefixed<'a> {
        prefix: &'a [u8],
        // Keep one reader type even when T recursively contains a bounded vector.
        reader: &'a mut dyn Read,
    }

    impl Read for Prefixed<'_> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.prefix.is_empty() {
                self.reader.read(buf)
            } else {
                self.prefix.read(buf)
            }
        }
    }

    impl<T: BorshDeserialize, const L: usize, const U: usize, W: Witness<L, U>> BorshDeserialize
        for BoundedVec<T, L, U, W>
    {
        /// Checks bounds before reading the elements.
        ///
        /// # Panics
        ///
        /// **Panic-unsafe.** A reader, element decoder or capacity overflow
        /// can panic after consuming part of the input.
        fn deserialize_reader<R: Read>(reader: &mut R) -> io::Result<Self> {
            let () = W::BORSH_BOUNDS;
            let mut prefix = [0; 4];
            reader.read_exact(&mut prefix[..usize::from(length_width(U))])?;
            let len = usize::try_from(u32::from_le_bytes(prefix))
                .map_err(|_| Error::new(ErrorKind::InvalidData, "Length exceeds usize::MAX"))?;
            let invalid = |error| Error::new(ErrorKind::InvalidData, alloc::format!("{error}"));
            check_len::<L, U>(len).map_err(invalid)?;
            let items = Vec::<T>::deserialize_reader(&mut Prefixed {
                prefix: &prefix,
                reader,
            })?;
            if items.len() != len {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    "Incorrect Borsh element count",
                ));
            }
            Self::from_vec(items).map_err(invalid)
        }
    }

    #[cfg(feature = "borsh_schema")]
    impl<T: BorshSchema, const L: usize, const U: usize, W: Witness<L, U>, A: Allocator> BorshSchema
        for BoundedVec<T, L, U, W, A>
    {
        /// # Panics
        ///
        /// **Panic-unsafe.** Conflicting declarations or a panic in the element's
        /// schema implementation can leave a partially populated schema.
        fn add_definitions_recursively(definitions: &mut BTreeMap<Declaration, Definition>) {
            let () = W::BORSH_BOUNDS;
            let definition = Definition::Sequence {
                length_width: length_width(U),
                length_range: L as u64..=U.min(u32::MAX as usize) as u64,
                elements: T::declaration(),
            };
            add_definition(Self::declaration(), definition, definitions);
            T::add_definitions_recursively(definitions);
        }

        /// # Panics
        ///
        /// **Panic-unsafe.** Propagates panics from the element's declaration.
        fn declaration() -> Declaration {
            let () = W::BORSH_BOUNDS;
            // Keep the original name for full-range vectors using the same wire format.
            alloc::format!(
                "BoundedVec<{}, {}, {}>",
                T::declaration(),
                L,
                U.min(u32::MAX as usize)
            )
        }
    }
}

#[cfg(feature = "proptest")]
mod proptest_impl {
    use super::super::{BoundedVec, Witness};
    use proptest::collection::{SizeRange, vec};
    use proptest::prelude::{Arbitrary, Strategy, any};
    use proptest::strategy::BoxedStrategy;

    impl<T: Arbitrary, const L: usize, const U: usize, W: Witness<L, U>> Arbitrary
        for BoundedVec<T, L, U, W>
    where
        T::Strategy: 'static,
    {
        type Strategy = BoxedStrategy<Self>;
        type Parameters = ();

        /// # Panics
        ///
        /// **Panic-unsafe.** Panics if `L == usize::MAX` (outside proptest's size range)
        /// or if the element's strategy constructor panics.
        fn arbitrary_with(_args: Self::Parameters) -> Self::Strategy {
            // Avoid requesting enormous allocations for full-range vectors.
            let limit = SizeRange::default().end_excl().saturating_sub(1);
            vec(any::<T>(), L..=U.min(limit.max(L)))
                .prop_map(|inner| Self {
                    inner,
                    witness: W::PROOF,
                })
                .boxed()
        }
    }
}

#[cfg(feature = "arbitrary")]
mod arbitrary_impl {
    use super::super::{BoundedVec, Witness};
    use alloc::vec::Vec;
    use arbitrary::{Arbitrary, Error, Result, Unstructured};

    impl<'a, T: Arbitrary<'a>, const L: usize, const U: usize, W: Witness<L, U>> Arbitrary<'a>
        for BoundedVec<T, L, U, W>
    {
        /// Requires at least `L` input bytes, even for elements that consume no data.
        ///
        /// # Panics
        ///
        /// **Panic-unsafe.** Propagates panics from element generation or capacity overflow.
        fn arbitrary(u: &mut Unstructured<'a>) -> Result<Self> {
            // Bound mandatory work by the input size even when T defaults on exhaustion.
            if L > u.len() {
                return Err(Error::NotEnoughData);
            }
            let mut inner = Vec::new();
            for _ in 0..L {
                inner.push(T::arbitrary(u)?);
            }
            for item in u.arbitrary_iter::<T>()?.take(U - L) {
                inner.push(item?);
            }
            Ok(Self {
                inner,
                witness: W::PROOF,
            })
        }
    }
}

#[cfg(feature = "serde")]
mod serde_impl {
    use super::super::{Allocator, BoundedVec, Witness};
    use alloc::vec::Vec;
    use serde::{Deserialize, Serialize};

    impl<T: Serialize, const L: usize, const U: usize, W: Witness<L, U>, A: Allocator> Serialize
        for BoundedVec<T, L, U, W, A>
    {
        /// # Panics
        ///
        /// **Panic-unsafe.** A serializer or element panic can leave partial output.
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            self.as_slice().serialize(serializer)
        }
    }

    impl<'de, T: Deserialize<'de>, const L: usize, const U: usize, W: Witness<L, U>>
        Deserialize<'de> for BoundedVec<T, L, U, W>
    {
        /// # Panics
        ///
        /// **Panic-unsafe.** A deserializer, element decoder or capacity overflow
        /// can panic after consuming part of the input.
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            Self::from_vec(Vec::deserialize(deserializer)?).map_err(serde::de::Error::custom)
        }
    }
}

#[cfg(feature = "schemars")]
mod schema {
    use super::super::{Allocator, BoundedVec, Witness};
    use alloc::borrow::Cow;
    use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};

    /// Explicit array length bounds must fit in `u32`.
    #[cfg_attr(
        target_pointer_width = "64",
        doc = r#"
```compile_fail,E0080
use const_bounded_collections::EmptyBoundedVec;
let _ = schemars::schema_for!(EmptyBoundedVec<u8, { usize::MAX }>);
```

```compile_fail,E0080
use const_bounded_collections::AtLeastVec;
let _ = schemars::schema_for!(AtLeastVec<u8, { usize::MAX }>);
```
"#
    )]
    impl<T: JsonSchema, const L: usize, const U: usize, W: Witness<L, U>, A: Allocator> JsonSchema
        for BoundedVec<T, L, U, W, A>
    {
        /// # Panics
        ///
        /// **Panic-unsafe.** Propagates panics from the element's schema name.
        fn schema_name() -> Cow<'static, str> {
            let () = W::SCHEMA_BOUNDS;
            if W::HAS_EXPLICIT_MAX {
                alloc::format!("BoundedVec{}Min{}Max{}", T::schema_name(), L, U).into()
            } else {
                alloc::format!("BoundedVec{}Min{}Full", T::schema_name(), L).into()
            }
        }

        /// # Panics
        ///
        /// **Panic-unsafe.** A panic in the element's schema implementation
        /// can leave the generator partially populated.
        fn json_schema(generator: &mut SchemaGenerator) -> Schema {
            let () = W::SCHEMA_BOUNDS;
            let mut schema = json_schema!({
                "type": "array",
                "items": T::json_schema(generator),
                "minItems": L
            });
            if W::HAS_EXPLICIT_MAX {
                schema.insert("maxItems".into(), U.into());
            }
            schema
        }
    }
}
