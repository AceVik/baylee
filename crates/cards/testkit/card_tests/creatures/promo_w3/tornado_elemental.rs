//! `cards/creatures/promo_w3/tornado_elemental.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn tornado_elemental() -> CardIndex {
    card_index("822cecd9-f93e-4fd4-a496-9bec653b4099")
}

/// Tornado Elemental ({5}{G}{G} 6/6 Elemental):
/// "When this creature enters, it deals 6 damage to each creature with flying."
/// "You may have this creature assign its combat damage as though it weren't
/// blocked."
#[test]
fn tornado_elemental_etb_deals_six_damage_to_each_flying_creature_only() {
    let mut e = lk::game(
        SEED,
        &[ornithopter()],
        &[air_elemental(), grizzly_bears()],
        &[tornado_elemental()],
        &[],
    );
    let my_thopter = lk::obj(&e, lk::P0, ornithopter());
    let opp_air = lk::obj(&e, lk::P1, air_elemental());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 5), (ManaColor::Green, 2)],
    );
    cast_with_floating(&mut e, lk::P0, tornado_elemental());
    lk::settle(&mut e);

    let tornado = lk::obj(&e, lk::P0, tornado_elemental());
    assert_eq!(pt(&e, tornado), (6, 6));
    assert_eq!(lk::zone_of(&e, my_thopter), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, opp_air), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, opp_bear), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, opp_bear), 0);
}

#[test]
fn tornado_elemental_may_assign_combat_damage_as_though_unblocked_or_to_blocker() {
    // Accept: deals 6 to defending player and 0 to the 6/4 blocking Craw Wurm.
    let mut e_yes = lk::game(SEED, &[tornado_elemental()], &[craw_wurm()], &[], &[]);
    let tornado = lk::obj(&e_yes, lk::P0, tornado_elemental());
    let opp_wurm = lk::obj(&e_yes, lk::P1, craw_wurm());

    let _offer = lk::attack(&mut e_yes, &[tornado]);
    lk::block(&mut e_yes, &[(opp_wurm, tornado)]);
    pass_until(&mut e_yes, |e| matches!(e.pending(), Pending::YesNo { .. }));
    assert!(matches!(
        e_yes.pending(),
        Pending::YesNo {
            player,
            prompt: YesNoPrompt::AssignDamageAsThoughUnblocked { attacker },
            ..
        } if *player == lk::P0 && *attacker == tornado
    ));
    lk::yes_no(&mut e_yes, true);
    lk::through_combat(&mut e_yes);

    assert_eq!(lk::life(&e_yes, lk::P1), 14, "assigned 6 to player");
    assert_eq!(lk::zone_of(&e_yes, opp_wurm), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e_yes, opp_wurm), 0);

    // Decline: deals 6 to the 6/4 blocking Craw Wurm (killing it) and 0 to player.
    let mut e_no = lk::game(SEED, &[tornado_elemental()], &[craw_wurm()], &[], &[]);
    let tornado2 = lk::obj(&e_no, lk::P0, tornado_elemental());
    let opp_wurm2 = lk::obj(&e_no, lk::P1, craw_wurm());

    let _offer2 = lk::attack(&mut e_no, &[tornado2]);
    lk::block(&mut e_no, &[(opp_wurm2, tornado2)]);
    pass_until(&mut e_no, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e_no, false);
    lk::through_combat(&mut e_no);

    assert_eq!(lk::life(&e_no, lk::P1), 20);
    assert_eq!(lk::zone_of(&e_no, opp_wurm2), Zone::Graveyard);
}
