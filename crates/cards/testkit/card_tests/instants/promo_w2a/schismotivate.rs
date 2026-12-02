//! `cards/2006/src/gpt/schismotivate.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "d7081ec5-0070-4bc1-97c4-544ac08581ee"
fn schismotivate() -> CardIndex {
    card_index("d7081ec5-0070-4bc1-97c4-544ac08581ee")
}

/// Schismotivate ({1}{U}{R}): gives target creature +4/+0 and another distinct
/// target creature -4/-0 until end of turn, reverting at cleanup.
#[test]
fn schismotivate_pumps_one_and_shrinks_another_distinct_creature() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::SERRA_ANGEL],
        &[schismotivate()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let angel = lk::obj(&engine, P1, index::SERRA_ANGEL);

    lk::float(
        &mut engine,
        P0,
        &[
            (ManaColor::Blue, 1),
            (ManaColor::Red, 1),
            (ManaColor::Colorless, 1),
        ],
    );
    cast_with_floating(&mut engine, P0, schismotivate());
    lk::aim(&mut engine, &[bears], &[]);

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!(
            "expected second creature target, got {:?}",
            engine.pending()
        );
    };
    assert!(
        !options.contains(&bears),
        "second target must be another distinct creature"
    );
    assert!(options.contains(&angel));
    lk::aim(&mut engine, &[angel], &[]);
    lk::settle(&mut engine);

    assert_eq!(pt(&engine, bears), (6, 2), "2/2 + 4/+0 -> 6/2");
    assert_eq!(pt(&engine, angel), (0, 4), "4/4 - 4/-0 -> 0/4");

    reach_their_main_phase(&mut engine, P1);
    assert_eq!(pt(&engine, bears), (2, 2));
    assert_eq!(pt(&engine, angel), (4, 4));
}
