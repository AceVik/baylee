//! Trophy Hunter — {2}{G} — Creature — Human Archer (2/3)
//! "{1}{G}: This creature deals 1 damage to target creature with flying.
//!  Whenever a creature with flying dealt damage by this creature this turn dies,
//!  put a +1/+1 counter on this creature."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn trophy_hunter() -> CardIndex {
    card_index("d2c68c15-761e-4aea-89d8-f7fe8f44905c")
}

#[test]
fn trophy_hunter_pings_flier_and_gains_p1p1_counter_when_that_flier_dies() {
    let mut e = lk::game(
        50,
        &[trophy_hunter()],
        &[wind_drake(), grizzly_bears()],
        &[],
        &[],
    );
    let hunter = lk::obj(&e, lk::P0, trophy_hunter());
    let drake = lk::obj(&e, lk::P1, wind_drake());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
    );
    activate(&mut e, lk::P0, trophy_hunter(), 0);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected flier target prompt, got {:?}", e.pending());
    };
    assert!(options.contains(&drake));
    assert!(!options.contains(&bears));
    lk::aim(&mut e, &[drake], &[]);
    lk::settle(&mut e);
    assert_eq!(lk::damage_on(&e, drake), 1);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
    );
    lk::use_ability(&mut e, lk::P0, trophy_hunter(), 0, &[drake], &[]);
    assert!(in_graveyard(&e, lk::P1, wind_drake()).is_some());
    assert_eq!(counters_on(&e, hunter, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, hunter), (3, 4));
}
