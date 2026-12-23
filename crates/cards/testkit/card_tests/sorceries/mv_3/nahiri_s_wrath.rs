//! Nahiri's Wrath: the whole mana value of what was thrown away, to each.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("420091b5-b966-4233-877d-e9143481e97e")
}

/// Discards these cards and aims at P1's Air Elemental (4/4) and Craw Wurm
/// (6/4) as far as `aim_at` goes; the damage on each of the two.
fn wrath(discard: &[CardIndex], aim_at: usize) -> [u16; 2] {
    let two = [index::AIR_ELEMENTAL, index::CRAW_WURM];
    let mut hand = vec![card()];
    hand.extend(discard);
    let mut e = kit::game_now(SEED, &[index::GLORIOUS_ANTHEM], &two, &hand, &[]);
    let two = two.map(|c| kit::obj(&e, P1, c));
    let mut left: Vec<_> = discard
        .iter()
        .map(|c| in_hand(&e, P0, *c).unwrap())
        .collect();
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut e, P0, card());
    let x = u32::try_from(discard.len()).unwrap();
    e.apply(P0, PlayerAction::ChooseNumber(x)).unwrap();
    let Pending::ChooseTargets {
        options, min, max, ..
    } = e.pending().clone()
    else {
        panic!("up to X targets, got {:?}", e.pending())
    };
    assert_eq!((min, u32::from(max)), (0, x), "up to X");
    assert_eq!(
        options.len(),
        2,
        "creatures and planeswalkers only: {options:?}"
    );
    kit::aim(&mut e, &two[..aim_at], &[]);
    while let Pending::ChooseCards { max, .. } = e.pending().clone() {
        let now: Vec<_> = left.drain(..usize::from(max)).collect();
        kit::choose(&mut e, &now);
    }
    kit::settle(&mut e);
    two.map(|id| match kit::zone_of(&e, id) {
        Zone::Battlefield => kit::damage_on(&e, id),
        _ => 99,
    })
}

/// Savannah Lions (1) and Grizzly Bears (2) are three damage to each of the
/// two, not split and not one card's own.
#[test]
fn each_target_takes_the_total() {
    let three = [index::SAVANNAH_LIONS, index::GRIZZLY_BEARS];
    assert_eq!(wrath(&three, 2), [3, 3]);
    assert_eq!(wrath(&three, 1), [3, 0], "up to X");
    let six = [index::HILL_GIANT, index::GRIZZLY_BEARS];
    assert_eq!(wrath(&six, 2), [99, 99]);
}
