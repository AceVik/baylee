//! `cards/sets/2006/src/tsp/nantuko_shaman.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn nantuko_shaman() -> CardIndex {
    card_index("3871cad2-e793-4c41-ac79-f84cbc2634a5")
}

#[test]
fn nantuko_shaman_draws_on_etb_only_with_no_tapped_lands() {
    // Untapped lands (cast via floating mana): draws a card.
    let mut e = lk::game(SEED, &[forest()], &[], &[nantuko_shaman()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 3)]);
    cast_with_floating(&mut e, lk::P0, nantuko_shaman());
    lk::settle(&mut e);
    assert_eq!(e.state().zones.list(ZoneLocation::Hand(lk::P0)).len(), 1);

    // Tapped land on entry: does not draw.
    let mut e2 = lk::game(
        SEED,
        &[forest(), forest(), forest()],
        &[],
        &[nantuko_shaman()],
        &[],
    );
    cast_from_hand(&mut e2, lk::P0, nantuko_shaman());
    lk::settle(&mut e2);
    assert_eq!(e2.state().zones.list(ZoneLocation::Hand(lk::P0)).len(), 0);
}

#[test]
fn nantuko_shaman_suspends_one_and_enters_with_haste() {
    let mut e = lk::game(SEED, &[], &[], &[nantuko_shaman()], &[]);
    let card = in_hand(&e, lk::P0, nantuko_shaman()).unwrap();
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 4)]);
    e.apply(lk::P0, PlayerAction::Suspend { card }).unwrap();
    assert_eq!(counters_on(&e, card, CounterKind::Time), 1);

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let shaman = lk::obj(&e, lk::P0, nantuko_shaman());
    assert!(keywords(&e, shaman).contains(KeywordSet::HASTE));
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(lk::P0)).len(),
        2,
        "1 draw step + 1 ETB draw"
    );
}
