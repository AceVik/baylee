//! Scuttling Death — {4}{B} — Creature — Spirit (4/2)
//! "Sacrifice this creature: Target creature gets -1/-1 until end of turn.
//!  Soulshift 4"

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn scuttling_death() -> CardIndex {
    card_index("f9927216-edf2-4ef7-90eb-447b9e08f7b3")
}

fn rootrunner() -> CardIndex {
    card_index("9c83c32e-798e-40aa-9bb6-6ef5500d273b")
}

fn venerable_kumo() -> CardIndex {
    card_index("3910a155-89dc-45fe-98ec-762e8e42f052")
}

#[test]
fn scuttling_death_sacrifices_for_minus_1_1_and_triggers_soulshift_4() {
    let mut e = lk::game(
        41,
        &[scuttling_death()],
        &[savannah_lions(), grizzly_bears()],
        &[rootrunner(), venerable_kumo()],
        &[],
    );
    let root = hand_to_graveyard(&mut e, lk::P0, rootrunner());
    let kumo = hand_to_graveyard(&mut e, lk::P0, venerable_kumo());
    let lions = lk::obj(&e, lk::P1, savannah_lions());

    activate(&mut e, lk::P0, scuttling_death(), 1);
    lk::aim(&mut e, &[lions], &[]);
    if !matches!(e.pending(), Pending::ChooseTargets { .. }) {
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
    }
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected Soulshift 4 target choice, got {:?}", e.pending());
    };
    assert!(options.contains(&root));
    assert!(!options.contains(&kumo));
    lk::aim(&mut e, &[root], &[]);

    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert!(in_graveyard(&e, lk::P0, scuttling_death()).is_some());
    assert!(in_graveyard(&e, lk::P1, savannah_lions()).is_some());
    assert!(in_hand(&e, lk::P0, rootrunner()).is_some());
}
