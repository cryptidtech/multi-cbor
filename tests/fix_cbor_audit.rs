//! Failing-first security-behavior probes for the security-audit fixes
//! (MC-01 through MC-06 and MC-09 in the coding phase, plan 0005 phase 2).
//!
//! Every test asserts the SECURE behavior introduced by the fixes. On the
//! unmodified 0.2.0 base most of these probes FAIL (or panic), which is the
//! recorded evidence that the audited behaviors existed. Probes that already
//! pass on the base are guards against regressions in unrelated code paths
//! and are marked as such.
//!
//! MC-07 (SECURITY.md), MC-08 (dead `src/cid.rs`), and the CI and fuzz items
//! are inspected outside this test file.

#![allow(clippy::uninlined_format_args)]

#[cfg(feature = "std")]
mod probes {
    use multi_cbor::config::DeserializerConfig;
    use multi_cbor::de::Deserializer;
    use multi_cbor::value::Value;
    use multi_cbor::{from_reader, from_slice, to_vec};
    use serde::de;
    use std::cmp::Ordering;
    use std::io::Cursor;
    use std::time::Instant;

    fn expect_syntax_err<T: std::fmt::Debug>(result: multi_cbor::error::Result<T>) {
        let err = result.expect_err("probe expected the insecure input to be rejected");
        assert!(
            err.is_syntax(),
            "probe expected a syntax error, got: {err}"
        );
    }

    /// MC-01: the deserializer must reject a major-2 string whose declared
    /// length exceeds the default `max_bytes_len` (8 MiB), instead of letting
    /// `from_reader` drain 16 MiB of attacker-chosen data into memory.
    #[test]
    fn mc01_reader_drains_declared_length() {
        let len: usize = 16 * 1024 * 1024;
        let mut data = vec![0x5a];
        data.extend_from_slice(&(len as u32).to_be_bytes());
        data.resize(data.len() + len, 0x41);
        let result: multi_cbor::error::Result<Value> = from_reader(Cursor::new(data));
        expect_syntax_err(result);
    }

    /// MC-01: a definite slice-backed string over the default `max_bytes_len`
    /// must be rejected before its buffer is read.
    #[test]
    fn mc01_slice_string_over_default_byte_limit() {
        let len: usize = 12 * 1024 * 1024;
        let mut data = vec![0x7a];
        data.extend_from_slice(&(len as u32).to_be_bytes());
        data.resize(data.len() + len, b'a');
        let result: multi_cbor::error::Result<Value> = from_slice(&data);
        expect_syntax_err(result);
    }

    /// MC-02: the default configuration must reject integer heads that use
    /// more bytes than the value requires ([0x18, 0x01] encodes the value 1).
    #[test]
    fn mc02_overlong_u8_head() {
        let result: multi_cbor::error::Result<Value> = from_slice(&[0x18, 0x01]);
        expect_syntax_err(result);
    }

    /// MC-02: an overlong length head on a text string (23 encoded in a
    /// one-byte extra byte) must be rejected.
    #[test]
    fn mc02_overlong_str_head() {
        let mut data = vec![0x58, 0x17];
        data.resize(data.len() + 23, b'a');
        let result: multi_cbor::error::Result<Value> = from_slice(&data);
        expect_syntax_err(result);
    }

    /// MC-02: indefinite-length items must be rejected by the default
    /// (canonical) configuration.
    #[test]
    fn mc02_indefinite_array_forbidden() {
        let result: multi_cbor::error::Result<Value> = from_slice(&[0x9f, 0x01, 0xff]);
        expect_syntax_err(result);
    }

    /// MC-02 (regression guard, passes on the base): canonical heads stay
    /// accepted, including minimal two-byte heads.
    #[test]
    fn mc02_canonical_heads_still_accepted() {
        let u8_over_23: multi_cbor::error::Result<Value> = from_slice(&[0x18, 0x19]);
        assert!(matches!(u8_over_23, Ok(Value::Integer(25))));
        let u16_over_255: multi_cbor::error::Result<Value> = from_slice(&[0x19, 0x01, 0x00]);
        assert!(matches!(u16_over_255, Ok(Value::Integer(256))));
    }

