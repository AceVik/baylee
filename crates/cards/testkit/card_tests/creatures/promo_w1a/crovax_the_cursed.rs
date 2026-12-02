//! `cards/creatures/promo_w1a/crovax_the_cursed.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn crovax_the_cursed() -> CardIndex {
    card_index("e1b74ef7-ab6b-4d40-8087-3f3a448b7e0a")
}

/// Crovax the Cursed ({2}{B}{B} 0/0 Legendary Vampire Noble):
/// "Crovax enters with four +1/+1 counters on it.
/// At the beginning of your upkeep, you may sacrifice a creature. If you do,
/// put a +1/+1 counter on Crovax. If you don't, remove a +1/+1 counter from
/// Crovax.
/// {B}: Crovax gains flying until end of turn."
#[test]
fn crovax_the_cursed_enters_with_four_counters_gains_flying_and_tracks_upkeep_sacrifice() {
    let mut e = lk::game(SEED, &[llanowar_elves()], &[], &[crovax_the_cursed()], &[]);
    let elf = lk::obj(&e, lk::P0, llanowar_elves());

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 4)]);
    cast_with_floating(&mut e, lk::P0, crovax_the_cursed());
    lk::settle(&mut e);

    let crovax = lk::obj(&e, lk::P0, crovax_the_cursed());
    assert_eq!(counters_on(&e, crovax, CounterKind::P1P1), 4);
    assert_eq!(pt(&e, crovax), (4, 4));
    assert!(!keywords(&e, crovax).contains(KeywordSet::FLYING));

    // "{B}: Crovax gains flying until end of turn."
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 1)]);
    lk::use_ability(&mut e, lk::P0, crovax_the_cursed(), 0, &[], &[]);
    assert!(keywords(&e, crovax).contains(KeywordSet::FLYING));

    // Flying wears off after the turn ends.
    reach_their_main_phase(&mut e, lk::P1);
    assert!(!keywords(&e, crovax).contains(KeywordSet::FLYING));

    // Turn 3 upkeep: sacrifice Llanowar Elves -> gains a +1/+1 counter (5/5).
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        panic!("expected sacrifice choice, got {:?}", e.pending());
    };
    assert!(options.contains(&elf));
    e.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![elf] })
        .unwrap();
    lk::settle(&mut e);
    assert!(in_graveyard(&e, lk::P0, llanowar_elves()).is_some());
    assert_eq!(counters_on(&e, crovax, CounterKind::P1P1), 5);
    assert_eq!(pt(&e, crovax), (5, 5));

    // Turn 5 upkeep: decline sacrifice -> loses a +1/+1 counter (4/4).
    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);
    assert_eq!(counters_on(&e, crovax, CounterKind::P1P1), 4);
    assert_eq!(pt(&e, crovax), (4, 4));
}
