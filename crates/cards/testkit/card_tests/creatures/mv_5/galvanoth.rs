//! Galvanoth: an instant or sorcery on top of the library is cast for nothing
//! in the upkeep.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("0b4fa1ba-9597-4db1-a77c-975ed839f57f")
}

/// "At the beginning of your upkeep, you may look at the top card of your
/// library. You may cast it without paying its mana cost if it's an instant or
/// sorcery spell."
#[test]
fn a_bolt_on_top_is_cast_for_nothing() {
    let bolt = index::LIGHTNING_BOLT;
    let mut e = kit::game_now(SEED, &[card()], &[], &[bolt], &[]);
    let top = kit::put_on_top(&mut e, P0, bolt);
    assert_eq!(kit::until_asked(&mut e), P0);
    assert_eq!(e.state().turn.active, P0);
    kit::yes_no(&mut e, true);
    assert_eq!(kit::card_choice(&mut e), (P0, vec![top]), "you look at it");
    kit::choose(&mut e, &[]);
    assert_eq!(kit::card_choice(&mut e), (P0, vec![top]), "and may cast it");
    kit::choose(&mut e, &[top]);
    kit::aim(&mut e, &[], &[P1]);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), 17);
}

/// A creature card is only looked at.
#[test]
fn a_creature_on_top_stays_there() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[card()], &[], &[bears], &[]);
    let top = kit::put_on_top(&mut e, P0, bears);
    kit::until_asked(&mut e);
    kit::yes_no(&mut e, true);
    assert_eq!(kit::card_choice(&mut e), (P0, vec![top]));
    kit::choose(&mut e, &[]);
    assert!(
        matches!(e.pending(), Pending::Priority { .. }),
        "nothing to cast"
    );
    assert_eq!(kit::top_of(&e, P0, 1), [top]);
}
