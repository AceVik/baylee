//! One test crate of the card tests.
#![cfg(test)]
#![allow(clippy::wildcard_imports, unused_imports, dead_code)]
// A door's module here re-exports the kit's door and adds the children it compiles.
#![allow(missing_docs, hidden_glob_reexports, clippy::too_many_lines)]

// The tests look cards up, so their binary holds the pool.
#[cfg(test)]
use baylee_cards_pool as _;

pub use baylee_card_testkit::card_tests::*;

pub mod creatures {
    pub use baylee_card_testkit::card_tests::creatures::*;

    mod pkg6_triggered;
    mod promo_w1a;
    mod promo_w1b;
    mod promo_w1c;
    mod promo_w2b;
    mod promo_w2c;
    mod promo_w3b;
    mod promo_w4c;
    mod promo_w4d;

    include!(concat!(env!("OUT_DIR"), "/auto_mods.rs"));
}
