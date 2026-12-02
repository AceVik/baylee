//! `cards/instants/promo_w2b/thrill_of_the_hunt.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};

fn thrill_of_the_hunt() -> CardIndex {
    card_index("7b1f0b78-806f-4a7d-809b-d2bc60cf1b01")
}

#[test]
fn thrill_of_the_hunt_pumps_and_flashbacks_for_white_then_exiles() {
    let mut engine = lk::game(
        SEED,
        &[grizzly_bears()],
        &[],
        &[thrill_of_the_hunt()],
        &[],
    );
    let bears = lk::obj(&engine, lk::P0, grizzly_bears());
    let thrill_id = in_hand(&engine, lk::P0, thrill_of_the_hunt()).unwrap();

    lk::float(&mut engine, lk::P0, &[(ManaColor::Green, 1)]);
    lk::cast_at(&mut engine, lk::P0, thrill_of_the_hunt(), &[bears], &[]);
    assert_eq!(pt(&engine, bears), (3, 4));
    assert_eq!(kit::zone_of(&engine, thrill_id), Zone::Graveyard);

    lk::float(&mut engine, lk::P0, &[(ManaColor::White, 1)]);
    engine
        .apply(lk::P0, PlayerAction::CastSpell { card: thrill_id })
        .unwrap();
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&engine, CastModeKind::Flashback);
        engine.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::aim(&mut engine, &[bears], &[]);
    lk::settle(&mut engine);

    assert_eq!(pt(&engine, bears), (4, 6));
    assert_eq!(kit::zone_of(&engine, thrill_id), Zone::Exile);

    kit::walk_to_next_own_main(&mut engine, lk::P0);
    assert_eq!(pt(&engine, bears), (2, 2));
}
