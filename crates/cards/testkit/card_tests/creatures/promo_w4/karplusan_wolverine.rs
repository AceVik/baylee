//! `cards/creatures/promo_w4/karplusan_wolverine.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn karplusan_wolverine() -> CardIndex {
    card_index("ce690da4-6d22-4013-aef3-596d331813e4")
}

/// Karplusan Wolverine ({R} 1/1 Snow Wolverine Beast):
/// "Whenever this creature becomes blocked, you may have it deal 1 damage to
/// any target."
#[test]
fn karplusan_wolverine_is_snow_and_deals_one_damage_when_blocked() {
    let mut e = lk::game(
        SEED,
        &[karplusan_wolverine()],
        &[llanowar_elves()],
        &[],
        &[],
    );
    let wolv = lk::obj(&e, lk::P0, karplusan_wolverine());
    let opp_elf = lk::obj(&e, lk::P1, llanowar_elves());
    assert_eq!(pt(&e, wolv), (1, 1));
    assert!(
        e.state()
            .object(wolv)
            .unwrap()
            .characteristics()
            .supertypes
            .contains(SupertypeSet::SNOW)
    );

    // Blocked by 1/1 Elf -> trigger deals 1 damage to Elf before combat damage, saving Wolverine.
    let _offer = lk::attack(&mut e, &[wolv]);
    lk::block(&mut e, &[(opp_elf, wolv)]);
    assert!(matches!(e.pending(), Pending::ChooseTargets { .. }));
    lk::aim(&mut e, &[opp_elf], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, opp_elf), Zone::Graveyard);
    assert_eq!(
        lk::zone_of(&e, wolv),
        Zone::Battlefield,
        "blocker died before combat damage"
    );

    // Can also target a player (or decline).
    let mut e2 = lk::game(SEED, &[karplusan_wolverine()], &[grizzly_bears()], &[], &[]);
    let wolv2 = lk::obj(&e2, lk::P0, karplusan_wolverine());
    let opp_bear = lk::obj(&e2, lk::P1, grizzly_bears());
    let _offer2 = lk::attack(&mut e2, &[wolv2]);
    lk::block(&mut e2, &[(opp_bear, wolv2)]);
    lk::aim(&mut e2, &[], &[lk::P1]);
    pass_until(&mut e2, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e2, true);
    lk::through_combat(&mut e2);
    assert_eq!(lk::life(&e2, lk::P1), 19);
}
