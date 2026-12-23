//! Taste of Paradise: {1}{G} paid any number of times, 3 more life each time.

use super::*;
use baylee_card_testkit::card_tests::cost_kit as pay;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::P0;

fn card() -> CardIndex {
    card_index("c9a20d03-b90a-43df-8ab4-ff0b38c90a08")
}

/// "You may pay {1}{G} any number of times. You gain 3 life plus an
/// additional 3 life for each additional {1}{G} you paid."
#[test]
fn paid_twice_it_gains_nine() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Green, 8)]);
    let before = kit::life(&e, P0);
    let spell = pay::cast_as(&mut e, P0, card(), CastModeKind::Normal);
    let (asked, _, count) = pay::number(&e);
    assert_eq!(
        (asked, count),
        (P0, (0, 2)),
        "eight mana pay for it and twice {{1}}{{G}}"
    );
    pay::say(&mut e, 2);
    pay::is_cast(&e, P0, spell);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P0), before + 9);
}

/// Not paid at all it gains 3, and with no mana to spare nothing is asked.
#[test]
fn unpaid_it_gains_three() {
    for mana in [6, 4] {
        let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
        kit::float(&mut e, P0, &[(ManaColor::Green, mana)]);
        let before = kit::life(&e, P0);
        pay::cast_as(&mut e, P0, card(), CastModeKind::Normal);
        if mana == 6 {
            pay::say(&mut e, 0);
        }
        kit::settle(&mut e);
        assert_eq!(kit::life(&e, P0), before + 3);
    }
}

/// With lands still untapped the number is open: the mana is made after it
/// is announced (CR 601.2b, 601.2g).
#[test]
fn lands_pay_for_it_after_the_number() {
    let board = [forest(); 6];
    let mut e = kit::game_now(SEED, &board, &[], &[card()], &[]);
    let before = kit::life(&e, P0);
    pay::cast_as(&mut e, P0, card(), CastModeKind::Normal);
    pay::say(&mut e, 1);
    for land in all_on_battlefield(&e, P0, forest()) {
        activate(&mut e, P0, land, 0);
    }
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P0), before + 6);
}

/// Rules revision 5: once at most, as a kicker.
#[test]
fn before_revision_six_it_was_paid_once() {
    let mut e = kit::game_at(5, SEED, &[], &[], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Green, 8)]);
    let before = kit::life(&e, P0);
    pay::cast_as(&mut e, P0, card(), CastModeKind::Kicked(1));
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P0), before + 6);
}
