//! `ob_nixilis_reignited.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "Whenever a player draws a card, you lose 2 life": the one who was given the
/// emblem, whoever draws.
#[test]
fn the_target_pays_for_every_draw() {
    let oath = card_index("65481ae1-54b2-44d2-91e1-20cd486386da");
    let mut e = lk::game_now(SEED, &[oath], &[], &[index::OPT], &[]);
    let walker = lk::obj(&e, P0, oath);
    lk::set_counters(&mut e, walker, CounterKind::Loyalty, 9);
    lk::use_ability(&mut e, P0, oath, 2, &[], &[P1]);
    assert_eq!(counters_on(&e, walker, CounterKind::Loyalty), 1);
    lk::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, P0, index::OPT);
    lk::resolve_with(&mut e, &[]);
    assert_eq!((lk::life(&e, P0), lk::life(&e, P1)), (20, 18));
    lk::next_main(&mut e, P1);
    assert_eq!((lk::life(&e, P0), lk::life(&e, P1)), (20, 16));
}

/// Player 1 has the emblem. When player 0, whose planeswalker made it, leaves
/// the game it stays, because it is player 1's own (CR 114.2); when player 1
/// leaves, it goes with them (CR 800.4a) and the others draw on.
#[test]
fn the_emblem_stays_and_leaves_with_its_owner() {
    let oath = card_index("65481ae1-54b2-44d2-91e1-20cd486386da");
    let p2 = PlayerId::new(2);
    for leaver in [P0, P1] {
        let mut e = Duel::table(SEED, forest(), 3)
            .battlefield(0, &[oath])
            .start();
        keep_mulligans(&mut e);
        reach_main_phase(&mut e, P0);
        let walker = lk::obj(&e, P0, oath);
        lk::set_counters(&mut e, walker, CounterKind::Loyalty, 9);
        lk::use_ability(&mut e, P0, oath, 2, &[], &[P1]);
        let emblems = |e: &Engine<RegistryLookup>| {
            [P0, P1, p2].map(|seat| e.state().zones.list(ZoneLocation::Command(seat)).len())
        };
        assert_eq!(emblems(&e), [0, 1, 0]);
        e.apply(leaver, PlayerAction::Concede).unwrap();
        let left = if leaver == P1 { [0, 0, 0] } else { [0, 1, 0] };
        assert_eq!(emblems(&e), left, "{leaver:?} left");
        let before = lk::life(&e, P1);
        lk::next_main(&mut e, p2);
        if leaver == P0 {
            assert_eq!(lk::life(&e, P1), before - 4, "both others drew");
        }
        assert_eq!(lk::life(&e, p2), 20);
    }
}
