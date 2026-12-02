//! `cards/creatures/promo_w2a/carrion_wurm.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn carrion_wurm() -> CardIndex {
    card_index("ed0cf504-c365-4486-92bc-c329b83b99d0")
}

/// Carrion Wurm ({3}{B}{B} 6/5 Zombie Wurm):
/// "Whenever this creature attacks or blocks, any player may exile three cards
/// from their graveyard. If a player does, this creature assigns no combat
/// damage this turn."
#[test]
fn carrion_wurm_requires_three_graveyard_cards_to_prevent_damage() {
    let mut e = lk::game(SEED, &[carrion_wurm()], &[], &[], &[]);
    seed_graveyard(&mut e, lk::P1, 2);
    let wurm = lk::obj(&e, lk::P0, carrion_wurm());

    // Two cards in graveyard is insufficient, so no prompt fires and Wurm hits for 6.
    let _ = lk::attack(&mut e, &[wurm]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 14);
}

#[test]
fn carrion_wurm_exiling_three_cards_prevents_combat_damage() {
    let mut e = lk::game(SEED, &[carrion_wurm()], &[], &[], &[]);
    seed_graveyard(&mut e, lk::P1, 3);
    let wurm = lk::obj(&e, lk::P0, carrion_wurm());
    let gy_cards = e
        .state()
        .zones
        .list(ZoneLocation::Graveyard(lk::P1))
        .clone();
    assert_eq!(gy_cards.len(), 3);

    let _ = lk::attackers_offered(&mut e);
    e.apply(
        lk::P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(wurm, Defender::Player(lk::P1))],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(
        lk::P1,
        PlayerAction::ChooseObjects {
            objects: gy_cards.clone(),
        },
    )
    .unwrap();
    lk::settle(&mut e);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    for id in gy_cards {
        assert_eq!(lk::zone_of(&e, id), Zone::Exile);
    }
    assert_eq!(
        lk::life(&e, lk::P1),
        20,
        "exiling three cards stopped Carrion Wurm from assigning combat damage"
    );
}
