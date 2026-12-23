//! `baylee_party_wire::hostile::in_the_room`.
#![no_main]

libfuzzer_sys::fuzz_target!(|bytes: &[u8]| baylee_party_wire::hostile::in_the_room(bytes));
