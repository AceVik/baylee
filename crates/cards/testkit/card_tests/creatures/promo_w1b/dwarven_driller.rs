//! `crates/cards/sets/2002/src/jud/dwarven_driller.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn dwarven_driller() -> CardIndex {
    card_index("5967c3d3-2ef1-4496-b51c-23478fa77f09")
}

/// Dwarven Driller ({3}{R} 2/2 Dwarf):
/// "{T}: Destroy target land unless its controller has this creature deal
/// 2 damage to them."
#[test]
fn dwarven_driller_destroys_land_when_declined_or_deals_two_when_paid() {
    // Land's controller declines to take 2 damage -> land is destroyed.
    let mut e_destroy = lk::game(SEED, &[dwarven_driller()], &[island()], &[], &[]);
    let driller_d = lk::obj(&e_destroy, lk::P0, dwarven_driller());
    let opp_land_d = lk::obj(&e_destroy, lk::P1, island());

    activate(&mut e_destroy, lk::P0, dwarven_driller(), 0);
    lk::aim(&mut e_destroy, &[opp_land_d], &[]);
    assert!(lk::tapped(&e_destroy, driller_d));
    lk::pass_once(&mut e_destroy);
    lk::pass_once(&mut e_destroy);
    assert!(
        matches!(e_destroy.pending(), Pending::YesNo { player, .. } if *player == lk::P1),
        "target land's controller decides, got {:?}",
        e_destroy.pending()
    );
    lk::yes_no(&mut e_destroy, false);
    lk::settle(&mut e_destroy);

    assert!(on_battlefield(&e_destroy, lk::P1, island()).is_none());
    assert!(in_graveyard(&e_destroy, lk::P1, island()).is_some());
    assert_eq!(lk::life(&e_destroy, lk::P1), 20);

    // Land's controller accepts 2 damage -> takes 2 damage and keeps the land.
    let mut e_pay = lk::game(SEED, &[dwarven_driller()], &[island()], &[], &[]);
    let opp_land_p = lk::obj(&e_pay, lk::P1, island());

    activate(&mut e_pay, lk::P0, dwarven_driller(), 0);
    lk::aim(&mut e_pay, &[opp_land_p], &[]);
    lk::pass_once(&mut e_pay);
    lk::pass_once(&mut e_pay);
    assert!(matches!(e_pay.pending(), Pending::YesNo { player, .. } if *player == lk::P1));
    lk::yes_no(&mut e_pay, true);
    lk::settle(&mut e_pay);

    assert!(on_battlefield(&e_pay, lk::P1, island()).is_some());
    assert!(in_graveyard(&e_pay, lk::P1, island()).is_none());
    assert_eq!(lk::life(&e_pay, lk::P1), 18);
}
