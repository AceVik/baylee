//! Liquid Fire: a number between 0 and 5, that much to a creature and the
//! rest to its controller.

use super::*;
use baylee_card_testkit::card_tests::cost_kit as pay;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("867d603d-3aa4-4160-9112-a18f795f3d53")
}

/// "X damage to target creature and 5 minus X damage to that creature's
/// controller, where X is the chosen number."
#[test]
fn the_number_splits_five_damage() {
    for x in [0, 3, 5] {
        let mut e = kit::game_now(SEED, &[], &[index::SERRA_ANGEL], &[card()], &[]);
        let angel = kit::obj(&e, P1, index::SERRA_ANGEL);
        kit::float(&mut e, P0, &[(ManaColor::Red, 6)]);
        let before = kit::life(&e, P1);
        let spell = pay::cast_as(&mut e, P0, card(), CastModeKind::Normal);
        let (asked, _, count) = pay::number(&e);
        assert_eq!((asked, count), (P0, (0, 5)));
        pay::say(&mut e, x);
        kit::aim(&mut e, &[angel], &[]);
        pay::is_cast(&e, P0, spell);
        kit::settle(&mut e);
        assert_eq!(kit::life(&e, P1), before - 5 + i32::try_from(x).unwrap());
        if x == 5 {
            assert_eq!(kit::zone_of(&e, angel), Zone::Graveyard);
        } else {
            assert_eq!(u32::from(kit::damage_on(&e, angel)), x);
        }
    }
}

/// The number costs nothing: six mana are enough whatever it is. The
/// controller of a creature of your own is you.
#[test]
fn your_own_creature_makes_you_the_controller() {
    let mut e = kit::game_now(SEED, &[index::SERRA_ANGEL], &[], &[card()], &[]);
    let angel = kit::obj(&e, P0, index::SERRA_ANGEL);
    kit::float(&mut e, P0, &[(ManaColor::Red, 6)]);
    let (you, they) = (kit::life(&e, P0), kit::life(&e, P1));
    pay::cast_as(&mut e, P0, card(), CastModeKind::Normal);
    pay::say(&mut e, 1);
    kit::aim(&mut e, &[angel], &[]);
    kit::settle(&mut e);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (you - 4, they));
    assert_eq!(kit::damage_on(&e, angel), 1);
}
