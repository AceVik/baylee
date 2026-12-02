//! `crates/cards/sets/2000/src/inv/loafing_giant.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn loafing_giant() -> CardIndex {
    card_index("038dce4c-f754-45ef-98a4-4e16f931a65c")
}

/// Loafing Giant ({4}{R} 4/6 Giant): attacking mills a card; milling a land
/// prevents all combat damage it would deal this turn, while milling a nonland
/// lets all 4 combat damage through.
#[test]
fn loafing_giant_attack_prevents_combat_damage_only_when_milling_a_land() {
    // Land library: attack trigger mills a Forest and prevents its 4 combat damage.
    let mut e_land = lk::game(SEED, &[loafing_giant()], &[], &[], &[]);
    let giant_land = lk::obj(&e_land, lk::P0, loafing_giant());
    let _ = lk::attack(&mut e_land, &[giant_land]);
    lk::block(&mut e_land, &[]);
    lk::through_combat(&mut e_land);
    assert_eq!(
        e_land
            .state()
            .zones
            .list(ZoneLocation::Graveyard(lk::P0))
            .len(),
        1
    );
    assert_eq!(
        lk::life(&e_land, lk::P1),
        20,
        "milling a land prevents Loafing Giant's combat damage"
    );

    // Nonland library: attack trigger mills a creature and deals 4 combat damage.
    let mut e_nonland = Duel::new(SEED, index::GRIZZLY_BEARS)
        .battlefield(0, &[loafing_giant()])
        .start();
    keep_mulligans(&mut e_nonland);
    reach_main_phase(&mut e_nonland, lk::P0);
    let giant_hit = lk::obj(&e_nonland, lk::P0, loafing_giant());
    let _ = lk::attack(&mut e_nonland, &[giant_hit]);
    lk::block(&mut e_nonland, &[]);
    lk::through_combat(&mut e_nonland);
    assert_eq!(
        e_nonland
            .state()
            .zones
            .list(ZoneLocation::Graveyard(lk::P0))
            .len(),
        1
    );
    assert_eq!(
        lk::life(&e_nonland, lk::P1),
        16,
        "milling a nonland lets Loafing Giant deal 4 combat damage"
    );
}

/// Blocking also triggers Loafing Giant's mill; milling a land prevents the
/// combat damage Loafing Giant would deal to the attacker without preventing
/// the attacker's damage to Loafing Giant.
#[test]
fn loafing_giant_block_milling_a_land_prevents_only_its_own_combat_damage() {
    let mut e = lk::game(SEED, &[loafing_giant()], &[index::HILL_GIANT], &[], &[]);
    let loaf = lk::obj(&e, lk::P0, loafing_giant());
    let hill = lk::obj(&e, lk::P1, index::HILL_GIANT);

    reach_their_main_phase(&mut e, lk::P1);
    let _ = lk::attack(&mut e, &[hill]);
    lk::block(&mut e, &[(loaf, hill)]);
    lk::through_combat(&mut e);

    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(lk::P0)).len(),
        1,
        "blocking triggered the mill"
    );
    assert!(
        on_battlefield(&e, lk::P1, index::HILL_GIANT).is_some(),
        "Hill Giant survived because Loafing Giant's combat damage was prevented"
    );
    assert_eq!(lk::damage_on(&e, hill), 0);
    assert_eq!(
        lk::damage_on(&e, loaf),
        3,
        "damage dealt TO Loafing Giant is not prevented"
    );
}
