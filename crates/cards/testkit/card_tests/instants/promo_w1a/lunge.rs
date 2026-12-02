//! `cards/sets/1999/src/mmq/lunge.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "5e642112-9592-475f-ba03-d71544270cfa"
fn lunge() -> CardIndex {
    card_index("5e642112-9592-475f-ba03-d71544270cfa")
}

/// `Lunge` ({2}{R}): deals 2 damage to target creature and 2 damage to target
/// player or planeswalker, and requires both targets to be cast.
#[test]
fn lunge_deals_2_to_creature_and_2_to_player() {
    let mut engine = lk::game(SEED, &[], &[], &[lunge()], &[]);
    lk::float(&mut engine, P0, &[(ManaColor::Red, 3)]);
    assert!(
        !lk::castable(&engine, P0, lunge()),
        "cannot cast Lunge without a creature to target"
    );

    let mut engine = lk::game(SEED, &[], &[index::GRIZZLY_BEARS], &[lunge()], &[]);
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);

    lk::float(&mut engine, P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut engine, P0, lunge());

    let Pending::ChooseTargets {
        options,
        player_options,
        ..
    } = engine.pending().clone()
    else {
        panic!(
            "expected creature target prompt, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(options, vec![bears]);
    assert!(player_options.is_empty());
    lk::aim(&mut engine, &[bears], &[]);

    let Pending::ChooseTargets {
        options,
        player_options,
        ..
    } = engine.pending().clone()
    else {
        panic!(
            "expected player/planeswalker target prompt, got {:?}",
            engine.pending()
        );
    };
    assert!(!options.contains(&bears));
    assert!(player_options.contains(&P1));
    lk::aim(&mut engine, &[], &[P1]);
    lk::settle(&mut engine);

    assert!(in_graveyard(&engine, P1, index::GRIZZLY_BEARS).is_some());
    assert_eq!(lk::life(&engine, P1), 18);
}

/// `Lunge`'s second target may be a planeswalker, removing 2 loyalty counters.
#[test]
fn lunge_can_target_a_planeswalker_as_second_target() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::GRIZZLY_BEARS],
        &[lunge()],
        &[index::KARN_THE_GREAT_CREATOR],
    );
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);

    reach_their_main_phase(&mut engine, P1);
    lk::float(&mut engine, P1, &[(ManaColor::Colorless, 4)]);
    lk::cast_at(&mut engine, P1, index::KARN_THE_GREAT_CREATOR, &[], &[]);
    let karn = lk::obj(&engine, P1, index::KARN_THE_GREAT_CREATOR);
    let loyalty_before = engine
        .state()
        .object(karn)
        .unwrap()
        .counters
        .get(CounterKind::Loyalty);
    assert!(loyalty_before >= 4, "Karn entered with starting loyalty");

    lk::pass_once(&mut engine);
    lk::float(&mut engine, P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut engine, P0, lunge());
    lk::aim(&mut engine, &[bears], &[]);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected second target prompt, got {:?}", engine.pending());
    };
    assert!(
        options.contains(&karn),
        "planeswalker is a legal second target"
    );
    lk::aim(&mut engine, &[karn], &[]);
    lk::settle(&mut engine);

    assert!(in_graveyard(&engine, P1, index::GRIZZLY_BEARS).is_some());
    assert_eq!(
        engine
            .state()
            .object(karn)
            .unwrap()
            .counters
            .get(CounterKind::Loyalty),
        loyalty_before - 2,
        "2 damage removes 2 loyalty counters from Karn"
    );
    assert_eq!(lk::life(&engine, P1), 20);
}
