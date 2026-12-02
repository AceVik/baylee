//! `crates/cards/sets/2004/src/chk/mothrider_samurai.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn mothrider_samurai() -> CardIndex {
    card_index("38530399-d2c9-4445-92ba-14c5cd438055")
}

/// Mothrider Samurai ({3}{W} 2/2 Human Samurai):
/// "Flying. Bushido 1 (Whenever this creature blocks or becomes blocked, it
/// gets +1/+1 until end of turn.)"
#[test]
fn mothrider_samurai_flies_and_bushido_1_wins_against_2_2_flyer() {
    let mut e = lk::game(
        SEED,
        &[mothrider_samurai()],
        &[index::GRIZZLY_BEARS, index::WIND_DRAKE],
        &[],
        &[],
    );
    let samurai = lk::obj(&e, lk::P0, mothrider_samurai());
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
    let drake = lk::obj(&e, lk::P1, index::WIND_DRAKE);

    assert_eq!(pt(&e, samurai), (2, 2));

    // Flying evades ground Bears; blocked by 2/2 Wind Drake triggers Bushido 1 -> 3/3.
    let offer = lk::attack(&mut e, &[samurai]);
    assert!(!lk::may_block(&offer, bears, samurai));
    assert!(lk::may_block(&offer, drake, samurai));
    lk::block(&mut e, &[(drake, samurai)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, drake), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, samurai), Zone::Battlefield);
    assert_eq!(pt(&e, samurai), (3, 3));
    assert_eq!(lk::damage_on(&e, samurai), 2);

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, samurai), (2, 2), "Bushido 1 expires at end of turn");
}
