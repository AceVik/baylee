//! Ravenloft Adventurer — {3}{B} — Creature — Human Rogue Assassin (3/4)
//! It keeps count of what it killed.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("1822f924-51ba-4f81-92cc-6c5d741a33f9")
}

const HIT: CounterKind = baylee_cards_dsl::counters::HIT;

/// "If a creature an opponent controls would die, instead exile it and put a
/// hit counter on it. Whenever this creature attacks, if you've completed a
/// dungeon, defending player loses 1 life for each card they own in exile with
/// a hit counter on it." Your own creature dies as ever.
#[test]
fn it_counts_the_exiled_ones_after_a_dungeon() {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    for completed in [0, 1] {
        let mut e = kit::game_now(SEED, &[card(), bears], &[bears, giant], &[], &[]);
        let state = e.dev_state_mut(P0).expect("the harness may set up");
        state.players[0].dungeons_completed = completed;
        let (hunter, mine) = (kit::obj(&e, P0, card()), kit::obj(&e, P0, bears));
        let theirs = [bears, giant].map(|c| kit::obj(&e, P1, c));
        for id in [mine, theirs[0], theirs[1]] {
            kill(&mut e, id);
        }
        assert_eq!(kit::zone_of(&e, mine), Zone::Graveyard);
        for id in theirs {
            assert_eq!(kit::zone_of(&e, id), Zone::Exile);
            assert_eq!(counters_on(&e, id, HIT), 1);
        }
        let before = kit::life(&e, P1);
        kit::attack(&mut e, &[hunter]);
        let lost = if completed == 0 { 0 } else { 2 };
        assert_eq!(kit::life(&e, P1), before - lost);
        kit::through_combat(&mut e);
        assert_eq!(kit::life(&e, P1), before - lost - 3);
    }
}

/// "When this creature enters, you take the initiative."
#[test]
fn it_takes_the_initiative() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    let mana = [(ManaColor::Black, 1), (ManaColor::Colorless, 3)];
    kit::float(&mut e, P0, &mana);
    cast_with_floating(&mut e, P0, card());
    kit::resolve_with(&mut e, &[]);
    assert_eq!(e.state().initiative, Some(P0));
}
