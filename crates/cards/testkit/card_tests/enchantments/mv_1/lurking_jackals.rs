//! Lurking Jackals: it wakes when an opponent, and not its controller, is down to 10.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("e9e5e17a-95fc-41b7-af4f-aec4802960a0")
}

/// "When an opponent has 10 or less life, if this permanent is an enchantment, it becomes a 3/2
/// Jackal creature."
#[test]
fn ten_life_of_an_opponent_makes_it_a_creature() {
    let bolt = index::LIGHTNING_BOLT;
    for (seat, before, wakes) in [(P1, 13, true), (P1, 14, false), (P0, 13, false)] {
        let mut e = kit::game_now(SEED, &[card()], &[], &[bolt], &[]);
        let jackals = kit::obj(&e, P0, card());
        e.dev_state_mut(P0).unwrap().players[usize::from(seat.get())].life = before;
        kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
        kit::cast_at(&mut e, P0, bolt, &[], &[seat]);
        let types = e.state().object(jackals).unwrap().characteristics().types;
        assert_eq!(types.contains(TypeSet::CREATURE), wakes);
        if wakes {
            assert_eq!(pt(&e, jackals), (3, 2));
            assert!(!types.contains(TypeSet::ENCHANTMENT));
        }
    }
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
