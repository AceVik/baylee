//! Horn of Plenty: one mana on top of a spell is a card at the end of the turn.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("72d3b499-dbff-4631-b6e3-0a292b39d527")
}

/// "Whenever a player casts a spell, they may pay {1}. If the player does, they draw a card at the
/// beginning of the next end step."
#[test]
fn whoever_cast_the_spell_pays_and_draws_at_the_end_step() {
    for pays in [true, false] {
        let bears = index::GRIZZLY_BEARS;
        let mut e = kit::game_now(SEED, &[card()], &[], &[], &[bears]);
        kit::next_main(&mut e, P1);
        kit::float(&mut e, P1, &[(ManaColor::Green, 3)]);
        cast_with_floating(&mut e, P1, bears);
        assert_eq!(
            kit::until_asked(&mut e),
            P1,
            "the caster, not my horn's side"
        );
        kit::yes_no(&mut e, pays);
        kit::settle(&mut e);
        let (mine, theirs) = (kit::cards_in_hand(&e, P0), kit::cards_in_hand(&e, P1));
        assert_eq!(kit::pool_total(&e, P1), if pays { 0 } else { 1 });

        kit::to_step(&mut e, P1, Step::End);
        kit::settle(&mut e);
        let drawn = usize::from(pays);
        assert_eq!(kit::cards_in_hand(&e, P1), theirs + drawn);
        assert_eq!(kit::cards_in_hand(&e, P0), mine);
    }
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
