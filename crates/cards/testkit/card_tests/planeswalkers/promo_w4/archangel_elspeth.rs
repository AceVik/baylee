//! `crates/cards/sets/2023-q2/src/mom/archangel_elspeth.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn archangel_elspeth() -> CardIndex {
    card_index("0b2481d6-97a0-4f92-b7e5-3451863fd7fb")
}

#[test]
fn archangel_elspeth_soldier_angel_blessing_and_mass_reanimate() {
    let (mut e, p0, p1) = pw_start(
        Duel::new(SEED, plains())
            .battlefield(0, &[archangel_elspeth(), gray_ogre()])
            .hand(0, &[llanowar_elves(), sol_ring(), serra_angel(), forest()]),
    );
    let elspeth = on_battlefield(&e, p0, archangel_elspeth()).expect("Elspeth");
    let ogre = on_battlefield(&e, p0, gray_ogre()).expect("Ogre");
    let elf = hand_to_graveyard(&mut e, p0, llanowar_elves());
    let ring = hand_to_graveyard(&mut e, p0, sol_ring());
    let big = hand_to_graveyard(&mut e, p0, serra_angel());
    let land = hand_to_graveyard(&mut e, p0, forest());

    activate(&mut e, p0, archangel_elspeth(), 0);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, elspeth, CounterKind::Loyalty), 5);
    let tokens = tokens_of(&e, p0);
    assert_eq!(tokens.len(), 1);
    assert_eq!(pt(&e, tokens[0]), (1, 1));
    assert!(keywords(&e, tokens[0]).contains(KeywordSet::LIFELINK));

    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, archangel_elspeth(), 1);
    choose_targets(&mut e, p0, vec![ogre], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(pt(&e, ogre), (4, 4));
    assert!(keywords(&e, ogre).contains(KeywordSet::FLYING));
    assert!(
        e.state()
            .object(ogre)
            .expect("Ogre")
            .characteristics()
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::ANGEL)
    );

    set_loyalty(&mut e, p0, elspeth, 6);
    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, archangel_elspeth(), 2);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(e.state().object(elf).expect("elf").zone, Zone::Battlefield);
    assert_eq!(
        e.state().object(ring).expect("ring").zone,
        Zone::Battlefield
    );
    assert_eq!(e.state().object(big).expect("big").zone, Zone::Graveyard);
    assert_eq!(e.state().object(land).expect("land").zone, Zone::Graveyard);
}
