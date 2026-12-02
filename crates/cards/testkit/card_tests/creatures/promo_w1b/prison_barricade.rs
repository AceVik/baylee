//! `crates/cards/sets/2000/src/inv/prison_barricade.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn prison_barricade() -> CardIndex {
    card_index("8531b38a-8cc9-452b-8373-3febc733a95b")
}

/// Prison Barricade ({1}{W} 1/3 Wall, Defender, Kicker {1}{W}):
/// unkicked enters 1/3 and cannot attack; kicked enters 2/4 with a +1/+1
/// counter and can attack as though it didn't have defender.
#[test]
fn prison_barricade_attacks_despite_defender_only_when_kicked() {
    // Unkicked: 1/3 with defender, cannot attack even after summoning sickness clears.
    let mut e_base = lk::game(SEED, &[], &[], &[prison_barricade()], &[]);
    lk::float(
        &mut e_base,
        lk::P0,
        &[(ManaColor::White, 2), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e_base, lk::P0, prison_barricade());
    lk::yes_no(&mut e_base, false);
    lk::settle(&mut e_base);

    let base_wall = lk::obj(&e_base, lk::P0, prison_barricade());
    assert_eq!(counters_on(&e_base, base_wall, CounterKind::P1P1), 0);
    assert_eq!(pt(&e_base, base_wall), (1, 3));
    assert!(keywords(&e_base, base_wall).contains(KeywordSet::DEFENDER));

    reach_their_main_phase(&mut e_base, lk::P1);
    reach_their_main_phase(&mut e_base, lk::P0);
    assert!(
        !lk::attackers_offered(&mut e_base).contains(&base_wall),
        "unkicked Prison Barricade cannot attack"
    );

    // Kicked: enters with a +1/+1 counter (2/4), still has defender, and attacks for 2.
    let mut e = lk::game(SEED, &[], &[], &[prison_barricade()], &[]);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 2), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, lk::P0, prison_barricade());
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    let wall = lk::obj(&e, lk::P0, prison_barricade());
    assert_eq!(counters_on(&e, wall, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, wall), (2, 4));
    assert!(keywords(&e, wall).contains(KeywordSet::DEFENDER));

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let _ = lk::attack(&mut e, &[wall]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 18);
}
