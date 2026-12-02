//! `cards/sets/2008/src/eve/aerie_ouphes.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn aerie_ouphes() -> CardIndex {
    card_index("70cdd24a-8dc5-47b5-8729-9ebf486f4821")
}

#[test]
fn aerie_ouphes_sacrifices_to_shoot_flyer_persists_once_and_shoots_smaller() {
    let mut e = lk::game(
        SEED,
        &[aerie_ouphes()],
        &[serra_angel(), grizzly_bears()],
        &[],
        &[],
    );
    let angel = lk::obj(&e, lk::P1, serra_angel());
    let bear = lk::obj(&e, lk::P1, grizzly_bears());

    // First sacrifice: 3 damage to 4/4 Angel, Persist returns Ouphes as 2/2.
    activate(&mut e, lk::P0, aerie_ouphes(), 0);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&angel));
    assert!(!options.contains(&bear), "non-flyer invalid target");
    lk::aim(&mut e, &[angel], &[]);
    lk::settle(&mut e);

    assert_eq!(lk::damage_on(&e, angel), 3);
    let persisted = on_battlefield(&e, lk::P0, aerie_ouphes()).unwrap();
    assert_eq!(counters_on(&e, persisted, CounterKind::M1M1), 1);
    assert_eq!(pt(&e, persisted), (2, 2));

    // Second sacrifice: deals 2 damage to finish Serra Angel, does not persist again.
    lk::use_ability(&mut e, lk::P0, aerie_ouphes(), 0, &[angel], &[]);
    assert!(in_graveyard(&e, lk::P1, serra_angel()).is_some());
    assert!(in_graveyard(&e, lk::P0, aerie_ouphes()).is_some());
}
