//! `crates/cards/sets/2020/src/m21/garruk_savage_herald.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn garruk_savage_herald() -> CardIndex {
    card_index("fc762e40-84c1-4762-82f7-a0fc4f6fd522")
}

#[test]
fn garruk_savage_herald_reveals_creature_bites_and_assigns_unblocked() {
    let (mut e, p0, p1) = pw_start(
        Duel::new(SEED, forest())
            .battlefield(0, &[garruk_savage_herald(), earth_elemental()])
            .battlefield(1, &[gray_ogre(), earth_elemental()])
            .hand(0, &[llanowar_elves()]),
    );
    let garruk = on_battlefield(&e, p0, garruk_savage_herald()).expect("Garruk");
    let angel = on_battlefield(&e, p0, earth_elemental()).expect("Elemental");
    let foe_ogre = on_battlefield(&e, p1, gray_ogre()).expect("foe Ogre");
    let foe_elem = on_battlefield(&e, p1, earth_elemental()).expect("foe Elemental");
    let top_elf = hand_to_library_top(&mut e, p0, llanowar_elves());

    activate(&mut e, p0, garruk_savage_herald(), 0);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, garruk, CounterKind::Loyalty), 6);
    assert_eq!(e.state().object(top_elf).expect("Elf").zone, Zone::Hand);

    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, garruk_savage_herald(), 1);
    choose_targets(&mut e, p0, vec![angel], vec![]);
    choose_targets(&mut e, p0, vec![foe_ogre], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().object(foe_ogre).expect("dead Ogre").zone,
        Zone::Graveyard
    );

    set_loyalty(&mut e, p0, garruk, 7);
    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, garruk_savage_herald(), 2);
    pass_until(&mut e, stack_is_empty);

    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(angel, Defender::Player(p1))],
        },
    )
    .unwrap();
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseBlockers { .. })
    });
    e.apply(
        p1,
        PlayerAction::DeclareBlockers {
            blockers: vec![(foe_elem, angel)],
        },
    )
    .unwrap();
    pass_until(&mut e, |eng| matches!(eng.pending(), Pending::YesNo { .. }));
    assert!(matches!(
        e.pending(),
        Pending::YesNo {
            prompt: YesNoPrompt::AssignDamageAsThoughUnblocked { .. },
            ..
        }
    ));
    e.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().players[1].life, 16);
    assert_eq!(e.state().object(foe_elem).expect("Elemental").damage, 0);
}
