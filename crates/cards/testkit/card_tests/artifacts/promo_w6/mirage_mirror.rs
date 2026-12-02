//! Mirage Mirror behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn mirage_mirror() -> CardIndex {
    card_index("6a84eda1-7e72-4b5a-849f-b6e177565aeb")
}

fn drowned_secrets() -> CardIndex {
    card_index("cab305d9-27fb-4a41-adf1-892e15167cb9")
}

#[test]
fn mirage_mirror_copies_eligible_permanents_until_end_of_turn() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                mirage_mirror(),
                serra_angel(),
                jace_the_mind_sculptor(),
                plains(),
                plains(),
            ],
        )
        .battlefield(1, &[drowned_secrets(), mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let mirror = on_battlefield(&engine, p0, mirage_mirror()).expect("Mirror on board");
    let angel = on_battlefield(&engine, p0, serra_angel()).expect("Angel on board");
    let jace = on_battlefield(&engine, p0, jace_the_mind_sculptor()).expect("Jace on board");
    let opp_ench =
        on_battlefield(&engine, p1, drowned_secrets()).expect("Drowned Secrets on board");
    let opp_land = on_battlefield(&engine, p1, mountain()).expect("Mountain on board");

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, mirage_mirror(), 0);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert!(options.contains(&angel));
    assert!(options.contains(&opp_ench));
    assert!(options.contains(&opp_land));
    assert!(
        !options.contains(&jace),
        "planeswalker is not a legal copy target"
    );

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![angel],
                players: Vec::new(),
            },
        )
        .expect("target Serra Angel");
    pass_until(&mut engine, stack_is_empty);

    assert!(types(&engine, mirror).contains(TypeSet::CREATURE));
    assert_eq!(pt(&engine, mirror), (4, 4));
    assert!(keywords(&engine, mirror).contains(KeywordSet::FLYING.union(KeywordSet::VIGILANCE)));

    reach_their_main_phase(&mut engine, p1);
    assert!(!types(&engine, mirror).contains(TypeSet::CREATURE));
    assert!(types(&engine, mirror).contains(TypeSet::ARTIFACT));
}
