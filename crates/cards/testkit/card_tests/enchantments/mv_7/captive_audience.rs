//! `cards/enchantments/mv_7/captive_audience.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// It enters under an opponent, who spends its three modes one upkeep each.
#[test]
fn the_opponent_holds_it_and_never_chooses_a_mode_twice() {
    let card = index::CAPTIVE_AUDIENCE;
    let mut e = kit::game_now(SEED, &[], &[], &[card], &[index::HILL_GIANT]);
    let id = in_hand(&e, P0, card).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Black, 6), (ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, card);
    pass_until(&mut e, |e| kit::zone_of(e, id) == Zone::Battlefield);
    assert_eq!(e.state().object(id).unwrap().controller, P1);
    for left in [3, 2, 1] {
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCastMode { .. })
                || (e.state().turn.active == P1 && e.state().turn.phase == Phase::FirstMain)
        });
        if let Pending::ChooseCastMode {
            player, options, ..
        } = e.pending().clone()
        {
            assert_eq!((player, options.len()), (P1, left));
        } else {
            assert_eq!(left, 1, "a last mode is not a question");
        }
        kit::resolve_with(&mut e, &[]);
        pass_until(&mut e, |e| e.state().turn.active == P0);
    }
    assert_eq!(kit::life(&e, P1), 4);
    let zombies = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .filter(|z| e.state().object(**z).unwrap().controller == P0)
        .count();
    assert_eq!(zombies, 5);
}
