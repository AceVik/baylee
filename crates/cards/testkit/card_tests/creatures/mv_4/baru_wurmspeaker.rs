//! Baru, Wurmspeaker, played: the bigger the Wurm, the cheaper the next one.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::P0;

fn card() -> CardIndex {
    card_index("1cf27d78-d6ae-4fa2-9c8d-c277913f821c")
}

#[test]
fn the_greatest_wurm_pays_for_the_next() {
    let mut e = kit::game_now(SEED, &[card(), craw_wurm()], &[], &[], &[]);
    let wurm = kit::obj(&e, P0, craw_wurm());
    assert_eq!(pt(&e, wurm), (8, 6));
    assert!(keywords(&e, wurm).contains(baylee_cards_dsl::KeywordSet::TRAMPLE));
    // Eight off {7}{G} leaves the green mana: a reduction never touches it.
    assert!(!kit::offered(&e, P0, card(), 2), "nothing to pay with");
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    kit::use_ability(&mut e, P0, card(), 2, &[], &[]);
    let token = tokens_of(&e, P0)[0];
    assert_eq!(pt(&e, token), (6, 6), "a Wurm of yours too");
}
