//! Grip of Amnesia: a whole graveyard for the spell, and a card either way.

use super::*;
use baylee_card_testkit::card_tests::cost_kit as pay;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("0144d9bb-d3cb-4c23-b133-6653d7c3a76d")
}

/// "Counter target spell unless its controller exiles all cards from their
/// graveyard. Draw a card."
#[test]
fn the_whole_graveyard_saves_the_spell_and_a_card_is_drawn() {
    let bolt = lightning_bolt();
    for (yes, life) in [(true, 17), (false, 20)] {
        let mut e = kit::game_now(SEED, &[], &[], &[card()], &[bolt]);
        let two = [
            kit::into_graveyard(&mut e, P1, forest()),
            kit::into_graveyard(&mut e, P1, gray_ogre()),
        ];
        let mine = kit::into_graveyard(&mut e, P0, forest());
        pay::priority_to(&mut e, P1);
        kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
        cast_with_floating(&mut e, P1, bolt);
        kit::aim(&mut e, &[], &[P0]);
        let target = on_stack(&e, bolt).unwrap();
        pay::priority_to(&mut e, P0);
        kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
        cast_with_floating(&mut e, P0, card());
        kit::aim(&mut e, &[target], &[]);
        assert_eq!(kit::until_asked(&mut e), P1);
        kit::yes_no(&mut e, yes);
        kit::settle(&mut e);
        assert_eq!(kit::life(&e, P0), life);
        let gone = if yes { Zone::Exile } else { Zone::Graveyard };
        assert!(two.iter().all(|id| kit::zone_of(&e, *id) == gone));
        assert_eq!(
            kit::zone_of(&e, target),
            Zone::Graveyard,
            "the spell was not there yet"
        );
        assert_eq!(
            kit::zone_of(&e, mine),
            Zone::Graveyard,
            "their graveyard, not mine"
        );
        assert_eq!(kit::cards_in_hand(&e, P0), 1, "a card either way");
    }
}
