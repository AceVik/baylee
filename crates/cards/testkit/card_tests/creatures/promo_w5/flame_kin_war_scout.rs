//! `dis/flame_kin_war_scout.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn flame_kin_war_scout() -> CardIndex {
    card_index("b00171b4-d1be-47e9-9293-ea57092f196b")
}

/// When another creature enters, Scout sacrifices itself and deals 4 damage to it.
#[test]
fn flame_kin_war_scout_sacrifices_itself_and_deals_four_to_entering_creature() {
    let mut e = lk::game(SEED, &[flame_kin_war_scout()], &[], &[], &[air_elemental()]);
    let scout = lk::obj(&e, lk::P0, flame_kin_war_scout());

    reach_their_main_phase(&mut e, lk::P1);
    lk::float(
        &mut e,
        lk::P1,
        &[(ManaColor::Colorless, 3), (ManaColor::Blue, 2)],
    );
    lk::cast_at(&mut e, lk::P1, air_elemental(), &[], &[]);

    assert_eq!(lk::zone_of(&e, scout), Zone::Graveyard);
    assert!(
        in_graveyard(&e, lk::P1, air_elemental()).is_some(),
        "4 damage from Scout killed the 4/4 Air Elemental"
    );
}

/// If Scout leaves before its trigger resolves, it isn't sacrificed and deals no damage.
#[test]
fn flame_kin_war_scout_deals_no_damage_if_it_cannot_be_sacrificed() {
    let mut e = lk::game(
        SEED,
        &[flame_kin_war_scout()],
        &[],
        &[grizzly_bears(), unsummon()],
        &[],
    );
    let scout = lk::obj(&e, lk::P0, flame_kin_war_scout());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 2), (ManaColor::Blue, 1)],
    );
    cast_with_floating(&mut e, lk::P0, grizzly_bears());
    pass_until(&mut e, |e| {
        on_battlefield(e, lk::P0, grizzly_bears()).is_some() && !stack_is_empty(e)
    });

    lk::cast_at(&mut e, lk::P0, unsummon(), &[scout], &[]);
    assert_eq!(lk::zone_of(&e, scout), Zone::Hand);
    let bear = lk::obj(&e, lk::P0, grizzly_bears());
    assert_eq!(lk::damage_on(&e, bear), 0);
}
