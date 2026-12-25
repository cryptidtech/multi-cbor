#![no_main]

use std::io::Cursor;

use libfuzzer_sys::fuzz_target;
use multi_cbor::Deserializer;

fuzz_target!(|data: &[u8]| {
    // The reader decoder must never panic.
    let _ = multi_cbor::from_reader::<multi_cbor::Value, _>(Cursor::new(&data));

    // The stream walk over the same bytes must also never panic.
    for item in Deserializer::from_reader(Cursor::new(&data)).into_iter::<multi_cbor::Value>() {
        let _ = item;
    }
});
