//! `csp/tresserhorn_skyknight.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn tresserhorn_skyknight() -> CardIndex {
    card_index("df344469-1177-4168-91af-3621b2a65182")
}

/// Prevents all damage dealt to it by creatures with first strike, while still
/// taking lethal combat damage from creatures without first strike.
#[test]
fn tresserhorn_skyknight_prevents_first_strike_damage_but_not_ordinary_damage() {
    let mut e = lk::game(
        SEED,
        &[tresserhorn_skyknight()],
        &[index::KNIGHT_OF_THE_WHITE_ORCHID, index::WATCHWOLF],
        &[],
        &[giant_growth()],
    );
    let sky = lk::obj(&e, lk::P0, tresserhorn_skyknight());
    let knight = lk::obj(&e, lk::P1, index::KNIGHT_OF_THE_WHITE_ORCHID);
    let wolf = lk::obj(&e, lk::P1, index::WATCHWOLF);
    assert!(keywords(&e, sky).contains(KeywordSet::FLYING));

    // P1 attacks with Knight of the White Orchid (2/2 first strike) pumped to 5/5:
    // its 5 first-strike damage is prevented, so 5/3 Skyknight survives and kills it.
    reach_their_main_phase(&mut e, lk::P1);
    lk::float(&mut e, lk::P1, &[(ManaColor::Green, 1)]);
    lk::cast_at(&mut e, lk::P1, giant_growth(), &[knight], &[]);
    assert_eq!(pt(&e, knight), (5, 5));

    let _ = lk::attack(&mut e, &[knight]);
    lk::block(&mut e, &[(sky, knight)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, knight), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, sky), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, sky), 0);

    // On P1's next turn, Watchwolf (3/3 without first strike) kills Skyknight in combat.
    reach_their_main_phase(&mut e, lk::P0);
    reach_their_main_phase(&mut e, lk::P1);
    let _ = lk::attack(&mut e, &[wolf]);
    lk::block(&mut e, &[(sky, wolf)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, sky), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, wolf), Zone::Graveyard);
}
