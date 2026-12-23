//! Musician: one song on a creature, dearer with each note, and never twice.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_cards_dsl::counters::MUSIC;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("0d6e9468-adb2-4feb-87cf-9113db8717b1")
}

/// "{T}: Put a music counter on target creature. If it doesn't have "At the beginning of your upkeep,
/// destroy this creature unless you pay {1} for each music counter on it," it gains that ability."
#[test]
fn the_creatures_controller_pays_for_every_note_or_loses_it() {
    for pays in [true, false] {
        let bears = index::GRIZZLY_BEARS;
        let mut e = kit::game_now(SEED, &[card()], &[bears, swamp(), swamp()], &[], &[]);
        let (musician, bear) = (kit::obj(&e, P0, card()), kit::obj(&e, P1, bears));
        for _ in 0..2 {
            kit::use_ability(&mut e, P0, card(), 1, &[bear], &[]);
            e.dev_state_mut(P0).unwrap().set_tapped(musician, false);
            e.refresh_offer();
        }
        let notes = e.state().object(bear).unwrap().counters.get(MUSIC);
        assert_eq!(notes, 2);

        kit::to_step(&mut e, P1, Step::Upkeep);
        kit::float(&mut e, P1, &[(ManaColor::Colorless, 4)]);
        assert_eq!(kit::until_asked(&mut e), P1, "it is the creature's ability");
        kit::yes_no(&mut e, pays);
        kit::settle(&mut e);
        assert_eq!(on_battlefield(&e, P1, bears).is_some(), pays);
        if pays {
            assert_eq!(kit::pool_total(&e, P1), 2, "two notes, one ability");
        }
    }
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