    /// MC-02 (regression guard, passes on the base): the minimal multi-byte
    /// tag head stays accepted. Requires the `tags` feature (the `Value`
    /// target only preserves tag information with `tags` enabled).
    #[cfg(feature = "tags")]
    #[test]
    fn mc02_canonical_tag_still_accepted() {
        let tag_24: multi_cbor::error::Result<Value> = from_slice(&[0xd8, 0x18, 0x01]);
        match tag_24 {
            Ok(value) => assert_eq!(value, Value::Tag(24, Box::new(Value::Integer(1)))),
            Err(err) => panic!("canonical tag(24) must stay accepted: {err}"),
        }
    }

    /// MC-02: the shortest-float rule. 1.5 needs a half-precision head
    /// (0xf9), so [0xfa, ...] must be rejected by the default configuration.
    #[allow(clippy::float_cmp)]
    #[test]
    fn mc02_non_shortest_f32() {
        let result: multi_cbor::error::Result<Value> =
            from_slice(&[0xfa, 0x3f, 0xc0, 0x00, 0x00]);
        expect_syntax_err(result);
    }

    /// MC-02: 100000.0 fits f32 exactly, so a double-precision head (0xfb)
    /// must be rejected.
    #[allow(clippy::float_cmp)]
    #[test]
    fn mc02_non_shortest_f64() {
        let result: multi_cbor::error::Result<Value> =
            from_slice(&[0xfb, 0x40, 0xf8, 0x6a, 0x00, 0x00, 0x00, 0x00, 0x00]);
        expect_syntax_err(result);
    }

    /// MC-02: NaN must be encoded as the single canonical half-precision NaN
    /// (0xf9 7e00); a single-precision NaN head must be rejected.
    #[test]
    fn mc02_non_shortest_nan() {
        let result: multi_cbor::error::Result<Value> =
            from_slice(&[0xfa, 0x7f, 0xc0, 0x00, 0x00]);
        expect_syntax_err(result);
    }

    /// MC-02: duplicate map keys must be rejected when deserializing a
    /// `Value` instead of silently overwriting the first entry.
    #[test]
    fn mc02_duplicate_map_key_value() {
        let result: multi_cbor::error::Result<Value> = from_slice(&[0xa2, 0x01, 0x02, 0x01, 0x03]);
        let err = result.expect_err("probe expected duplicate map keys to be rejected");
        assert!(
            err.to_string().contains("duplicate map key"),
            "expected a duplicate-key error, got: {err}"
        );
    }

    /// MC-02: map keys in non-canonical (non-ascending) order must be
    /// rejected when deserializing a `Value`.
    #[test]
    fn mc02_unsorted_map_key_value() {
        let result: multi_cbor::error::Result<Value> = from_slice(&[0xa2, 0x02, 0x01, 0x01, 0x02]);
        let err = result.expect_err("probe expected unsorted map keys to be rejected");
        assert!(
            err.to_string().contains("unsorted map key"),
            "expected an unsorted-key error, got: {err}"
        );
    }

    /// MC-02: an overlong tag number head (tag 5 encoded in two bytes) must
    /// be rejected.
    #[test]
    fn mc02_non_minimal_tag_head() {
        let result: multi_cbor::error::Result<Value> = from_slice(&[0xd8, 0x05, 0x01]);
        expect_syntax_err(result);
    }

    /// MC-03: `max_recursion_depth(0)` must return an error instead of
    /// underflowing the internal depth counter at the first container.
    /// On the unpatched base this panics with an unsigned subtraction
    /// overflow in `de.rs:recursion_checked`.
    #[test]
    fn mc03_depth_zero_errs_instead_of_panic() {
        let config = DeserializerConfig::default().max_recursion_depth(0);
        let mut de = Deserializer::from_slice(&[0x80]).config(config);
        let result: multi_cbor::error::Result<Value> = de::Deserialize::deserialize(&mut de);
        expect_syntax_err(result);
    }

    /// MC-04: nested arrays each within the per-container limit must still
    /// be rejected once the aggregate element budget (strict: 100_000) is
    /// exhausted. 1000 arrays of 1000 elements = 1,000,000 elements.
    #[test]
    fn mc04_nested_arrays_exhaust_global_budget() {
        let rows: Vec<Vec<u32>> = (0..1000u32)
            .map(|i| (i * 1000..(i + 1) * 1000).collect())
            .collect();
        let data = to_vec(&rows).expect("builder serializes");
        let config = DeserializerConfig::strict();
        let mut de = Deserializer::from_slice(&data).config(config);
        let result: multi_cbor::error::Result<Value> = de::Deserialize::deserialize(&mut de);
        expect_syntax_err(result);
    }

