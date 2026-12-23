//! Mundungu: a mana and a life, both of them, or the spell is gone.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("3fb4161d-a5b9-411d-942c-2fdb039e7bde")
}

/// "{T}: Counter target spell unless its controller pays {1} and 1 life."
#[test]
fn the_caster_pays_mana_and_life_or_loses_the_spell() {
    for pays in [true, false] {
        let bears = index::GRIZZLY_BEARS;
        let mut e = kit::game_now(SEED, &[card()], &[], &[], &[bears]);
        kit::next_main(&mut e, P1);
        kit::float(&mut e, P1, &[(ManaColor::Green, 3)]);
        cast_with_floating(&mut e, P1, bears);
        let spell = *e.state().zones.list(ZoneLocation::Stack).last().unwrap();
        kit::pass_once(&mut e);
        activate(&mut e, P0, card(), 0);
        kit::aim(&mut e, &[spell], &[]);

        assert_eq!(kit::until_asked(&mut e), P1);
        kit::yes_no(&mut e, pays);
        kit::settle(&mut e);
        assert_eq!(on_battlefield(&e, P1, bears).is_some(), pays);
        assert_eq!(kit::life(&e, P1), if pays { 19 } else { 20 });
        assert_eq!(kit::pool_total(&e, P1), if pays { 0 } else { 1 });
    }
}

/// Mana without the life is no payment.
#[test]
fn a_caster_without_the_mana_loses_the_spell_and_no_life() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[bears]);
    kit::next_main(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut e, P1, bears);
    let spell = *e.state().zones.list(ZoneLocation::Stack).last().unwrap();
    kit::pass_once(&mut e);
    activate(&mut e, P0, card(), 0);
    kit::aim(&mut e, &[spell], &[]);
    assert_eq!(kit::until_asked(&mut e), P1);
    kit::yes_no(&mut e, true);
    kit::settle(&mut e);
    assert_eq!(on_battlefield(&e, P1, bears), None);
    assert_eq!(kit::life(&e, P1), 20);
}

/// Until rules revision 5 the mana alone was the price
/// (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_asks_for_mana_only() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_at(5, SEED, &[card()], &[], &[], &[bears]);
    kit::next_main(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Green, 3)]);
    cast_with_floating(&mut e, P1, bears);
    let spell = *e.state().zones.list(ZoneLocation::Stack).last().unwrap();
    kit::pass_once(&mut e);
    activate(&mut e, P0, card(), 0);
    kit::aim(&mut e, &[spell], &[]);
    assert_eq!(kit::until_asked(&mut e), P1);
    kit::yes_no(&mut e, true);
    kit::settle(&mut e);
    assert!(on_battlefield(&e, P1, bears).is_some());
    assert_eq!((kit::life(&e, P1), kit::pool_total(&e, P1)), (20, 0));
}
