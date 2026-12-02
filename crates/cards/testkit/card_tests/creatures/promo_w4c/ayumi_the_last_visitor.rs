//! Ayumi, the Last Visitor — {3}{G}{G} — Legendary Creature — Spirit (7/3)
//! "Legendary landwalk"

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn ayumi_the_last_visitor() -> CardIndex {
    card_index("12acd466-deb9-4e68-b75b-aed86680b917")
}

fn eiganjo_castle() -> CardIndex {
    card_index("895a0e00-20a9-44f8-9215-66edcdf016b7")
}

#[test]
fn ayumi_is_blockable_with_only_basic_lands_but_unblockable_with_legendary_land() {
    let mut e = lk::game(
        7,
        &[ayumi_the_last_visitor()],
        &[forest(), grizzly_bears()],
        &[],
        &[],
    );
    let ayumi = lk::obj(&e, lk::P0, ayumi_the_last_visitor());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());
    let blocks = lk::attack(&mut e, &[ayumi]);
    assert!(lk::may_block(&blocks, bears, ayumi));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    let mut e2 = lk::game(
        8,
        &[ayumi_the_last_visitor()],
        &[eiganjo_castle(), grizzly_bears()],
        &[],
        &[],
    );
    let ayumi2 = lk::obj(&e2, lk::P0, ayumi_the_last_visitor());
    let bears2 = lk::obj(&e2, lk::P1, grizzly_bears());
    let blocks2 = lk::attack(&mut e2, &[ayumi2]);
    assert!(!lk::may_block(&blocks2, bears2, ayumi2));
    lk::block(&mut e2, &[]);
    lk::through_combat(&mut e2);
    assert_eq!(lk::life(&e2, lk::P1), 13);
}
