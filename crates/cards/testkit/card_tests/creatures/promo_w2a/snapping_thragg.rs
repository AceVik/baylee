//! `cards/creatures/promo_w2a/snapping_thragg.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn snapping_thragg() -> CardIndex {
    card_index("1a02cb6d-965a-4eeb-b126-8e153d4832a2")
}

/// Snapping Thragg ({4}{R} 3/3 Beast):
/// "Whenever this creature deals combat damage to a player, you may have it
/// deal 3 damage to target creature that player controls."
/// "Morph {4}{R}{R}"
#[test]
fn snapping_thragg_deals_3_damage_to_damaged_players_creature_when_accepted() {
    let mut e = lk::game(SEED, &[snapping_thragg()], &[grizzly_bears()], &[], &[]);
    let thragg = lk::obj(&e, lk::P0, snapping_thragg());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());

    let _ = lk::attack(&mut e, &[thragg]);
    lk::block(&mut e, &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[opp_bear], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 17);
    assert_eq!(
        lk::zone_of(&e, opp_bear),
        Zone::Graveyard,
        "3 damage killed opponent's 2/2 Bear"
    );
}

#[test]
fn snapping_thragg_morph_turns_face_up_and_may_decline_damage() {
    let mut e = lk::game(SEED, &[], &[grizzly_bears()], &[snapping_thragg()], &[]);
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut e, lk::P0, snapping_thragg());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let thragg = lk::obj(&e, lk::P0, snapping_thragg());
    assert!(
        e.state()
            .object(thragg)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, thragg), (2, 2));

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 6)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: thragg,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .expect("Morph {4}{R}{R} turns face up");
    assert_eq!(pt(&e, thragg), (3, 3));
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let _ = lk::attack(&mut e, &[thragg]);
    lk::block(&mut e, &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[opp_bear], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, false);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, opp_bear), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, opp_bear), 0);
}
