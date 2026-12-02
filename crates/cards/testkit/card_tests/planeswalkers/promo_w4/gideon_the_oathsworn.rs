//! `crates/cards/sets/2019/src/war/gideon_the_oathsworn.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn gideon_the_oathsworn() -> CardIndex {
    card_index("19a81aa7-823b-43fa-abc2-b2700a122bc1")
}

#[test]
fn gideon_the_oathsworn_non_gideon_trigger_animation_prevent_and_exile() {
    let (mut e, p0, p1) = pw_start(
        Duel::new(SEED, plains())
            .battlefield(0, &[gideon_the_oathsworn(), gray_ogre(), llanowar_elves()])
            .battlefield(1, &[serra_angel()])
            .hand(0, &[lightning_bolt()]),
    );
    let gideon = on_battlefield(&e, p0, gideon_the_oathsworn()).expect("Gideon");
    let ogre = on_battlefield(&e, p0, gray_ogre()).expect("Ogre");
    let elf = on_battlefield(&e, p0, llanowar_elves()).expect("Elf");
    let angel = on_battlefield(&e, p1, serra_angel()).expect("opp Angel");

    activate(&mut e, p0, gideon_the_oathsworn(), 1);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, gideon, CounterKind::Loyalty), 6);
    assert!(types(&e, gideon).contains(TypeSet::CREATURE));
    assert!(types(&e, gideon).contains(TypeSet::PLANESWALKER));
    assert_eq!(pt(&e, gideon), (5, 5));

    float_all_mana(&mut e, p0, 2);
    cast_with_floating(&mut e, p0, lightning_bolt());
    choose_targets(&mut e, p0, vec![gideon], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, gideon, CounterKind::Loyalty), 6);

    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, gideon_the_oathsworn(), 1);
    pass_until(&mut e, stack_is_empty);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareAttackers {
            attackers: vec![
                (gideon, Defender::Player(p1)),
                (ogre, Defender::Player(p1)),
                (elf, Defender::Player(p1)),
            ],
        },
    )
    .unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, ogre, CounterKind::P1P1), 1);
    assert_eq!(counters_on(&e, elf, CounterKind::P1P1), 1);
    assert_eq!(counters_on(&e, gideon, CounterKind::P1P1), 0);

    set_loyalty(&mut e, p0, gideon, 10);
    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, gideon_the_oathsworn(), 2);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().object(gideon).expect("Gideon").zone, Zone::Exile);
    assert_eq!(
        e.state().object(angel).expect("opp Angel").zone,
        Zone::Exile
    );
    assert_eq!(
        e.state().object(ogre).expect("own Ogre").zone,
        Zone::Battlefield
    );
}
