//! Rage Extractor: a spell with a Phyrexian mana symbol is worth its mana
//! value.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("e45f0a12-e1ca-432f-a208-9359dd18513d")
}

/// The second Extractor, with {R/P} in its cost, deals 5; the Bears nothing.
#[test]
fn a_phyrexian_symbol_deals_the_mana_value() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[card()], &[], &[card(), bears], &[]);
    kit::cast_at(&mut e, P0, bears, &[], &[]);
    assert_eq!(kit::life(&e, P1), 20);
    kit::float(&mut e, P0, &[(ManaColor::Red, 5)]);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[], &[P1]);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), 15);
}
