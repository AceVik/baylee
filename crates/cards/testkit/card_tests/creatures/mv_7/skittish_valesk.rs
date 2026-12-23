//! Skittish Valesk: a lost flip turns it face down, and its morph cost turns it up again.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::P0;

fn card() -> CardIndex {
    card_index("d094f78b-acec-4181-9fee-ca523fb8ccc5")
}

fn flips(e: &Engine<RegistryLookup>) -> Vec<bool> {
    let journal = e.state().journal.entries().iter();
    journal
        .filter_map(|entry| match entry.event {
            baylee_engine::event::GameEvent::CoinFlipped { won, .. } => Some(won),
            _ => None,
        })
        .collect()
}

/// "At the beginning of your upkeep, flip a coin. If you lose the flip, turn this creature face
/// down. Morph {5}{R}"
#[test]
fn a_lost_flip_turns_it_face_down_and_the_morph_cost_up_again() {
    let (mut won_seen, mut lost_seen) = (false, false);
    for seed in 1..=16 {
        let mut e = kit::game_now(seed, &[card()], &[], &[], &[]);
        let valesk = kit::obj(&e, P0, card());
        let flips = flips(&e);
        assert_eq!(flips.len(), 1, "one flip in the first upkeep");
        won_seen |= flips[0];
        lost_seen |= !flips[0];
        let down = |e: &Engine<RegistryLookup>| {
            let status = e.state().object(valesk).unwrap().status;
            status.contains(Status::FACE_DOWN)
        };
        assert_eq!(down(&e), !flips[0]);
        if flips[0] {
            assert_eq!(pt(&e, valesk), (5, 5));
            continue;
        }
        assert_eq!(pt(&e, valesk), (2, 2));
        kit::float(&mut e, P0, &[(ManaColor::Red, 6)]);
        e.apply(
            P0,
            PlayerAction::ActivateAbility {
                source: valesk,
                ability_index: baylee_engine::choice::TURN_FACE_UP,
            },
        )
        .expect("its morph cost turns it face up");
        assert!(!down(&e));
        assert_eq!(pt(&e, valesk), (5, 5));
        assert_eq!(kit::pool_total(&e, P0), 0, "the whole morph cost was paid");
    }
    assert!(won_seen && lost_seen);
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
