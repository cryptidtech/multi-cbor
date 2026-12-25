#![no_main]

use libfuzzer_sys::fuzz_target;
use multi_cbor::Deserializer;

fuzz_target!(|data: &[u8]| {
    // The slice decoder must never panic and must reject input the
    // canonical rules do not accept.
    if let Ok(value) = multi_cbor::from_slice::<multi_cbor::Value>(data) {
        // Anything that decodes re-encodes and re-decodes to the same
        // value (NaN-safe via the total-order-based `PartialEq`).
        let encoded = multi_cbor::to_vec(&value).expect("decoded values re-encode");
        let decoded: multi_cbor::Value =
            multi_cbor::from_slice(&encoded).expect("re-encoded values re-decode");
        assert_eq!(decoded, value);
    }

    // The stream walk over the same bytes must also never panic.
    for item in Deserializer::from_slice(data).into_iter::<multi_cbor::Value>() {
        let _ = item;
    }
});
