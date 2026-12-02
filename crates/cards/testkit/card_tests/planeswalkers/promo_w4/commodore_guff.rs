//! `crates/cards/sets/2023-q3/src/cmm/commodore_guff.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn commodore_guff() -> CardIndex {
    card_index("7e5a7a1d-dcfb-4ab8-b773-f521cb4d3fa6")
}

fn tibalt_rakish_instigator() -> CardIndex {
    card_index("0b768f8f-2213-45b9-bced-8fb1bbb441c3")
}

#[test]
fn commodore_guff_commander_wizard_draw_burn_and_end_step_loyalty() {
    let (mut e, p0, p1) = pw_start(
        Duel::new(SEED, mountain())
            .commander(0, &[commodore_guff()])
            .battlefield(0, &[tibalt_rakish_instigator()])
            .hand(0, &[tibalt_rakish_instigator(), lightning_bolt()]),
    );
    let tibalt = on_battlefield(&e, p0, tibalt_rakish_instigator()).expect("Tibalt");
    let cmd = e.state().zones.list(ZoneLocation::Command(p0))[0];
    float_all_mana(&mut e, p0, 4);
    e.apply(p0, PlayerAction::CastSpell { card: cmd }).unwrap();
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let normal = choose_cast_kind(&e, CastModeKind::Normal);
        e.apply(p0, PlayerAction::ChooseMode(normal)).unwrap();
    }
    pass_until(&mut e, stack_is_empty);
    let guff = on_battlefield(&e, p0, commodore_guff()).expect("Guff");

    activate(&mut e, p0, commodore_guff(), 1);
    pass_until(&mut e, stack_is_empty);
    let wiz = tokens_of(&e, p0)[0];
    assert_eq!(pt(&e, wiz), (1, 1));

    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseTargets { .. })
    });
    choose_targets(&mut e, p0, vec![tibalt], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, tibalt, CounterKind::Loyalty), 6);

    cross_turn(&mut e, p0, p1);
    e.dev_state_mut(p0).unwrap().players[0]
        .mana_pool
        .add(ManaColor::Colorless, 2);
    e.refresh_offer();
    e.apply(
        p0,
        PlayerAction::ActivateAbility {
            source: wiz,
            ability_index: 0,
        },
    )
    .unwrap();
    assert_eq!(e.state().players[0].mana_pool.total(), 3);
    let bolt = in_hand(&e, p0, lightning_bolt()).expect("Bolt");
    let tib_hand = in_hand(&e, p0, tibalt_rakish_instigator()).expect("Tibalt");
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        panic!("expected priority, got {:?}", e.pending());
    };
    assert!(!legal.castable.contains(&bolt));
    assert!(legal.castable.contains(&tib_hand));

    let hand_before = e.state().zones.list(ZoneLocation::Hand(p0)).len();
    activate(&mut e, p0, commodore_guff(), 2);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 2
    );
    assert_eq!(e.state().players[1].life, 18);
    assert_eq!(counters_on(&e, guff, CounterKind::Loyalty), 3);
}
