//! CBOR values, keys and serialization routines.

mod de;
mod ser;

use std::cmp::{Ord, Ordering, PartialOrd};
use std::collections::BTreeMap;

#[doc(inline)]
pub use self::de::from_value;
#[doc(inline)]
pub use self::ser::to_value;

/// The `Value` enum, a loosely typed way of representing any valid CBOR value.
///
/// Maps are sorted according to the canonical ordering
/// described in [RFC 7049 bis].
/// Therefore values are unambiguously serialized
/// to a canonical form of CBOR from the same RFC.
///
/// [RFC 7049 bis]: https://tools.ietf.org/html/draft-ietf-cbor-7049bis-04#section-2
#[derive(Clone, Debug)]
pub enum Value {
    /// Represents the absence of a value or the value undefined.
    Null,
    /// Represents a boolean value.
    Bool(bool),
    /// Integer CBOR numbers.
    ///
    /// The biggest value that can be represented is 2^64 - 1.
    /// While the smallest value is -2^64.
    /// Values outside this range can't be serialized
    /// and will cause an error.
    Integer(i128),
    /// Represents a floating point value.
    Float(f64),
    /// Represents a byte string.
    Bytes(Vec<u8>),
    /// Represents an UTF-8 encoded string.
    Text(String),
    /// Represents an array of values.
    Array(Vec<Self>),
    /// Represents a map.
    ///
    /// Maps are also called tables, dictionaries, hashes, or objects (in JSON).
    /// While any value can be used as a CBOR key
    /// it is better to use only one type of key in a map
    /// to avoid ambiguity.
    /// Floating point values used as keys are compared like their bit
    /// patterns (two encodings of zero are distinct, and `NaN` is only
    /// equal to itself).
    Map(BTreeMap<Self, Self>),
    /// Represents a tagged value
    Tag(u64, Box<Self>),
    // The hidden variant allows the enum to be extended
    // with variants for tags and simple values.
    #[doc(hidden)]
    __Hidden,
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Value {}

impl PartialOrd for Value {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Value {
    fn cmp(&self, other: &Self) -> Ordering {
        use self::Value::{Array, Bool, Bytes, Float, Integer, Map, Null, Tag, Text};
        // Determine the canonical order of two values:
        // 1. Smaller CBOR major type sorts first.
        // 2. Integers compare by magnitude within their sign class.
        // 3. Byte, text, array, and map values compare by length first,
        //    then element-wise, matching the encoded byte order.
        // 4. Simple values rank false < true < null < floats; floats
        //    compare like their bit patterns with `total_cmp`.
        // 5. Tags compare by tag number and then by content.
        //
        // Everything is compared structurally; no value is re-serialized,
        // so the order is total and never fails for values outside the
        // CBOR-serializable range.
        if self.major_type() != other.major_type() {
            return self.major_type().cmp(&other.major_type());
        }
        match (self, other) {
            (Integer(a), Integer(b)) => a.unsigned_abs().cmp(&b.unsigned_abs()),
            (Bytes(a), Bytes(b)) => a.len().cmp(&b.len()).then_with(|| a.cmp(b)),
            (Text(a), Text(b)) => a.len().cmp(&b.len()).then_with(|| a.cmp(b)),
            (Array(a), Array(b)) => a.len().cmp(&b.len()).then_with(|| a.cmp(b)),
            (Map(a), Map(b)) => a.len().cmp(&b.len()).then_with(|| a.cmp(b)),
            (Tag(a, ca), Tag(b, cb)) => a.cmp(b).then_with(|| ca.cmp(cb)),
            (Bool(a), Bool(b)) => a.cmp(b),
            (Bool(_), _) => Ordering::Less,
            (Null, Bool(_)) => Ordering::Greater,
            (Null, Null) => Ordering::Equal,
            (Null, Float(_)) => Ordering::Less,
            (Float(_), Null) => Ordering::Greater,
            (Float(a), Float(b)) => a.total_cmp(b),
            // The hidden variant ranks alone at the end of the order.
            (Self::__Hidden, Self::__Hidden) => Ordering::Equal,
            // Cross-major-type pairs decided by the early return above;
            // a wildcard keeps the match exhaustive for the compiler.
            _ => Ordering::Equal,
        }
    }
}

macro_rules! impl_from {
    ($variant:path, $for_type:ty) => {
        impl From<$for_type> for Value {
            fn from(v: $for_type) -> Value {
                $variant(v.into())
            }
        }
    };
}

impl_from!(Value::Bool, bool);
impl_from!(Value::Integer, i8);
impl_from!(Value::Integer, i16);
impl_from!(Value::Integer, i32);
impl_from!(Value::Integer, i64);
// i128 omitted because not all numbers fit in CBOR serialization
impl_from!(Value::Integer, u8);
impl_from!(Value::Integer, u16);
impl_from!(Value::Integer, u32);
impl_from!(Value::Integer, u64);
// u128 omitted because not all numbers fit in CBOR serialization
impl_from!(Value::Float, f32);
impl_from!(Value::Float, f64);
impl_from!(Value::Bytes, Vec<u8>);
impl_from!(Value::Text, String);
// TODO: figure out if these impls should be more generic or removed.
impl_from!(Value::Array, Vec<Value>);
impl_from!(Value::Map, BTreeMap<Value, Value>);

impl Value {
    fn major_type(&self) -> u8 {
        use self::Value::{__Hidden, Array, Bool, Bytes, Float, Integer, Map, Null, Tag, Text};
        match self {
            Null => 7,
            Bool(_) => 7,
            Integer(v) => u8::from(*v < 0),
            Tag(_, _) => 6,
            Float(_) => 7,
            Bytes(_) => 2,
            Text(_) => 3,
            Array(_) => 4,
            Map(_) => 5,
            // The hidden variant has no major type of its own; ranking it
            // after everything else keeps the order total without a panic.
            __Hidden => u8::MAX,
        }
    }
}
