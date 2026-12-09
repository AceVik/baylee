//! `cards/sets/2008/src/eve/deathbringer_liege.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn deathbringer_liege() -> CardIndex {
    card_index("caf89756-fb78-4e58-a730-001393ffa0a8")
}

#[test]
fn deathbringer_liege_buffs_white_black_and_taps_or_destroys_tapped_creatures() {
    let sculler = card_index("51b55057-8b14-4277-894b-4813b4f7eb39");
    let mut e = lk::game(
        SEED,
        &[
            deathbringer_liege(),
            index::SAVANNAH_LIONS,
            index::BOG_IMP,
            sculler,
        ],
        &[serra_angel(), grizzly_bears()],
        &[
            index::CARRION_FEEDER,
            index::SAVANNAH_LIONS,
            index::DARK_RITUAL,
        ],
        &[],
    );
    let liege = lk::obj(&e, lk::P0, deathbringer_liege());
    let lions = lk::obj(&e, lk::P0, index::SAVANNAH_LIONS);
    let imp = lk::obj(&e, lk::P0, index::BOG_IMP);
    let sculler_id = lk::obj(&e, lk::P0, sculler);
    let angel = lk::obj(&e, lk::P1, serra_angel());
    let bear = lk::obj(&e, lk::P1, grizzly_bears());

    assert_eq!(pt(&e, liege), (3, 4));
    assert_eq!(pt(&e, lions), (3, 2));
    assert_eq!(pt(&e, imp), (2, 2));
    assert_eq!(pt(&e, sculler_id), (4, 4), "white+black gets +2/+2");

    // Black spell targeting untapped Bear leaves it alive.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 2), (ManaColor::White, 1)],
    );
    cast_with_floating(&mut e, lk::P0, index::CARRION_FEEDER);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[bear], &[]);
    lk::settle(&mut e);
    assert!(on_battlefield(&e, lk::P1, grizzly_bears()).is_some());

    // White spell taps Serra Angel, then Black spell destroys tapped Angel.
    cast_with_floating(&mut e, lk::P0, index::SAVANNAH_LIONS);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[angel], &[]);
    lk::settle(&mut e);
    assert!(lk::tapped(&e, angel));

    cast_with_floating(&mut e, lk::P0, index::DARK_RITUAL);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[angel], &[]);
    lk::settle(&mut e);
    assert!(in_graveyard(&e, lk::P1, serra_angel()).is_some());
}
