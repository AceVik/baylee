//! Kagemaro, First to Suffer — {3}{B}{B} — Legendary Creature — Demon Spirit (*/*)
//! "Kagemaro's power and toughness are each equal to the number of cards in your hand.
//!  {B}, Sacrifice Kagemaro: All creatures get -X/-X until end of turn, where X is
//!  the number of cards in your hand."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn kagemaro_first_to_suffer() -> CardIndex {
    card_index("da3e399f-6801-4e4d-9b1d-ba15fcfb7ee4")
}

#[test]
fn kagemaro_tracks_hand_size_for_pt_and_sacrifices_for_all_creatures_minus_x() {
    let mut e = lk::game(
        32,
        &[kagemaro_first_to_suffer(), grizzly_bears()],
        &[scathe_zombies(), shivan_dragon()],
        &[plains(), island(), swamp()],
        &[],
    );
    let kagemaro = lk::obj(&e, lk::P0, kagemaro_first_to_suffer());
    let pln = in_hand(&e, lk::P0, plains()).expect("Plains in hand");
    let dragon = lk::obj(&e, lk::P1, shivan_dragon());
    assert_eq!(pt(&e, kagemaro), (3, 3));

    e.apply(lk::P0, PlayerAction::PlayLand { card: pln })
        .unwrap();
    assert_eq!(pt(&e, kagemaro), (2, 2));

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 1)]);
    lk::use_ability(&mut e, lk::P0, kagemaro_first_to_suffer(), 1, &[], &[]);

    assert!(in_graveyard(&e, lk::P0, kagemaro_first_to_suffer()).is_some());
    assert!(in_graveyard(&e, lk::P0, grizzly_bears()).is_some());
    assert!(in_graveyard(&e, lk::P1, scathe_zombies()).is_some());
    assert_eq!(pt(&e, dragon), (3, 3));

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, dragon), (5, 5));
}
