//! Orcish Mine: tapping the land burns the fuse, the last counter blows it up.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_cards_dsl::counters::ORE;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("a6bfa03e-6317-4550-960b-fbd2a30e521f")
}

/// "At the beginning of your upkeep and whenever enchanted land becomes tapped, remove an ore
/// counter from this Aura. When the last ore counter is removed from this Aura, destroy enchanted
/// land and this Aura deals 2 damage to that land's controller."
#[test]
fn the_third_counter_destroys_the_land_and_burns_its_controller() {
    let mut e = kit::game_now(SEED, &[], &[swamp()], &[card()], &[]);
    let land = kit::obj(&e, P1, swamp());
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    kit::cast_at(&mut e, P0, card(), &[land], &[]);
    let mine = kit::obj(&e, P0, card());
    let ore = |e: &Engine<RegistryLookup>| e.state().object(mine).unwrap().counters.get(ORE);
    assert_eq!(ore(&e), 3);

    kit::to_step(&mut e, P1, Step::Upkeep);
    assert_eq!(ore(&e), 3, "their upkeep takes nothing off");
    tap_all_mana(&mut e, P1);
    kit::settle(&mut e);
    assert_eq!(ore(&e), 2, "the land was tapped");

    kit::to_step(&mut e, P1, Step::Draw);
    kit::to_step(&mut e, P0, Step::Upkeep);
    kit::settle(&mut e);
    assert_eq!(ore(&e), 1, "my upkeep");

    // Past my upkeep first: P1 gets priority in it too, with the land still tapped.
    kit::to_step(&mut e, P0, Step::Draw);
    kit::to_step(&mut e, P1, Step::Upkeep);
    tap_all_mana(&mut e, P1);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, land), Zone::Graveyard);
    assert_eq!(kit::life(&e, P1), 18);
    assert_eq!(kit::life(&e, P0), 20);
    assert_eq!(kit::zone_of(&e, mine), Zone::Graveyard);
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
