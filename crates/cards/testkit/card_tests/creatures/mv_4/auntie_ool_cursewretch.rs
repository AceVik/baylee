//! Auntie Ool: every curse is a card or a life.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const OOL: CardIndex = index::AUNTIE_OOL_CURSEWRETCH;
const BEARS: CardIndex = index::GRIZZLY_BEARS;
const ELVES: CardIndex = index::LLANOWAR_ELVES;
const INSTILL: CardIndex = index::INSTILL_INFECTION;

/// "Whenever one or more -1/-1 counters are put on a creature, draw a card if
/// you control that creature. If you don't control it, its controller loses 1
/// life", also when the creature dies of it before the ability resolves.
#[test]
fn a_counter_is_a_card_for_yours_and_a_life_for_theirs() {
    for victim in [BEARS, ELVES] {
        let mut e = kit::game_now(SEED, &[OOL, victim], &[victim], &[INSTILL, INSTILL], &[]);
        for (seat, drawn, life) in [(P0, 2, 20), (P1, 1, 19)] {
            let (hand, target) = (kit::cards_in_hand(&e, P0), kit::obj(&e, seat, victim));
            kit::float(&mut e, P0, &[(ManaColor::Black, 4)]);
            kit::cast_at(&mut e, P0, INSTILL, &[target], &[]);
            kit::settle(&mut e);
            // The instant itself draws a card and left the hand.
            assert_eq!(kit::cards_in_hand(&e, P0), hand - 1 + drawn);
            assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (20, life));
        }
    }
}

/// "Ward—Blight 2": the price is two -1/-1 counters on a creature of the
/// player who aims at her.
#[test]
fn whoever_aims_at_her_curses_a_creature_of_their_own() {
    for pays in [true, false] {
        let mut e = kit::game_now(
            SEED,
            &[OOL],
            &[index::CRAW_WURM],
            &[],
            &[index::LIGHTNING_BOLT],
        );
        let (ool, wurm) = (kit::obj(&e, P0, OOL), kit::obj(&e, P1, index::CRAW_WURM));
        kit::to_step(&mut e, P1, Step::Upkeep);
        kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
        kit::announce(&mut e, P1, index::LIGHTNING_BOLT, 0, 0, &[ool], &[]);
        assert_eq!(kit::until_asked(&mut e), P1);
        kit::yes_no(&mut e, pays);
        kit::drive(&mut e, &[wurm], true, 0);
        pass_until(&mut e, stack_is_empty);
        assert_eq!(kit::damage_on(&e, ool), if pays { 3 } else { 0 });
        assert_eq!(pt(&e, wurm), if pays { (4, 2) } else { (6, 4) });
    }
}
