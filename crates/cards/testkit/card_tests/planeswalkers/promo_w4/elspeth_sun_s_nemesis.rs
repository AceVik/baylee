//! `crates/cards/sets/2020/src/pthb/elspeth_sun_s_nemesis.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn elspeth_sun_s_nemesis() -> CardIndex {
    card_index("faf296b0-59e5-4ec9-9912-e5e21c0ce9f5")
}

#[test]
fn elspeth_sun_s_nemesis_modes_and_escape_from_graveyard() {
    let (mut e, p0, p1) = pw_start(
        Duel::new(SEED, plains())
            .battlefield(0, &[elspeth_sun_s_nemesis(), gray_ogre(), llanowar_elves()])
            .hand(0, &[plains(), plains(), plains(), plains()]),
    );
    let elspeth = on_battlefield(&e, p0, elspeth_sun_s_nemesis()).expect("Elspeth");
    let ogre = on_battlefield(&e, p0, gray_ogre()).expect("Ogre");
    let elf = on_battlefield(&e, p0, llanowar_elves()).expect("Elf");
    for _ in 0..4 {
        let _ = hand_to_graveyard(&mut e, p0, plains());
    }

    activate(&mut e, p0, elspeth_sun_s_nemesis(), 1);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, elspeth, CounterKind::Loyalty), 3);
    assert_eq!(tokens_of(&e, p0).len(), 2);

    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, elspeth_sun_s_nemesis(), 2);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().players[0].life, 25);
    assert_eq!(
        e.state().object(elspeth).expect("Elspeth").zone,
        Zone::Graveyard
    );

    float_all_mana(&mut e, p0, 6);
    e.apply(p0, PlayerAction::CastSpell { card: elspeth })
        .unwrap();
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let escape = choose_cast_kind(&e, CastModeKind::Escape);
        e.apply(p0, PlayerAction::ChooseMode(escape)).unwrap();
    }
    let Pending::ChooseCards {
        options,
        min,
        max,
        prompt: ChoicePrompt::CostExile,
        ..
    } = e.pending().clone()
    else {
        panic!("expected escape exile choice, got {:?}", e.pending());
    };
    assert_eq!((min, max), (4, 4));
    choose_objects(&mut e, p0, options[..4].to_vec());
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().zones.list(ZoneLocation::Exile(p0)).len(), 4);
    let escaped = on_battlefield(&e, p0, elspeth_sun_s_nemesis()).expect("escaped Elspeth");
    assert_eq!(counters_on(&e, escaped, CounterKind::Loyalty), 5);

    activate(&mut e, p0, elspeth_sun_s_nemesis(), 0);
    choose_targets(&mut e, p0, vec![ogre, elf], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(pt(&e, ogre), (4, 3));
    assert_eq!(pt(&e, elf), (3, 2));
}
