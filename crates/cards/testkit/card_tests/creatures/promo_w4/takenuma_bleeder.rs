//! `cards/creatures/promo_w4/takenuma_bleeder.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn takenuma_bleeder() -> CardIndex {
    card_index("ee397a87-6933-4d2d-aac6-8dc4e96d524b")
}

/// Takenuma Bleeder ({2}{B} 3/3 Ogre Shaman):
/// "Whenever this creature attacks or blocks, you lose 1 life if you don't
/// control a Demon."
#[test]
fn takenuma_bleeder_costs_one_life_on_attack_and_block_unless_you_control_a_demon() {
    // Without a Demon: attacking loses 1 life, and blocking loses 1 life.
    let mut e = lk::game(SEED, &[takenuma_bleeder()], &[grizzly_bears()], &[], &[]);
    let bleeder = lk::obj(&e, lk::P0, takenuma_bleeder());
    assert_eq!(pt(&e, bleeder), (3, 3));

    let _offer = lk::attack(&mut e, &[bleeder]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(
        lk::life(&e, lk::P0),
        19,
        "attacking without a Demon cost 1 life"
    );

    let mut e_blk = lk::game(SEED, &[takenuma_bleeder()], &[grizzly_bears()], &[], &[]);
    let bleeder_blk = lk::obj(&e_blk, lk::P0, takenuma_bleeder());
    let opp_bear = lk::obj(&e_blk, lk::P1, grizzly_bears());
    reach_their_main_phase(&mut e_blk, lk::P1);
    let _offer_blk = lk::attack(&mut e_blk, &[opp_bear]);
    lk::block(&mut e_blk, &[(bleeder_blk, opp_bear)]);
    lk::through_combat(&mut e_blk);
    assert_eq!(
        lk::life(&e_blk, lk::P0),
        19,
        "blocking without a Demon cost 1 life"
    );

    // With a Demon you control (Rakshasa Deathdealer): no life lost on attack or block.
    let mut e_dem = lk::game(
        SEED,
        &[takenuma_bleeder(), index::RAKSHASA_DEATHDEALER],
        &[grizzly_bears()],
        &[],
        &[],
    );
    let bleeder_dem = lk::obj(&e_dem, lk::P0, takenuma_bleeder());
    let _offer_dem = lk::attack(&mut e_dem, &[bleeder_dem]);
    lk::block(&mut e_dem, &[]);
    lk::through_combat(&mut e_dem);
    assert_eq!(lk::life(&e_dem, lk::P0), 20);
}
