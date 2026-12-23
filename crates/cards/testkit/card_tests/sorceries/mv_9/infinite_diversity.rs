//! Infinite Diversity: as many copies as there are kinds of creatures.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

const DIVERSITY: CardIndex = index::INFINITE_DIVERSITY;
const BLESSING: CardIndex = index::CHAPLAIN_S_BLESSING;

/// Casts it with this board, aimed at a Blessing (5 life) in the graveyard.
fn cast(board: &[CardIndex]) -> (Engine<RegistryLookup>, ObjectId, ObjectId) {
    let mut e = kit::game_now(SEED, board, &[], &[DIVERSITY, BLESSING], &[]);
    let blessing = kit::into_graveyard(&mut e, P0, BLESSING);
    let diversity = in_hand(&e, P0, DIVERSITY).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Red, 9)]);
    cast_with_floating(&mut e, P0, DIVERSITY);
    kit::aim(&mut e, &[blessing], &[]);
    (e, diversity, blessing)
}

/// "Copy that card X times, where X is the number of creature types among
/// non-Borg creatures you control. You may cast the copies": a Bear and an Elf
/// Druid are three. A changeling is a Borg as well and counts for nothing.
#[test]
fn three_types_are_three_copies() {
    let board = [
        index::GRIZZLY_BEARS,
        index::LLANOWAR_ELVES,
        index::WOODLAND_CHANGELING,
    ];
    let (mut e, diversity, blessing) = cast(&board);
    for take in [true, false, true] {
        assert_eq!(kit::card_choice(&mut e), (P0, vec![blessing]));
        let copy = if take { vec![blessing] } else { vec![] };
        kit::choose(&mut e, &copy);
    }
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P0), 30);
    assert_eq!(
        [blessing, diversity].map(|id| kit::zone_of(&e, id)),
        [Zone::Exile; 2]
    );
}

/// Without a creature there is no copy; the cards are exiled all the same.
#[test]
fn no_type_is_no_copy() {
    let (mut e, diversity, blessing) = cast(&[]);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P0), 20);
    assert_eq!(
        [blessing, diversity].map(|id| kit::zone_of(&e, id)),
        [Zone::Exile; 2]
    );
}
