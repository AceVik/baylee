//! Vampire Scrivener: a counter for each gain and each loss of life in its
//! controller's turn, and what one gain or loss is when several sources deal
//! damage at once.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const SCRIVENER: CardIndex = index::VAMPIRE_SCRIVENER;
const WARCHIEF: CardIndex = index::VENGEFUL_WARCHIEF;

/// Two creatures `attacker` attack beside `board`. The +1/+1 counters after it
/// on `P0`'s Scrivener and on the Warchief of `P1`.
fn after_two_attack(revision: u16, attacker: CardIndex, board: &[CardIndex]) -> (u16, u16) {
    let mut mine = vec![SCRIVENER, attacker, attacker];
    mine.extend(board);
    let mut e = kit::game_at(revision, SEED, &mine, &[WARCHIEF], &[], &[]);
    let [scrivener, warchief] =
        [(P0, SCRIVENER), (P1, WARCHIEF)].map(|(seat, card)| kit::obj(&e, seat, card));
    let attackers: Vec<_> = kit::attackers_offered(&mut e)
        .into_iter()
        .filter(|id| *id != scrivener)
        .map(|id| (id, Defender::Player(P1)))
        .collect();
    assert_eq!(attackers.len(), 2);
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    pass_until(&mut e, |e| e.state().turn.phase == Phase::SecondMain);
    assert_eq!(kit::life(&e, P1), 16);
    [scrivener, warchief]
        .map(|id| {
            let counters = &e.state().object(id).unwrap().counters;
            counters.get(baylee_cards_dsl::CounterKind::P1P1)
        })
        .into()
}

/// Exquisite Blood, "Whenever an opponent loses life, you gain that much
/// life.": the damage of both attackers is one loss, and so one gain. Below
/// rules revision 6 it was two. "For the first time each turn" is once either
/// way.
#[test]
fn two_attackers_take_life_once() {
    for (revision, gains) in [(5, 2), (6, 1)] {
        let blood = [index::EXQUISITE_BLOOD];
        let counters = after_two_attack(revision, index::GRIZZLY_BEARS, &blood);
        assert_eq!(counters, (gains, 1), "revision {revision}");
    }
}

/// Two creatures with lifelink are two gains of life (CR 702.15e), before the
/// revision and after it. Beside them Exquisite Blood sees one loss of all the
/// damage: a third gain, where it was a third and a fourth.
#[test]
fn two_with_lifelink_give_life_twice() {
    for (revision, watched) in [(5, 4), (6, 3)] {
        for (board, gains) in [(&[][..], 2), (&[index::EXQUISITE_BLOOD], watched)] {
            let counters = after_two_attack(revision, index::VAMPIRE_NIGHTHAWK, board);
            assert_eq!(counters, (gains, 1), "revision {revision}");
        }
    }
}
