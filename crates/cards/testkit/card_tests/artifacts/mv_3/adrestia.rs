//! Adrestia: an Assassin at the oars draws a card, and she becomes one.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("94779ca4-c202-4163-9c77-1036921a34bc")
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

/// "Whenever Adrestia attacks, if an Assassin crewed it this turn."
#[test]
fn an_assassin_at_the_oars_draws() {
    for (rower, draws) in [(index::ROYAL_ASSASSIN, true), (index::GRIZZLY_BEARS, false)] {
        let mut e = kit::game_now(SEED, &[card(), rower], &[], &[], &[]);
        let (ship, crew) = (kit::obj(&e, P0, card()), kit::obj(&e, P0, rower));
        activate(&mut e, P0, card(), 0);
        kit::choose(&mut e, &[crew]);
        kit::settle(&mut e);
        let held = kit::cards_in_hand(&e, P0);
        swing(&mut e, &[ship]);
        kit::settle(&mut e);
        assert_eq!(kit::cards_in_hand(&e, P0), held + usize::from(draws));
        let ship = e.state().object(ship).expect("Adrestia");
        let assassin = baylee_core::generated::subtypes::creature::ASSASSIN;
        assert_eq!(ship.characteristics().subtypes.contains(assassin), draws);
    }
}
