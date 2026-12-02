//! `crates/cards/sets/2008/src/mor/festercreep.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn festercreep() -> CardIndex {
    card_index("0f7f841a-1913-4396-9c94-bbd49dfdb9d1")
}

#[test]
fn festercreep_removes_counter_to_shrink_all_other_creatures() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, swamp())
            .battlefield(1, &[gray_ogre(), llanowar_elves()])
            .hand(0, &[festercreep()]),
    );
    let ogre = on_battlefield(&e, p1, gray_ogre()).expect("opp Ogre");
    let elf = on_battlefield(&e, p1, llanowar_elves()).expect("opp Elf");

    float_all_mana(&mut e, p0, 4);
    cast_with_floating(&mut e, p0, festercreep());
    pass_until(&mut e, stack_is_empty);
    let creep = on_battlefield(&e, p0, festercreep()).expect("Festercreep");
    assert_eq!(counters_on(&e, creep, CounterKind::P1P1), 1);

    activate(&mut e, p0, festercreep(), 0);
    pass_until(&mut e, stack_is_empty);

    assert_eq!(
        e.state().object(creep).expect("0/0 died").zone,
        Zone::Graveyard
    );
    assert_eq!(
        e.state().object(elf).expect("1/1 died").zone,
        Zone::Graveyard
    );
    assert_eq!(pt(&e, ogre), (1, 1));

    cross_turn(&mut e, p0, p1);
    assert_eq!(pt(&e, ogre), (2, 2));
}
