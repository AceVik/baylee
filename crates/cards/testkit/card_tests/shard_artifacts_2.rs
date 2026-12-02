//! One test crate of the card tests.
#![cfg(test)]
#![allow(clippy::wildcard_imports, unused_imports, dead_code)]
// A door's module here re-exports the kit's door and adds the children it compiles.
#![allow(missing_docs, hidden_glob_reexports, clippy::too_many_lines)]

// The tests look cards up, so their binary holds the pool.
#[cfg(test)]
use baylee_cards_pool as _;

pub use baylee_card_testkit::card_tests::*;

pub mod artifacts {
    pub use baylee_card_testkit::card_tests::artifacts::*;

    mod cyclopean_tomb;
    mod door;
    mod legends;
    mod mech_w29;
    mod mv_0;
    mod mv_10;
    mod mv_6;
    mod mv_7;
    mod mv_8;
    mod promo_w1;
    mod promo_w2;
    mod promo_w3;
    mod promo_w4;
    mod sunglasses_of_urza;
    mod time_vault;
    mod wave29_becomes_target;

    include!(concat!(env!("OUT_DIR"), "/auto_mods.rs"));
}
