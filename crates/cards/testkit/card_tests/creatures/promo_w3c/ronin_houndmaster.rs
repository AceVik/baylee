//! Ronin Houndmaster — {2}{R} — Creature — Human Samurai (2/2)
//! "Haste; Bushido 1"

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn ronin_houndmaster() -> CardIndex {
    card_index("69a3de91-bb18-4e37-975e-0f4becafa34f")
}

#[test]
fn ronin_houndmaster_attacks_immediately_with_haste_and_gains_bushido_1() {
    let mut e = lk::game(
        35,
        &[],
        &[grizzly_bears()],
        &[ronin_houndmaster()],
        &[],
    );
    let bears = lk::obj(&e, lk::P1, grizzly_bears());

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1), (ManaColor::Colorless, 2)]);
    cast_with_floating(&mut e, lk::P0, ronin_houndmaster());
    lk::settle(&mut e);
    let houndmaster = lk::obj(&e, lk::P0, ronin_houndmaster());
    assert!(keywords(&e, houndmaster).contains(KeywordSet::HASTE));

    let _ = lk::attack(&mut e, &[houndmaster]);
    lk::block(&mut e, &[(bears, houndmaster)]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, houndmaster), (3, 3));

    lk::through_combat(&mut e);
    assert!(on_battlefield(&e, lk::P0, ronin_houndmaster()).is_some());
    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, houndmaster), (2, 2));
}
