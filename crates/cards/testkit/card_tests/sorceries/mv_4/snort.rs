//! Snort: a new hand for everyone who gives theirs up, and 5 damage to each
//! opponent who did.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const RECALL: CardIndex = index::ANCESTRAL_RECALL;
const SPIRIT: CardIndex = index::SPIRIT_OF_THE_LABYRINTH;

/// `P1` draws off an Ancestral Recall, and then Snort resolves beside `board`:
/// who is asked, each of whom answers as `yes` says for their seat.
fn snort(
    revision: u16,
    board: &[CardIndex],
    yes: [bool; 2],
) -> (Vec<PlayerId>, Engine<RegistryLookup>) {
    let hand = [index::SNORT, RECALL, index::GRIZZLY_BEARS];
    let mut e = kit::game_at(revision, SEED, board, &[], &hand, &[]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, P0, RECALL);
    kit::aim_player(&mut e, P1);
    kit::settle(&mut e);
    kit::float(&mut e, P0, &[(ManaColor::Red, 4)]);
    cast_with_floating(&mut e, P0, index::SNORT);
    let mut asked = Vec::new();
    loop {
        pass_until(&mut e, |e| {
            stack_is_empty(e) || matches!(e.pending(), Pending::YesNo { .. })
        });
        let Pending::YesNo { player, .. } = *e.pending() else {
            return (asked, e);
        };
        asked.push(player);
        kit::yes_no(&mut e, yes[usize::from(player.get())]);
    }
}

fn hands(e: &Engine<RegistryLookup>) -> [usize; 2] {
    [P0, P1].map(|seat| kit::cards_in_hand(e, seat))
}

/// "Each player may discard their hand and draw five cards. Then Snort deals 5
/// damage to each opponent who discarded their hand this way."
#[test]
fn a_new_hand_costs_an_opponent_five() {
    let (asked, e) = snort(6, &[], [true, true]);
    assert_eq!(asked, [P0, P1]);
    assert_eq!(hands(&e), [5, 5]);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (20, 15));
    let (asked, e) = snort(6, &[], [true, false]);
    assert_eq!(asked, [P0, P1]);
    assert_eq!(hands(&e), [5, 3], "a no keeps the hand");
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (20, 20));
}

/// Nobody can choose to draw five cards who may draw one a turn (CR 121.2b,
/// 121.3): under Spirit of the Labyrinth neither the player who had theirs nor
/// the one who did not is asked. A game below rules revision 6 asked both.
#[test]
fn who_may_not_draw_is_not_asked() {
    let (asked, e) = snort(6, &[SPIRIT], [true, true]);
    assert_eq!(asked, []);
    assert_eq!((hands(&e), kit::life(&e, P1)), ([1, 1], 20));
    let (asked, e) = snort(5, &[SPIRIT], [true, true]);
    assert_eq!(asked, [P0, P1]);
    assert_eq!((hands(&e), kit::life(&e, P1)), ([1, 0], 15));
}
