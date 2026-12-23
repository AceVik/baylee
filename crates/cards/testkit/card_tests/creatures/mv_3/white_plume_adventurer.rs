//! White Plume Adventurer — {2}{W} — Creature — Orc Cleric (3/3)
//! One creature untaps in their upkeep, or all of them after a dungeon.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("51f091a7-9b0b-4362-8e9c-c174752f369b")
}

/// "When this creature enters, you take the initiative."
#[test]
fn it_takes_the_initiative() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    let mana = [(ManaColor::White, 1), (ManaColor::Colorless, 2)];
    kit::float(&mut e, P0, &mana);
    cast_with_floating(&mut e, P0, card());
    kit::resolve_with(&mut e, &[]);
    assert_eq!(e.state().initiative, Some(P0));
}

/// "At the beginning of each opponent's upkeep, untap a creature you control.
/// If you've completed a dungeon, untap all creatures you control instead."
#[test]
fn it_untaps_one_creature_or_all_of_them_after_a_dungeon() {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    for completed in [0, 1] {
        let mut e = kit::game_now(SEED, &[card(), bears, giant], &[], &[], &[]);
        let state = e.dev_state_mut(P0).expect("the harness may set up");
        state.players[0].dungeons_completed = completed;
        let [adventurer, small, big] = [card(), bears, giant].map(|c| kit::obj(&e, P0, c));
        kit::attack(&mut e, &[small, big]);
        if completed == 0 {
            let (player, offer) = kit::card_choice(&mut e);
            assert_eq!(player, P0);
            assert_eq!(offer.len(), 3);
            assert!(offer.contains(&adventurer), "an untapped one may be named");
            kit::choose(&mut e, &[big]);
        }
        kit::to_step(&mut e, P1, Step::Draw);
        assert!(!kit::tapped(&e, big));
        assert_eq!(kit::tapped(&e, small), completed == 0);
    }
}

/// "Each opponent's upkeep": its controller's own brings no trigger.
#[test]
fn its_controllers_own_upkeep_brings_no_trigger() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[card(), bears], &[], &[], &[]);
    let small = kit::obj(&e, P0, bears);
    kit::card_choice(&mut e);
    assert_eq!(e.state().turn.active, P1);
    kit::choose(&mut e, &[small]);
    kit::to_step(&mut e, P1, Step::Draw);
    kit::to_step(&mut e, P0, Step::Upkeep);
    assert!(stack_is_empty(&e), "nothing to untap with");
}

/// Until rules revision 5 the card was a stub: a game below 6 plays it as a
/// creature that says nothing (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_gives_no_initiative() {
    let mut e = kit::game_at(5, SEED, &[], &[], &[card()], &[]);
    let mana = [(ManaColor::White, 1), (ManaColor::Colorless, 2)];
    kit::float(&mut e, P0, &mana);
    cast_with_floating(&mut e, P0, card());
    kit::settle(&mut e);
    assert!(on_battlefield(&e, P0, card()).is_some());
    assert_eq!(e.state().initiative, None);
}
