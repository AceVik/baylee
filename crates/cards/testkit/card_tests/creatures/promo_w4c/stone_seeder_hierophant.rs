//! Stone-Seeder Hierophant — {2}{G}{G} — Creature — Human Druid (1/1)
//! "Landfall — Whenever a land you control enters, untap this creature.
//!  {T}: Untap target land."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn stone_seeder_hierophant() -> CardIndex {
    card_index("ccaea194-4b21-4485-ba08-d8d030c9418d")
}

#[test]
fn stone_seeder_hierophant_untaps_target_land_and_untaps_on_your_landfall() {
    let mut e = lk::game(
        42,
        &[stone_seeder_hierophant(), forest()],
        &[],
        &[plains()],
        &[island()],
    );
    let druid = lk::obj(&e, lk::P0, stone_seeder_hierophant());
    let fst = lk::obj(&e, lk::P0, forest());
    let pln = in_hand(&e, lk::P0, plains()).expect("Plains in hand");

    activate(&mut e, lk::P0, forest(), 0);
    assert!(lk::tapped(&e, fst));

    lk::use_ability(&mut e, lk::P0, stone_seeder_hierophant(), 1, &[fst], &[]);
    assert!(!lk::tapped(&e, fst));
    assert!(lk::tapped(&e, druid));

    e.apply(lk::P0, PlayerAction::PlayLand { card: pln })
        .unwrap();
    lk::settle(&mut e);
    assert!(!lk::tapped(&e, druid));

    activate(&mut e, lk::P0, forest(), 0);
    lk::use_ability(&mut e, lk::P0, stone_seeder_hierophant(), 1, &[fst], &[]);
    assert!(lk::tapped(&e, druid));

    reach_their_main_phase(&mut e, lk::P1);
    let isl = in_hand(&e, lk::P1, island()).expect("Island in P1 hand");
    e.apply(lk::P1, PlayerAction::PlayLand { card: isl })
        .unwrap();
    lk::settle(&mut e);
    assert!(lk::tapped(&e, druid));
}
