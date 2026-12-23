//! Shakedown Heavy — {2}{B} — Creature — Ogre Warrior (6/4)
//! The defending player may buy it off with a card.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("77b24f10-93af-44b9-af78-3a2f5ab32251")
}

/// "Whenever this creature attacks, defending player may have you draw a card.
/// If they do, untap this creature and remove it from combat."
#[test]
fn the_defending_player_takes_the_blow_or_gives_you_a_card() {
    for bought in [true, false] {
        let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
        let (heavy, before) = (kit::obj(&e, P0, card()), kit::life(&e, P1));
        assert!(keywords(&e, heavy).contains(KeywordSet::MENACE));
        let held = kit::cards_in_hand(&e, P0);
        kit::attackers_offered(&mut e);
        let attackers = vec![(heavy, Defender::Player(P1))];
        e.apply(P0, PlayerAction::DeclareAttackers { attackers })
            .unwrap();
        assert!(kit::tapped(&e, heavy));
        assert_eq!(kit::until_asked(&mut e), P1);
        kit::yes_no(&mut e, bought);
        kit::through_combat(&mut e);
        assert_eq!(kit::tapped(&e, heavy), !bought);
        assert_eq!(kit::cards_in_hand(&e, P0), held + usize::from(bought));
        let dealt = if bought { 0 } else { 6 };
        assert_eq!(kit::life(&e, P1), before - dealt);
    }
}
