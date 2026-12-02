//! `crates/cards/sets/2007/src/lrw/immaculate_magistrate.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn immaculate_magistrate() -> CardIndex {
    card_index("e6e38bd4-e6dc-400b-8e08-956726842dc4")
}

#[test]
fn immaculate_magistrate_puts_counters_equal_to_elves_you_control() {
    let (mut e, p0, _p1) = cr_start(
        Duel::new(SEED, forest())
            .battlefield(0, &[immaculate_magistrate(), llanowar_elves(), gray_ogre()]),
    );
    let ogre = on_battlefield(&e, p0, gray_ogre()).expect("Ogre");

    activate(&mut e, p0, immaculate_magistrate(), 0);
    choose_targets(&mut e, p0, vec![ogre], vec![]);
    pass_until(&mut e, stack_is_empty);

    assert_eq!(counters_on(&e, ogre, CounterKind::P1P1), 2);
    assert_eq!(pt(&e, ogre), (4, 4));
}
