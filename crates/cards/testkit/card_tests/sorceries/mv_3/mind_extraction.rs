//! Mind Extraction: a green creature empties a hand of green.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("0077740a-528b-4ee3-b331-fac321b95302")
}

/// "Target player reveals their hand and discards all cards of each of the
/// sacrificed creature's colors."
#[test]
fn a_green_creature_takes_every_green_card() {
    let hand = [
        index::GIANT_GROWTH,
        index::LLANOWAR_ELVES,
        index::HILL_GIANT,
        index::SOL_RING,
    ];
    let mut e = kit::game_now(SEED, &[index::GRIZZLY_BEARS], &[], &[card()], &hand);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let ids: Vec<ObjectId> = hand.iter().map(|&c| in_hand(&e, P1, c).unwrap()).collect();
    cast_with_floating(&mut e, P0, card());
    for _ in 0..2 {
        match e.pending() {
            Pending::ChoosePlayer { .. } => kit::aim_player(&mut e, P1),
            Pending::ChooseCards { .. } => kit::choose(&mut e, &[bears]),
            _ => {}
        }
    }
    kit::settle(&mut e);
    let zones: Vec<Zone> = ids.iter().map(|&id| kit::zone_of(&e, id)).collect();
    assert_eq!(
        zones,
        [Zone::Graveyard, Zone::Graveyard, Zone::Hand, Zone::Hand]
    );
}
