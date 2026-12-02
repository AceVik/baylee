//! `crates/cards/sets/2008/src/mor/chameleon_colossus.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn chameleon_colossus() -> CardIndex {
    card_index("7b8f1458-c638-4907-9363-f7cc22d04605")
}

#[test]
fn chameleon_colossus_is_changeling_doubles_power_and_has_pro_black() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, forest())
            .battlefield(0, &[chameleon_colossus(), gray_ogre()])
            .hand(1, &[hero_s_downfall()]),
    );
    let colossus = on_battlefield(&e, p0, chameleon_colossus()).expect("Colossus");
    let chars = e
        .state()
        .object(colossus)
        .expect("Colossus")
        .characteristics();
    assert!(
        chars
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::DRAGON)
    );
    assert_eq!(pt(&e, colossus), (4, 4));

    float_all_mana(&mut e, p0, 8);
    activate(&mut e, p0, chameleon_colossus(), 1);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(pt(&e, colossus), (8, 8));

    activate(&mut e, p0, chameleon_colossus(), 1);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(pt(&e, colossus), (16, 16));

    reach_their_main_phase(&mut e, p1);
    assert_eq!(pt(&e, colossus), (4, 4));
    float_all_mana(&mut e, p1, 3);
    cast_with_floating(&mut e, p1, hero_s_downfall());
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected ChooseTargets, got {:?}", e.pending());
    };
    assert!(!options.contains(&colossus));
}
