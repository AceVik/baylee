//! `crates/cards/sets/2006/src/gpt/bioplasm.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn bioplasm() -> CardIndex {
    card_index("f39777be-39af-4a97-a70d-824d713bf145")
}

/// Bioplasm ({3}{G}{G} 4/4 Ooze):
/// "Whenever this creature attacks, exile the top card of your library. If
/// it's a creature card, this creature gets +X/+Y until end of turn, where X
/// is the exiled creature card's power and Y is its toughness."
#[test]
fn bioplasm_exiles_top_creature_and_pumps_by_its_power_and_toughness() {
    // Library is all 4/5 Leatherback Baloth.
    let mut e = Duel::new(SEED, index::LEATHERBACK_BALOTH)
        .battlefield(0, &[bioplasm()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, lk::P0);

    let ooze = lk::obj(&e, lk::P0, bioplasm());
    let top_card = *e
        .state()
        .zones
        .list(ZoneLocation::Library(lk::P0))
        .last()
        .unwrap();

    lk::attack(&mut e, &[ooze]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, top_card), Zone::Exile);
    assert_eq!(pt(&e, ooze), (8, 9), "4/4 + 4/5 Baloth = 8/9 until EOT");
    assert_eq!(lk::life(&e, lk::P1), 12);

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, ooze), (4, 4), "pump expires at end of turn");
}

#[test]
fn bioplasm_exiles_noncreature_without_pumping() {
    // Library is all Forest (noncreature).
    let mut e = Duel::new(SEED, forest())
        .battlefield(0, &[bioplasm()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, lk::P0);

    let ooze = lk::obj(&e, lk::P0, bioplasm());
    let top_card = *e
        .state()
        .zones
        .list(ZoneLocation::Library(lk::P0))
        .last()
        .unwrap();

    lk::attack(&mut e, &[ooze]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, top_card), Zone::Exile);
    assert_eq!(pt(&e, ooze), (4, 4), "noncreature gives no pump");
    assert_eq!(lk::life(&e, lk::P1), 16);
}
