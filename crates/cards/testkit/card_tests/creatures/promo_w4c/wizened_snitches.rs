//! Wizened Snitches — {3}{U} — Creature — Faerie Rogue (1/3)
//! "Flying; Players play with the top card of their libraries revealed."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn wizened_snitches() -> CardIndex {
    card_index("2ac4aca3-d5d6-4027-9f09-8b5f20e2438b")
}

#[test]
fn wizened_snitches_reveals_all_players_top_library_cards_while_on_battlefield() {
    let mut e = lk::game(52, &[], &[], &[wizened_snitches(), lightning_bolt()], &[]);
    assert!(!e.state().library_top_revealed(lk::P0));
    assert!(!e.state().library_top_revealed(lk::P1));

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut e, lk::P0, wizened_snitches());
    lk::settle(&mut e);
    let snitches = lk::obj(&e, lk::P0, wizened_snitches());
    assert!(keywords(&e, snitches).contains(KeywordSet::FLYING));
    assert!(e.state().library_top_revealed(lk::P0));
    assert!(e.state().library_top_revealed(lk::P1));

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[snitches], &[]);
    assert!(!e.state().library_top_revealed(lk::P0));
    assert!(!e.state().library_top_revealed(lk::P1));
}
