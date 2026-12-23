//! Mindleech Mass: it casts a spell out of the hand of the player it hit.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("facc2d6f-3f28-4b87-b643-44fdf939a2b5")
}

/// Player 0 attacks player 1 with exactly these; nothing has blocked yet.
#[track_caller]
fn swing(e: &mut Engine<RegistryLookup>, attackers: &[ObjectId]) {
    let able = kit::attackers_offered(e);
    assert!(
        attackers.iter().all(|a| able.contains(a)),
        "they may attack"
    );
    let at = |a: &ObjectId| (*a, Defender::Player(P1));
    let attackers = attackers.iter().map(at).collect();
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
}

/// The Mass hits player 1, who holds a Hill Giant and a Forest; player 0
/// looks and takes the Giant or nothing. Returns the cards offered to cast.
fn hits(cast: bool) -> (Engine<RegistryLookup>, ObjectId, Vec<ObjectId>) {
    let (giant, forest) = (index::HILL_GIANT, index::FOREST);
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[giant, forest]);
    let mass = kit::obj(&e, P0, card());
    let held = in_hand(&e, P1, giant).unwrap();
    swing(&mut e, &[mass]);
    assert_eq!(kit::until_asked(&mut e), P0);
    assert_eq!(kit::life(&e, P1), 14);
    kit::yes_no(&mut e, true);
    let mut offered = vec![];
    for _ in 0..6 {
        match e.pending().clone() {
            Pending::ChooseCards {
                player,
                options,
                max,
                ..
            } => {
                assert_eq!(player, P0);
                let taken = cast && max > 0;
                if max > 0 {
                    offered = options;
                }
                let picked = if taken { vec![held] } else { vec![] };
                kit::choose(&mut e, &picked);
            }
            _ if stack_is_empty(&e) => break,
            _ => pass_until(&mut e, |e| {
                stack_is_empty(e) || matches!(e.pending(), Pending::ChooseCards { .. })
            }),
        }
    }
    (e, held, offered)
}

/// "Whenever this creature deals combat damage to a player, you may look at
/// that player's hand. If you do, you may cast a spell from among those cards
/// without paying its mana cost."
#[test]
fn a_creature_of_theirs_is_cast_for_nothing() {
    let (e, giant, offered) = hits(true);
    assert_eq!(offered, [giant], "a Forest is no spell");
    assert_eq!(on_battlefield(&e, P0, index::HILL_GIANT), Some(giant));
    assert_eq!(kit::cards_in_hand(&e, P1), 1);
}

#[test]
fn looking_does_not_oblige_to_cast() {
    let (e, giant, _) = hits(false);
    assert_eq!(kit::zone_of(&e, giant), Zone::Hand);
    assert_eq!(in_hand(&e, P1, index::HILL_GIANT), Some(giant));
}
