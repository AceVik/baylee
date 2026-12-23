//! Sparring Dummy: a card into the graveyard, and something for its kind.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

const DUMMY: CardIndex = index::SPARRING_DUMMY;
const LESSON: CardIndex = index::WATERBENDER_S_RESTORATION;

/// "{T}: Mill a card. You may put a land card milled this way into your hand.
/// You gain 2 life if a Lesson card is milled this way."
#[test]
fn a_land_may_be_kept_and_a_lesson_is_two_life() {
    for (top, land, life) in [
        (index::ISLAND, true, 20),
        (LESSON, false, 22),
        (index::CRAW_WURM, false, 20),
    ] {
        let mut e = kit::game_now(SEED, &[DUMMY], &[], &[top], &[]);
        let card = kit::put_on_top(&mut e, P0, top);
        let dummy = kit::obj(&e, P0, DUMMY);
        e.apply(
            P0,
            PlayerAction::ActivateAbility {
                source: dummy,
                ability_index: 0,
            },
        )
        .unwrap();
        pass_until(&mut e, |e| {
            stack_is_empty(e) || matches!(e.pending(), Pending::ChooseCards { .. })
        });
        assert_eq!(matches!(e.pending(), Pending::ChooseCards { .. }), land);
        if land {
            kit::choose(&mut e, &[card]);
        }
        pass_until(&mut e, stack_is_empty);
        assert_eq!(
            kit::zone_of(&e, card),
            if land { Zone::Hand } else { Zone::Graveyard }
        );
        assert_eq!(kit::life(&e, P0), life);
    }
}
