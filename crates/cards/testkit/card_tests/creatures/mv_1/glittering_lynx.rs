//! Glittering Lynx: no damage reaches it until somebody pays for it to.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("890ffe31-642f-46e3-9f09-c744351653b5")
}

/// "Prevent all damage that would be dealt to this creature. {2}: Until end of turn, this creature
/// loses [that ability]. Any player may activate this ability."
#[test]
fn damage_reaches_it_only_after_any_player_paid() {
    let bolt = index::LIGHTNING_BOLT;
    let mut e = kit::game_now(SEED, &[card()], &[], &[bolt, bolt], &[]);
    let cat = kit::obj(&e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    kit::cast_at(&mut e, P0, bolt, &[cat], &[]);
    assert_eq!(kit::zone_of(&e, cat), Zone::Battlefield);
    assert_eq!(kit::damage_on(&e, cat), 0, "all of it is prevented");

    kit::float(&mut e, P1, &[(ManaColor::Green, 2)]);
    kit::pass_once(&mut e);
    e.apply(
        P1,
        PlayerAction::ActivateAbility {
            source: cat,
            ability_index: 1,
        },
    )
    .expect("an opponent may activate it");
    kit::settle(&mut e);
    kit::cast_at(&mut e, P0, bolt, &[cat], &[]);
    assert_eq!(kit::zone_of(&e, cat), Zone::Graveyard, "the shield is gone");
}

/// "Until end of turn": the next turn the damage is prevented again.
#[test]
fn the_shield_is_back_the_next_turn() {
    let bolt = index::LIGHTNING_BOLT;
    let mut e = kit::game_now(SEED, &[card()], &[], &[bolt], &[]);
    let cat = kit::obj(&e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    kit::use_ability(&mut e, P0, card(), 1, &[], &[]);
    kit::next_main(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, bolt, &[cat], &[]);
    assert_eq!(kit::zone_of(&e, cat), Zone::Battlefield);
    assert_eq!(kit::damage_on(&e, cat), 0);
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
