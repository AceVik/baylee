//! Ashling, the Extinguisher: the damaged player sacrifices the creature you
//! choose.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("e89e102f-e3bc-4c16-bb27-09db83cec5ec")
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

/// "Whenever Ashling deals combat damage to a player, choose target creature
/// that player controls. The player sacrifices that creature."
#[test]
fn the_damaged_player_sacrifices_even_an_indestructible_creature() {
    let (myr, bears) = (index::DARKSTEEL_MYR, index::GRIZZLY_BEARS);
    let mut e = kit::game_now(SEED, &[card(), bears], &[myr, bears], &[], &[]);
    let ashling = kit::obj(&e, P0, card());
    let (chosen, other) = (kit::obj(&e, P1, myr), kit::obj(&e, P1, bears));
    swing(&mut e, &[ashling]);
    let options = pass_until_targets(&mut e, P0);
    assert!(options.contains(&chosen) && options.contains(&other) && options.len() == 2);
    kit::aim(&mut e, &[chosen], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, chosen), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, other), Zone::Battlefield);
    assert_eq!(kit::life(&e, P1), 16);
}
