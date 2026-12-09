//! `cards/sets/2008/src/eve/balefire_liege.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn balefire_liege() -> CardIndex {
    card_index("ee35ed62-d5a2-4e65-a7eb-fcdcb3665532")
}

#[test]
fn balefire_liege_buffs_other_red_white_creatures_and_triggers_on_spells() {
    let duergar_captain = card_index("3ac276ca-91d5-4c7d-a355-e56c67ac3ba9");
    let mut e = lk::game(
        SEED,
        &[
            balefire_liege(),
            index::RAGING_GOBLIN,
            index::SAVANNAH_LIONS,
            duergar_captain,
        ],
        &[],
        &[duergar_captain],
        &[],
    );
    let liege = lk::obj(&e, lk::P0, balefire_liege());
    let goblin = lk::obj(&e, lk::P0, index::RAGING_GOBLIN);
    let lions = lk::obj(&e, lk::P0, index::SAVANNAH_LIONS);
    let captain = lk::obj(&e, lk::P0, duergar_captain);

    assert_eq!(pt(&e, liege), (2, 4), "does not buff itself");
    assert_eq!(pt(&e, goblin), (2, 2));
    assert_eq!(pt(&e, lions), (3, 2));
    assert_eq!(pt(&e, captain), (4, 3), "red+white gets +2/+2");

    // Casting a red+white spell triggers both 3 life gain and 3 damage.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut e, lk::P0, duergar_captain);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[], &[lk::P1]);
    lk::settle(&mut e);

    assert_eq!(lk::life(&e, lk::P0), 23);
    assert_eq!(lk::life(&e, lk::P1), 17);
}
