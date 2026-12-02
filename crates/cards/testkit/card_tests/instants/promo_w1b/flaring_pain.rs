//! `cards/instants/promo_w1b/flaring_pain.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};

fn flaring_pain() -> CardIndex {
    card_index("cad19ad2-3ea9-43f5-bb5a-b0793402fab0")
}

#[test]
fn flaring_pain_stops_damage_prevention_from_fog() {
    let mut engine = lk::game(
        SEED,
        &[grizzly_bears()],
        &[],
        &[flaring_pain()],
        &[fog()],
    );
    let bears = lk::obj(&engine, lk::P0, grizzly_bears());

    let _ = lk::attack(&mut engine, &[bears]);
    lk::block(&mut engine, &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P1)
    });

    lk::float(&mut engine, lk::P1, &[(ManaColor::Green, 1)]);
    cast_with_floating(&mut engine, lk::P1, fog());
    lk::settle(&mut engine);

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0)
    });
    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 2)]);
    cast_with_floating(&mut engine, lk::P0, flaring_pain());
    lk::settle(&mut engine);

    lk::through_combat(&mut engine);
    assert_eq!(lk::life(&engine, lk::P1), 18);
}

#[test]
fn flaring_pain_flashback_casts_from_graveyard_and_exiles() {
    let mut engine = lk::game(
        SEED,
        &[grizzly_bears()],
        &[],
        &[flaring_pain()],
        &[fog()],
    );
    let bears = lk::obj(&engine, lk::P0, grizzly_bears());
    let fp_id = hand_to_graveyard(&mut engine, lk::P0, flaring_pain());

    let _ = lk::attack(&mut engine, &[bears]);
    lk::block(&mut engine, &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P1)
    });

    lk::float(&mut engine, lk::P1, &[(ManaColor::Green, 1)]);
    cast_with_floating(&mut engine, lk::P1, fog());
    lk::settle(&mut engine);

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0)
    });
    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 1)]);
    engine
        .apply(lk::P0, PlayerAction::CastSpell { card: fp_id })
        .unwrap();
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&engine, CastModeKind::Flashback);
        engine.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut engine);
    assert_eq!(kit::zone_of(&engine, fp_id), Zone::Exile);

    lk::through_combat(&mut engine);
    assert_eq!(lk::life(&engine, lk::P1), 18);
}
