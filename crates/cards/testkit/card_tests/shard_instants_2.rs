//! One test crate of the card tests.
#![cfg(test)]
#![allow(clippy::wildcard_imports, unused_imports, dead_code)]
// A door's module here re-exports the kit's door and adds the children it compiles.
#![allow(missing_docs, hidden_glob_reexports, clippy::too_many_lines)]

// The tests look cards up, so their binary holds the pool.
#[cfg(test)]
use baylee_cards_pool as _;

pub use baylee_card_testkit::card_tests::*;

pub mod instants {
    pub use baylee_card_testkit::card_tests::instants::*;

    mod mech_w29;
    mod mv_14;
    mod mv_2;
    mod mv_3;
    mod mv_5;
    mod mv_7;
    mod mv_8;
    mod mv_9;
    mod promo_w1a;
    mod promo_w1b;
    mod promo_w3b;
    mod promo_w5;
    mod promo_w5b;

    include!(concat!(env!("OUT_DIR"), "/auto_mods.rs"));
}
