//! `cards/creatures/promo_w1a/ravenous_vampire.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn ravenous_vampire() -> CardIndex {
    card_index("2c029419-3601-4158-b10f-45a19de7faa3")
}

/// Ravenous Vampire ({3}{B}{B} 3/3 Vampire, Flying):
/// "At the beginning of your upkeep, you may sacrifice a nonartifact creature.
/// If you do, put a +1/+1 counter on this creature. If you don't, tap this
/// creature."
#[test]
fn ravenous_vampire_sacrifices_nonartifact_creature_for_counter_excluding_artifact_creatures() {
    let mut e = lk::game(
        SEED,
        &[llanowar_elves(), index::ORNITHOPTER],
        &[],
        &[ravenous_vampire()],
        &[],
    );
    let elf = lk::obj(&e, lk::P0, llanowar_elves());
    let thopter = lk::obj(&e, lk::P0, index::ORNITHOPTER);

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 5)]);
    cast_with_floating(&mut e, lk::P0, ravenous_vampire());
    lk::settle(&mut e);
    let vamp = lk::obj(&e, lk::P0, ravenous_vampire());
    assert!(keywords(&e, vamp).contains(KeywordSet::FLYING));

    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);

    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        panic!("expected sacrifice choice, got {:?}", e.pending());
    };
    assert_eq!(player, lk::P0);
    assert_eq!((min, max), (1, 1));
    assert!(options.contains(&elf));
    assert!(options.contains(&vamp));
    assert!(
        !options.contains(&thopter),
        "artifact creatures cannot be sacrificed to Ravenous Vampire"
    );
    e.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![elf] })
        .unwrap();
    lk::settle(&mut e);

    assert!(in_graveyard(&e, lk::P0, llanowar_elves()).is_some());
    assert_eq!(counters_on(&e, vamp, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, vamp), (4, 4));
    assert!(!lk::tapped(&e, vamp));
}

#[test]
fn ravenous_vampire_taps_itself_when_sacrifice_is_declined() {
    let mut e = lk::game(SEED, &[llanowar_elves()], &[], &[ravenous_vampire()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 5)]);
    cast_with_floating(&mut e, lk::P0, ravenous_vampire());
    lk::settle(&mut e);
    let vamp = lk::obj(&e, lk::P0, ravenous_vampire());

    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);

    assert!(on_battlefield(&e, lk::P0, llanowar_elves()).is_some());
    assert_eq!(counters_on(&e, vamp, CounterKind::P1P1), 0);
    assert_eq!(pt(&e, vamp), (3, 3));
    assert!(lk::tapped(&e, vamp));
}
