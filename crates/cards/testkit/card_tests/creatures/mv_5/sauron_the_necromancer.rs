//! Sauron, the Necromancer — {3}{B}{B} — Legendary Creature — Avatar Horror (4/4)
//! The fallen ride with him, and stay only while he bears the Ring.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("8dcd7e2b-75a9-476a-a0a0-798613e8dad6")
}

/// Sauron attacks with a dead giant in the graveyard; returns the Wraith as it
/// was in combat and whether it is still there on the next turn.
fn ride(bearer: bool) -> (Engine<RegistryLookup>, ObjectId, bool) {
    let giant = index::HILL_GIANT;
    let mut e = kit::game_now(SEED, &[card()], &[], &[giant], &[]);
    let dead = kit::into_graveyard(&mut e, P0, giant);
    let sauron = kit::obj(&e, P0, card());
    if bearer {
        let state = e.dev_state_mut(P0).expect("the harness may set up");
        state.players[0].ring_bearer = Some(sauron);
        state.players[0].ring_temptations = 1;
        e.refresh_offer();
    }
    assert!(kit::attackers_offered(&mut e).contains(&sauron));
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(sauron, Defender::Player(P1))],
        },
    )
    .unwrap();
    drive(
        &mut e,
        |e| stack_is_empty(e) && matches!(e.pending(), Pending::Priority { .. }),
        |_, pending| match pending {
            Pending::ChooseTargets { options, .. } => {
                assert_eq!(options.as_slice(), [dead]);
                Some(PlayerAction::ChooseTargets {
                    objects: vec![dead],
                    players: vec![],
                })
            }
            _ => None,
        },
    );
    assert_eq!(kit::zone_of(&e, dead), Zone::Exile);
    let wraith = *tokens_of(&e, P0).first().expect("one Wraith rides along");
    assert_eq!(pt(&e, wraith), (3, 3));
    assert!(kit::tapped(&e, wraith));
    assert!(keywords(&e, wraith).contains(KeywordSet::MENACE));
    let what = e.state().object(wraith).unwrap().characteristics();
    assert!(
        what.subtypes
            .contains(baylee_core::generated::subtypes::creature::WRAITH)
    );
    assert!(
        !what
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::GIANT)
    );
    pass_until(&mut e, |e| e.state().turn.active == P1);
    let there = tokens_of(&e, P0).contains(&wraith);
    (e, wraith, there)
}

/// "Exile target creature card from your graveyard. Create a tapped and
/// attacking token that's a copy of that card, except it's a 3/3 black Wraith
/// with menace. At the beginning of the next end step, exile that token unless
/// Sauron is your Ring-bearer." Both of them deal their damage.
#[test]
fn the_wraith_strikes_and_is_gone_with_the_turn() {
    let (e, _, there) = ride(false);
    assert!(!there);
    assert_eq!(kit::life(&e, P1), 20 - 4 - 3);
}

/// With the Ring on his hand they stay.
#[test]
fn a_ring_bearer_keeps_the_wraith() {
    let (_, _, there) = ride(true);
    assert!(there);
}
