//! Silver Surfer: the one he points at has to attack, through the next turn.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const SURFER: CardIndex = index::SILVER_SURFER_GALACTUS_S_HERALD;
const BEARS: CardIndex = index::GRIZZLY_BEARS;

/// "When Silver Surfer enters, you may search your library for a card named
/// Galactus, Devourer of Worlds": there is none, and the search ends.
#[test]
fn he_looks_for_galactus() {
    let mut e = kit::game_now(SEED, &[], &[], &[SURFER], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 5)]);
    cast_with_floating(&mut e, P0, SURFER);
    let hand = kit::cards_in_hand(&e, P0);
    kit::drive(&mut e, &[], true, 0);
    kit::obj(&e, P0, SURFER);
    assert_eq!(kit::cards_in_hand(&e, P0), hand);
}

/// Whether the Bears may stay home in the combat of `P0` that comes next.
fn may_stay_home(e: &mut Engine<RegistryLookup>) -> bool {
    pass_until(
        e,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == P0),
    );
    let none = PlayerAction::DeclareAttackers { attackers: vec![] };
    e.apply(P0, none).is_ok()
}

/// "Whenever Silver Surfer deals combat damage to a player, until the end of
/// your next turn, target creature attacks that player each combat if able."
#[test]
fn the_target_attacks_in_the_next_turn_and_not_later() {
    let mut e = kit::game_now(SEED, &[SURFER, BEARS], &[], &[], &[]);
    let [surfer, bears] = [SURFER, BEARS].map(|card| kit::obj(&e, P0, card));
    kit::attackers_offered(&mut e);
    let attackers = vec![(surfer, Defender::Player(P1))];
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[bears], &[]);
    kit::next_main(&mut e, P1);
    kit::next_main(&mut e, P0);
    assert!(!may_stay_home(&mut e), "they have to attack");
    let attackers = vec![(bears, Defender::Player(P1))];
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    kit::next_main(&mut e, P1);
    kit::next_main(&mut e, P0);
    assert!(may_stay_home(&mut e), "it has ended");
}
