//! Tempt with Bunnies: a card and a Rabbit, for each opponent who wants them
//! too and once more for each who did.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const TEMPT: CardIndex = index::TEMPT_WITH_BUNNIES;
const RECALL: CardIndex = index::ANCESTRAL_RECALL;
const SPIRIT: CardIndex = index::SPIRIT_OF_THE_LABYRINTH;

/// What came of it: whether `P1` was asked, and the Rabbits and the cards in
/// hand of both.
type Outcome = (bool, [usize; 2], [usize; 2]);

/// `P1` draws off an Ancestral Recall, and then Tempt with Bunnies resolves
/// beside `board`; `yes` is the answer of `P1`, if they are asked.
fn tempt(revision: u16, board: &[CardIndex], yes: bool) -> Outcome {
    let mut e = kit::game_at(revision, SEED, board, &[], &[TEMPT, RECALL], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, P0, RECALL);
    kit::aim_player(&mut e, P1);
    kit::settle(&mut e);
    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    cast_with_floating(&mut e, P0, TEMPT);
    pass_until(&mut e, |e| {
        stack_is_empty(e) || matches!(e.pending(), Pending::YesNo { .. })
    });
    let asked = matches!(e.pending(), Pending::YesNo { player: P1, .. });
    if asked {
        kit::yes_no(&mut e, yes);
        kit::settle(&mut e);
    }
    let rabbits = |seat| {
        let there = e.state().zones.list(ZoneLocation::Battlefield).iter();
        there
            .filter_map(|id| e.state().object(*id))
            .filter(|it| it.controller == seat && it.card.is_none())
            .count()
    };
    let hands = [P0, P1].map(|seat| kit::cards_in_hand(&e, seat));
    (asked, [P0, P1].map(rabbits), hands)
}

/// "Draw a card and create a Rabbit. Then each opponent may draw a card and
/// create a Rabbit. For each opponent who does, you draw a card and you create
/// a Rabbit."
#[test]
fn an_offer_taken_pays_both() {
    assert_eq!(tempt(6, &[], true), (true, [2, 1], [2, 4]));
    assert_eq!(tempt(6, &[], false), (true, [1, 0], [1, 3]));
}

/// Nobody can choose to draw who may not (CR 121.3): under Spirit of the
/// Labyrinth `P1` had the card of the turn and is not asked. A game below
/// rules revision 6 asked them all the same.
#[test]
fn who_may_not_draw_is_not_asked() {
    assert_eq!(tempt(6, &[SPIRIT], true), (false, [1, 0], [1, 1]));
    assert_eq!(tempt(5, &[SPIRIT], true), (true, [2, 1], [1, 1]));
}
