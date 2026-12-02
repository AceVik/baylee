//! `crates/cards/sets/1998/src/sth/flame_wave.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn flame_wave() -> CardIndex {
    card_index("cee8ec5f-e36d-4bca-9b19-cb33113835b1")
}

/// Flame Wave ({3}{R}{R}{R}{R}) deals 4 damage to target player and each
/// creature that player controls, leaving the caster and caster's creatures
/// untouched.
#[test]
fn flame_wave_damages_target_player_and_only_their_creatures() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4015, forest())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(
            1,
            &[index::GRIZZLY_BEARS, fangren_hunter(), darksteel_gargoyle()],
        )
        .hand(0, &[flame_wave()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let own_bear = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).expect("P0 Bear");
    let gargoyle = on_battlefield(&engine, p1, darksteel_gargoyle()).expect("P1 Gargoyle");

    cast_from_hand(&mut engine, p0, flame_wave());
    let Pending::ChooseTargets {
        player,
        player_options,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    assert!(player_options.contains(&p1));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(life_of(&engine, p1), 16, "4 damage to target player");
    assert_eq!(life_of(&engine, p0), 20, "caster takes no damage");
    assert!(in_graveyard(&engine, p1, index::GRIZZLY_BEARS).is_some());
    assert!(in_graveyard(&engine, p1, fangren_hunter()).is_some());
    assert_eq!(
        engine
            .state()
            .object(gargoyle)
            .expect("Gargoyle lives")
            .damage,
        4,
        "4 damage marked on each creature target player controls"
    );
    assert_eq!(
        on_battlefield(&engine, p0, index::GRIZZLY_BEARS),
        Some(own_bear),
        "caster's creature is untouched"
    );
    assert_eq!(
        engine.state().object(own_bear).expect("Bear exists").damage,
        0
    );
    assert!(in_graveyard(&engine, p0, flame_wave()).is_some());
}

/// Targeting a planeswalker deals 4 damage to that planeswalker and each
/// creature its controller controls without damaging that player's life total.
#[test]
fn flame_wave_targeting_planeswalker_damages_it_and_its_controllers_creatures() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4016, forest())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(
            1,
            &[plains(), plains(), plains(), plains(), index::GRIZZLY_BEARS],
        )
        .hand(0, &[flame_wave()])
        .hand(1, &[karn_the_great_creator()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    cast_from_hand(&mut engine, p1, karn_the_great_creator());
    pass_until(&mut engine, |e| at_rest(e, p1));
    let karn = on_battlefield(&engine, p1, karn_the_great_creator()).expect("Karn entered");
    assert_eq!(
        engine
            .state()
            .object(karn)
            .expect("Karn exists")
            .counters
            .get(CounterKind::Loyalty),
        5
    );

    reach_their_main_phase(&mut engine, p0);
    let own_bear = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).expect("P0 Bear");
    cast_from_hand(&mut engine, p0, flame_wave());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert!(options.contains(&karn), "planeswalker is a legal target");
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![karn],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(
        engine
            .state()
            .object(karn)
            .expect("Karn survives at 1 loyalty")
            .counters
            .get(CounterKind::Loyalty),
        1
    );
    assert_eq!(
        life_of(&engine, p1),
        20,
        "targeting the planeswalker does not damage its controller"
    );
    assert!(in_graveyard(&engine, p1, index::GRIZZLY_BEARS).is_some());
    assert_eq!(
        on_battlefield(&engine, p0, index::GRIZZLY_BEARS),
        Some(own_bear)
    );
}
