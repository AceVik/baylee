//! `csp/ohran_viper.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn ohran_viper() -> CardIndex {
    card_index("879fdcd8-62ea-4d39-abd4-44e6d82adf4d")
}

/// Combat damage to a creature destroys that creature at end of combat.
#[test]
fn ohran_viper_destroys_damaged_creature_at_end_of_combat() {
    let mut e = lk::game(SEED, &[ohran_viper()], &[craw_wurm()], &[], &[]);
    let viper = lk::obj(&e, lk::P0, ohran_viper());
    let wurm = lk::obj(&e, lk::P1, craw_wurm());

    let _ = lk::attack(&mut e, &[viper]);
    lk::block(&mut e, &[(wurm, viper)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, viper), Zone::Graveyard);
    assert_eq!(
        lk::zone_of(&e, wurm),
        Zone::Graveyard,
        "Craw Wurm destroyed at end of combat despite taking only 1 damage"
    );
}

/// Combat damage to a player offers an optional card draw.
#[test]
fn ohran_viper_draws_a_card_on_combat_damage_to_player() {
    let mut e = lk::game(SEED, &[ohran_viper()], &[], &[], &[]);
    let viper = lk::obj(&e, lk::P0, ohran_viper());
    let hand_before = hand_size(&e, lk::P0);

    let _ = lk::attack(&mut e, &[viper]);
    lk::block(&mut e, &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 19);
    assert_eq!(hand_size(&e, lk::P0), hand_before + 1);
}
