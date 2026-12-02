//! `cards/sorceries/promo_w3/kiku_s_shadow.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "ce1678a1-441a-4303-a83a-d7d138b366fd"
fn kiku_s_shadow() -> CardIndex {
    card_index("ce1678a1-441a-4303-a83a-d7d138b366fd")
}

/// `Kiku's Shadow` (`{B}{B}`): target creature deals damage to itself equal to
/// its power — killing a 2/2 and marking 1 damage on a 1/2.
#[test]
fn kiku_s_shadow_makes_target_creature_deal_its_power_to_itself() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp(), swamp(), swamp()])
        .battlefield(1, &[index::GRIZZLY_BEARS, index::TANGLE_ASP])
        .hand(0, &[kiku_s_shadow(), kiku_s_shadow()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let swamps = all_on_battlefield(&engine, p0, swamp());
    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let asp = on_battlefield(&engine, p1, index::TANGLE_ASP).unwrap();

    // 2/2 Grizzly Bears deals 2 damage to itself and dies.
    tap_mana_where(&mut engine, p0, |id| swamps[..2].contains(&id));
    cast_with_floating(&mut engine, p0, kiku_s_shadow());
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, index::GRIZZLY_BEARS).is_some());

    // 1/2 Tangle Asp deals 1 damage to itself and survives with 1 damage marked.
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, kiku_s_shadow());
    aim_at(&mut engine, p0, asp);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p1, index::TANGLE_ASP).is_some());
    assert_eq!(engine.state().object(asp).unwrap().damage, 1);
}
