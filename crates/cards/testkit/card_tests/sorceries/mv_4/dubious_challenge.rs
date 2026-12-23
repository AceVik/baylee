//! Dubious Challenge — {3}{G} — Sorcery
//! Two creatures are brought out, and the opponent has first pick.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("f73bf7c5-e43d-4684-8588-2fb400f2ca31")
}

/// Exiles a Giant and a Bears from the top ten; the opponent takes the Giant or
/// nothing. Returns the two cards.
fn challenge(take: bool) -> (Engine<RegistryLookup>, ObjectId, ObjectId) {
    let (giant, bears) = (index::HILL_GIANT, index::GRIZZLY_BEARS);
    let mut e = kit::game_now(SEED, &[], &[], &[card(), giant, bears], &[]);
    let [giant, bears] = [giant, bears].map(|c| kit::put_on_top(&mut e, P0, c));
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut e, P0, card());
    kit::aim_player(&mut e, P1);
    let mut asked = 0;
    drive(&mut e, stack_is_empty, |e, pending| match pending {
        Pending::ChooseCards {
            player,
            options,
            min,
            max,
            ..
        } => {
            asked += 1;
            assert_eq!((*min, options.len()), (0, 2));
            let objects = if asked == 1 {
                assert_eq!((*player, *max), (P0, 2));
                vec![giant, bears]
            } else {
                assert_eq!((*player, *max), (P1, 1));
                assert_eq!(kit::zone_of(e, giant), Zone::Exile);
                if take { vec![giant] } else { vec![] }
            };
            Some(PlayerAction::ChooseObjects { objects })
        }
        _ => None,
    });
    assert_eq!(asked, 2);
    for id in [giant, bears] {
        assert_eq!(kit::zone_of(&e, id), Zone::Battlefield);
    }
    (e, giant, bears)
}

/// "Target opponent may choose one of the exiled cards and put it onto the
/// battlefield under their control. Put the rest onto the battlefield under your
/// control."
#[test]
fn the_opponent_takes_one_and_you_get_the_other() {
    let (e, giant, bears) = challenge(true);
    assert_eq!(e.state().object(giant).unwrap().controller, P1);
    assert_eq!(e.state().object(bears).unwrap().controller, P0);
}

/// Declined, both are yours.
#[test]
fn an_opponent_who_declines_leaves_you_both() {
    let (e, giant, bears) = challenge(false);
    assert_eq!(e.state().object(giant).unwrap().controller, P0);
    assert_eq!(e.state().object(bears).unwrap().controller, P0);
}
