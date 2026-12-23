//! `baylee_party_wire::hostile::at_the_door`.
#![no_main]

libfuzzer_sys::fuzz_target!(|bytes: &[u8]| baylee_party_wire::hostile::at_the_door(bytes));
