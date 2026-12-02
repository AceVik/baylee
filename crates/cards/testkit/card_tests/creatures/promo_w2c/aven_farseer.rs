//! `cards/creatures/scg/aven_farseer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn aven_farseer() -> CardIndex {
    card_index("4591e1e5-5cac-4812-80e0-67c1237862d3")
}

fn wall_of_deceit() -> CardIndex {
    card_index("73714a40-5e8d-4aea-87fe-5aa0db53d6ff")
}

/// Aven Farseer ({1}{W} 1/1 Bird Soldier):
/// "Flying"
/// "Whenever a permanent is turned face up, put a +1/+1 counter on this creature."
#[test]
fn aven_farseer_gains_counter_when_any_permanent_turns_face_up() {
    let mut e = lk::game(SEED, &[aven_farseer()], &[], &[], &[wall_of_deceit()]);
    let farseer = lk::obj(&e, lk::P0, aven_farseer());
    assert!(keywords(&e, farseer).contains(KeywordSet::FLYING));
    assert_eq!(pt(&e, farseer), (1, 1));

    reach_their_main_phase(&mut e, lk::P1);
    lk::float(&mut e, lk::P1, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P1, wall_of_deceit());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P1, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let wall = lk::obj(&e, lk::P1, wall_of_deceit());
    lk::float(&mut e, lk::P1, &[(ManaColor::Blue, 1)]);
    e.apply(
        lk::P1,
        PlayerAction::ActivateAbility {
            source: wall,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(counters_on(&e, farseer, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, farseer), (2, 2));
}