    /// MC-05: while a tagged value is being deserialized, the tag set by an
    /// enclosing tag must still be ambient after a nested tag inside it is
    /// dropped. Wire: `tag(2)([tag(3)(5), 6])`. The sibling newtype records
    /// the ambient tag it sees. Requires the `tags` feature.
    #[cfg(feature = "tags")]
    #[test]
    fn mc05_tagguard_restores_ambient_tag() {
        use std::cell::Cell;
        thread_local! {
            static AMBIENT: Cell<Option<u64>> = const { Cell::new(None) };
        }

        /// A newtype target that records the ambient CBOR tag seen during
        /// its own deserialization.
        #[derive(Debug, PartialEq)]
        struct Sib(u64);

        impl<'de> serde::Deserialize<'de> for Sib {
            fn deserialize<D>(d: D) -> Result<Self, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct SibVisitor;
                impl<'de> de::Visitor<'de> for SibVisitor {
                    type Value = Sib;
                    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        f.write_str("a sibling newtype")
                    }
                    fn visit_newtype_struct<D2>(self, d: D2) -> Result<Self::Value, D2::Error>
                    where
                        D2: serde::Deserializer<'de>,
                    {
                        AMBIENT.with(|c| c.set(multi_cbor::tags::current_cbor_tag()));
                        Ok(Sib(de::Deserialize::deserialize(d)?))
                    }
                }
                d.deserialize_newtype_struct("sib", SibVisitor)
            }
        }

        /// A 2-element sequence target: one `Value`, one `Sib`.
        struct Pair(Value, Sib);

        impl<'de> serde::Deserialize<'de> for Pair {
            fn deserialize<D>(d: D) -> Result<Self, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct PairVisitor;
                impl<'de> de::Visitor<'de> for PairVisitor {
                    type Value = Pair;
                    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        f.write_str("a pair of a value and a sibling newtype")
                    }
                    fn visit_newtype_struct<D2>(self, d: D2) -> Result<Self::Value, D2::Error>
                    where
                        D2: serde::Deserializer<'de>,
                    {
                        // The tag's payload (the array) is what follows.
                        struct Inner;
                        impl<'de> de::Visitor<'de> for Inner {
                            type Value = Pair;
                            fn expecting(
                                &self,
                                f: &mut std::fmt::Formatter<'_>,
                            ) -> std::fmt::Result {
                                f.write_str("a two-element array")
                            }
                            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
                            where
                                A: de::SeqAccess<'de>,
                            {
                                let first = seq
                                    .next_element::<Value>()?
                                    .ok_or_else(|| de::Error::invalid_length(0, &"two elements"))?;
                                let second = seq
                                    .next_element::<Sib>()?
                                    .ok_or_else(|| de::Error::invalid_length(1, &"two elements"))?;
                                Ok(Pair(first, second))
                            }
                        }
                        d.deserialize_seq(Inner)
                    }
                }
                d.deserialize_any(PairVisitor)
            }
        }

        // tag(2)([tag(3)(5), 6])
        let mut de = Deserializer::from_slice(&[0xc2, 0x82, 0xc3, 0x05, 0x06]);
        let pair: Pair = de::Deserialize::deserialize(&mut de).expect("wire parses");
        de.end().expect("no trailing data");
        AMBIENT.with(|c| {
            assert_eq!(
                c.get(),
                Some(2),
                "the sibling newtype must observe the outer tag(2) as ambient"
            )
        });
        assert_eq!(pair.0, Value::Tag(3, Box::new(Value::Integer(5))));
        assert_eq!(pair.1, Sib(6));

        // Regression guard: the same wire as a `Value` target round-trips.
        let value: Value = from_slice(&[0xc2, 0x82, 0xc3, 0x05, 0x06]).expect("parses");
        assert_eq!(
            value,
            Value::Tag(
                2,
                Box::new(Value::Array(vec![
                    Value::Tag(3, Box::new(Value::Integer(5))),
                    Value::Integer(6)
                ]))
            )
        );
    }

    /// MC-09: comparing two `Value::Tag`s wrapping integers outside the CBOR
    /// serializable range must order by tag number and then content instead
    /// of panicking in the serialization-based fallback.
    #[test]
    fn mc09_tag_ord_never_panics() {
        let a = Value::Tag(2, Box::new(Value::Integer(1i128 << 70)));
        let b = Value::Tag(2, Box::new(Value::Integer(1i128 << 71)));
        assert_eq!(a.cmp(&b), Ordering::Less, "same tag: content decides");
        let c = Value::Tag(9, Box::new(Value::Integer(-5)));
        assert_eq!(a.cmp(&c), Ordering::Less, "tag number decides first");
    }

    /// MC-09: unserializable values keep the total order instead of
    /// panicking in the serialization-based fallback. (On the unpatched base
    /// this already passes by the byte order of the truncated encoding; the
    /// fix is the structural rule, applied without serialization.)
    #[test]
    fn mc09_unserializable_integers_order() {
        let min = Value::Integer(i128::MIN);
        let max = Value::Integer(i128::MAX);
        assert_eq!(min.cmp(&max), Ordering::Greater);
    }

    /// MC-06: the canonical simple-value order ranks false(20) below
    /// true(21) below null(22), so a `Bool` sorts before `Null`.
    #[test]
    fn mc06_bool_sorts_before_null() {
        assert_eq!(Value::Bool(true).cmp(&Value::Null), Ordering::Less);
        assert_eq!(Value::Bool(false).cmp(&Value::Null), Ordering::Less);
    }

    /// MC-06: float ordering is IEEE `total_cmp`, so -0.0 sorts below +0.0
    /// (the byte order of the encoded form ranks them the other way).
    #[allow(clippy::float_cmp)]
    #[test]
    fn mc06_float_negative_zero_sorts_first() {
        let neg0 = Value::Float(-0.0f64);
        let pos0 = Value::Float(0.0f64);
        assert_eq!(neg0.cmp(&pos0), Ordering::Less);
    }

    /// MC-06: negative NaN sorts below positive NaN under `total_cmp`.
    #[test]
    fn mc06_float_nan_ordering() {
        let neg_nan = Value::Float(-f64::NAN);
        let pos_nan = Value::Float(f64::NAN);
        assert_eq!(neg_nan.cmp(&pos_nan), Ordering::Less);
    }

    /// MC-06 (regression guard, passes on the base): integer ordering
    /// follows the magnitude-then-sign rule pinned by the existing
    /// canonical-order tests.
    #[test]
    fn mc06_integer_magnitude_order_guard() {
        let neg25 = Value::Integer(-25);
        let pos24 = Value::Integer(24);
        assert_eq!(neg25.cmp(&pos24), Ordering::Greater);
        assert_eq!(pos24.cmp(&neg25), Ordering::Less);
    }

    /// MC-06: comparing two equal-length four-million-element arrays must
    /// be a structural walk, not a re-serialization of both sides. The
    /// generous 250 ms bound keeps the test stable after the fix (which
    /// compares in a few milliseconds) while failing on the
    /// re-serialization fallback (which needs over a second).
    #[test]
    fn mc06_equal_arrays_compare_structurally() {
        let a: Vec<Value> = vec![Value::Integer(12_345); 4_000_000];
        let b: Vec<Value> = vec![Value::Integer(12_345); 4_000_000];
        let start = Instant::now();
        let ordering = Value::Array(a).cmp(&Value::Array(b));
        let elapsed = start.elapsed();
        assert_eq!(ordering, Ordering::Equal);
        assert!(
            elapsed < std::time::Duration::from_millis(250),
            "structural comparison expected, took {elapsed:?}"
        );
    }

    /// MC-06 (regression guard, passes on the base): length-first array
    /// ordering matches the encoded byte order for these shapes.
    #[test]
    fn mc06_array_and_text_order_guard() {
        let short = Value::Array(vec![Value::Integer(1)]);
        let long = Value::Array(vec![Value::Integer(1), Value::Integer(2)]);
        assert_eq!(short.cmp(&long), Ordering::Less);
        let b = Value::Text("b".to_owned());
        let aa = Value::Text("aa".to_owned());
        assert_eq!(b.cmp(&aa), Ordering::Less, "shorter text sorts first");
        assert_eq!(aa.cmp(&b), Ordering::Greater);
    }
}

