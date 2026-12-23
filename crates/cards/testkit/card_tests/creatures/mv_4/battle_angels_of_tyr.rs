//! Battle Angels of Tyr: the player hit is measured against every other
//! player, three times over.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("c2bd0c24-3973-48bc-a591-3779e3640c5d")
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

/// "Draw a card if that player has more cards in hand than each other player.
/// Then you create a Treasure token if that player controls more lands than
/// each other player. Then you gain 3 life if that player has more life than
/// each other player."
#[test]
fn each_lead_of_the_player_hit_pays_and_a_tie_pays_nothing() {
    let plains = index::PLAINS;
    for ahead in [true, false] {
        let (land, hand): (&[_], &[_]) = if ahead {
            (&[plains], &[plains])
        } else {
            (&[], &[])
        };
        let mut e = kit::game_now(SEED, &[card()], land, &[], hand);
        let angels = kit::obj(&e, P0, card());
        // Four damage later player 1 is still ahead, or exactly level.
        let mine = if ahead { 10 } else { 16 };
        e.dev_state_mut(P0).expect("dev commands").players[0].life = mine;
        swing(&mut e, &[angels]);
        kit::through_combat(&mut e);
        assert_eq!(kit::life(&e, P1), 16);
        assert_eq!(kit::cards_in_hand(&e, P0), usize::from(ahead), "a card");
        assert_eq!(tokens_of(&e, P0).len(), usize::from(ahead), "a Treasure");
        assert_eq!(kit::life(&e, P0), if ahead { 13 } else { 16 }, "3 life");
    }
}
