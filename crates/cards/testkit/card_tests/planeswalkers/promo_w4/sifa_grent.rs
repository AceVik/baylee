//! `crates/cards/sets/2026-q4/src/mbc/sifa_grent.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn sifa_grent() -> CardIndex {
    card_index("9a3d148c-e1bb-4e7a-a588-00a24041ebf7")
}

#[test]
fn sifa_grent_commander_goads_drains_on_death_and_plays_exiled_cards() {
    let (mut e, p0, p1) = pw_start(
        Duel::new(SEED, swamp())
            .commander(0, &[sifa_grent()])
            .battlefield(1, &[gray_ogre()])
            .hand(0, &[lightning_bolt()])
            .hand(1, &[forest(), sol_ring()]),
    );
    let foe_ogre = on_battlefield(&e, p1, gray_ogre()).expect("opp Ogre");
    {
        let pool = &mut e.dev_state_mut(p0).unwrap().players[0].mana_pool;
        pool.add(ManaColor::Black, 1);
        pool.add(ManaColor::Red, 1);
        pool.add(ManaColor::Colorless, 3);
    }
    e.refresh_offer();
    let cmd = e.state().zones.list(ZoneLocation::Command(p0))[0];
    e.apply(p0, PlayerAction::CastSpell { card: cmd }).unwrap();
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let normal = choose_cast_kind(&e, CastModeKind::Normal);
        e.apply(p0, PlayerAction::ChooseMode(normal)).unwrap();
    }
    pass_until(&mut e, stack_is_empty);
    let sifa = on_battlefield(&e, p0, sifa_grent()).expect("Sifa Grent");

    activate(&mut e, p0, sifa_grent(), 1);
    choose_targets(&mut e, p0, vec![foe_ogre], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, sifa, CounterKind::Loyalty), 5);

    pass_until(
        &mut e,
        |eng| matches!(eng.pending(), Pending::ChooseAttackers { player, .. } if *player == p1),
    );
    assert!(
        e.apply(p1, PlayerAction::DeclareAttackers { attackers: vec![] })
            .is_err(),
        "goaded creature must attack"
    );
    e.apply(
        p1,
        PlayerAction::DeclareAttackers {
            attackers: vec![(foe_ogre, Defender::Player(p0))],
        },
    )
    .unwrap();
    pass_until(&mut e, |eng| {
        eng.state().turn.phase == Phase::SecondMain && stack_is_empty(eng)
    });
    assert_eq!(e.state().players[0].life, 18);

    reach_their_main_phase(&mut e, p0);
    e.dev_state_mut(p0).unwrap().players[0]
        .mana_pool
        .add(ManaColor::Red, 1);
    e.refresh_offer();
    cast_with_floating(&mut e, p0, lightning_bolt());
    choose_targets(&mut e, p0, vec![foe_ogre], vec![]);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseTargets { .. })
    });
    choose_targets(&mut e, p0, vec![], vec![p1]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        (e.state().players[0].life, e.state().players[1].life),
        (19, 19)
    );
    assert_eq!(e.state().players[0].mana_pool.total(), 0);

    verify_sifa_exile_play(&mut e, p0, p1, sifa);
}

fn verify_sifa_exile_play(
    e: &mut Engine<RegistryLookup>,
    p0: PlayerId,
    p1: PlayerId,
    sifa: ObjectId,
) {
    let exiled_forest = hand_to_library_top(e, p1, forest());
    let exiled_ring = hand_to_library_top(e, p1, sol_ring());
    set_loyalty(e, p0, sifa, 7);
    activate(e, p0, sifa_grent(), 2);
    pass_until(e, stack_is_empty);
    assert_eq!(
        e.state().object(exiled_forest).expect("land").zone,
        Zone::Exile
    );
    assert_eq!(
        e.state().object(exiled_ring).expect("ring").zone,
        Zone::Exile
    );
    let offer = priority_offer(e);
    assert!(offer.lands.contains(&exiled_forest));
    assert!(offer.castable.contains(&exiled_ring));
    e.apply(
        p0,
        PlayerAction::PlayLand {
            card: exiled_forest,
        },
    )
    .unwrap();
    e.apply(p0, PlayerAction::CastSpell { card: exiled_ring })
        .unwrap();
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        e.apply(p0, PlayerAction::ChooseMode(0)).unwrap();
    }
    pass_until(e, stack_is_empty);
    assert_eq!(
        e.state().object(exiled_forest).expect("land").controller,
        p0
    );
    assert_eq!(e.state().object(exiled_ring).expect("ring").controller, p0);
}
