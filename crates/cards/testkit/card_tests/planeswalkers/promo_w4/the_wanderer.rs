//! `crates/cards/sets/2019/src/pwar/the_wanderer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn the_wanderer() -> CardIndex {
    card_index("4c2196e5-6ed7-4cd2-b8e7-f01aff236569")
}

#[test]
fn the_wanderer_prevents_noncombat_damage_and_exiles_big_creature() {
    let (mut e, p0, p1) = pw_start(
        Duel::new(SEED, plains())
            .battlefield(0, &[the_wanderer(), gray_ogre()])
            .battlefield(1, &[serra_angel(), llanowar_elves()])
            .hand(0, &[lightning_bolt(), lightning_bolt(), lightning_bolt()]),
    );
    let wanderer = on_battlefield(&e, p0, the_wanderer()).expect("The Wanderer");
    let ogre = on_battlefield(&e, p0, gray_ogre()).expect("own Ogre");
    let foe_angel = on_battlefield(&e, p1, serra_angel()).expect("opp Angel");
    let foe_elf = on_battlefield(&e, p1, llanowar_elves()).expect("opp Elf");

    float_all_mana(&mut e, p0, 5);
    cast_with_floating(&mut e, p0, lightning_bolt());
    choose_targets(&mut e, p0, vec![], vec![p0]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().players[0].life, 20);

    cast_with_floating(&mut e, p0, lightning_bolt());
    choose_targets(&mut e, p0, vec![ogre], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().object(ogre).expect("Ogre").zone,
        Zone::Battlefield
    );
    assert_eq!(e.state().object(ogre).expect("Ogre").damage, 0);

    cast_with_floating(&mut e, p0, lightning_bolt());
    choose_targets(&mut e, p0, vec![wanderer], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, wanderer, CounterKind::Loyalty), 2);

    activate(&mut e, p0, the_wanderer(), 2);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected ChooseTargets, got {:?}", e.pending());
    };
    assert!(options.contains(&foe_angel));
    assert!(!options.contains(&foe_elf));
    choose_targets(&mut e, p0, vec![foe_angel], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().object(foe_angel).expect("exiled Angel").zone,
        Zone::Exile
    );
}
