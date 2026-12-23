//! `baylee_party_wire::hostile::opening`.
#![no_main]

libfuzzer_sys::fuzz_target!(|bytes: &[u8]| baylee_party_wire::hostile::opening(bytes));
