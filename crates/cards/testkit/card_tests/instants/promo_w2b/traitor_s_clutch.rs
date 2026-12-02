//! `cards/instants/promo_w2b/traitor_s_clutch.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};

fn traitor_s_clutch() -> CardIndex {
    card_index("64296644-70f3-4698-923f-0794fe5d0d2b")
}

#[test]
fn traitor_s_clutch_pumps_colors_black_grants_shadow_and_flashbacks() {
    let mut engine = lk::game(
        SEED,
        &[grizzly_bears()],
        &[grizzly_bears()],
        &[traitor_s_clutch()],
        &[],
    );
    let my_bears = lk::obj(&engine, lk::P0, grizzly_bears());
    let their_bears = lk::obj(&engine, lk::P1, grizzly_bears());
    let clutch_id = in_hand(&engine, lk::P0, traitor_s_clutch()).unwrap();

    lk::float(&mut engine, lk::P0, &[(ManaColor::Black, 5)]);
    lk::cast_at(&mut engine, lk::P0, traitor_s_clutch(), &[my_bears], &[]);
    assert_eq!(pt(&engine, my_bears), (3, 2));
    assert_eq!(
        engine
            .state()
            .object(my_bears)
            .unwrap()
            .characteristics()
            .colors,
        baylee_core::color::ColorSet::of(baylee_core::color::Color::Black)
    );
    assert!(keywords(&engine, my_bears).contains(KeywordSet::SHADOW));
    assert_eq!(kit::zone_of(&engine, clutch_id), Zone::Graveyard);

    // Creature with shadow cannot be blocked by creature without shadow.
    let offer = lk::attack(&mut engine, &[my_bears]);
    assert!(!lk::may_block(&offer, their_bears, my_bears));
    lk::block(&mut engine, &[]);
    lk::through_combat(&mut engine);
    assert_eq!(lk::life(&engine, lk::P1), 17);

    // Flashback {1}{B} exiles Traitor's Clutch and reapplies +1/+0 / black / shadow.
    lk::float(&mut engine, lk::P0, &[(ManaColor::Black, 2)]);
    engine
        .apply(lk::P0, PlayerAction::CastSpell { card: clutch_id })
        .unwrap();
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&engine, CastModeKind::Flashback);
        engine
            .apply(lk::P0, PlayerAction::ChooseMode(slot))
            .unwrap();
    }
    lk::aim(&mut engine, &[their_bears], &[]);
    lk::settle(&mut engine);
    assert_eq!(kit::zone_of(&engine, clutch_id), Zone::Exile);
    assert_eq!(pt(&engine, their_bears), (3, 2));
    assert!(keywords(&engine, their_bears).contains(KeywordSet::SHADOW));

    kit::walk_to_next_own_main(&mut engine, lk::P0);
    assert_eq!(pt(&engine, my_bears), (2, 2));
    assert!(!keywords(&engine, my_bears).contains(KeywordSet::SHADOW));
}
