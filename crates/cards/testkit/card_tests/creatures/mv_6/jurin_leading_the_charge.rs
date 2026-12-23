//! Jurin: wants to be blocked, and gives every attacker of a player +1/+0 for
//! each creature that player controls.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const BEARS: CardIndex = index::GRIZZLY_BEARS;
const GIANT: CardIndex = index::HILL_GIANT;
const ELVES: CardIndex = index::LLANOWAR_ELVES;
const JACE: CardIndex = index::JACE_BELEREN;

fn card() -> CardIndex {
    card_index("de384867-8bb4-4edf-b542-970538718fdd")
}

/// "Each creature you control attacking a player gets +1/+0 until end of turn
/// for each creature that player controls": Jurin itself and the Elves, not
/// the Bears that attack a planeswalker, nor the Giant that stays home. The
/// number is fixed as the ability resolves.
#[test]
fn attackers_of_a_player_grow_with_that_players_creatures() {
    let bolt = index::LIGHTNING_BOLT;
    let mut e = kit::game_now(
        SEED,
        &[card(), ELVES, BEARS, GIANT],
        &[GIANT, ELVES, JACE],
        &[bolt],
        &[],
    );
    let mine = |e: &Engine<RegistryLookup>, c| kit::obj(e, P0, c);
    kit::attackers_offered(&mut e);
    let attackers = vec![
        (mine(&e, card()), Defender::Player(P1)),
        (mine(&e, ELVES), Defender::Player(P1)),
        (
            mine(&e, BEARS),
            Defender::Planeswalker(kit::obj(&e, P1, JACE)),
        ),
    ];
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .expect("Jurin has haste and the others were there");
    kit::settle(&mut e);
    let powers =
        |e: &Engine<RegistryLookup>| [card(), ELVES, BEARS, GIANT].map(|c| power_of(e, mine(e, c)));
    let grown = [Some(4 + 2), Some(1 + 2), Some(2), Some(3)];
    assert_eq!(powers(&e), grown);
    let victim = kit::obj(&e, P1, ELVES);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, bolt, &[victim], &[]);
    assert_eq!(kit::zone_of(&e, victim), Zone::Graveyard);
    assert_eq!(powers(&e), grown, "counted once");
}

/// "Jurin must be blocked if able."
#[test]
fn a_creature_that_can_block_it_does() {
    let mut e = kit::game_now(SEED, &[card(), BEARS], &[GIANT], &[], &[]);
    let (jurin, bears) = (kit::obj(&e, P0, card()), kit::obj(&e, P0, BEARS));
    let giant = kit::obj(&e, P1, GIANT);
    kit::must_be_blocked(&mut e, jurin, bears, giant);
}

/// Haste: cast this turn, it attacks this turn.
#[test]
fn it_attacks_the_turn_it_is_cast() {
    let mut e = kit::game_now(SEED, &[BEARS], &[], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 6)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    let jurin = kit::obj(&e, P0, card());
    assert!(kit::attackers_offered(&mut e).contains(&jurin));
}
