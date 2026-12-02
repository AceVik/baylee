//! `crates/cards/sets/2007/src/lrw/changeling_titan.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn changeling_titan() -> CardIndex {
    card_index("c1409a11-3780-40e4-abe6-df53d26b2dd6")
}

#[test]
fn changeling_titan_champions_or_sacrifices_on_empty_board() {
    let (mut e, p0, _p1) = cr_start(
        Duel::new(SEED, forest())
            .battlefield(0, &[llanowar_elves()])
            .hand(0, &[changeling_titan(), changeling_titan()]),
    );
    let elf = on_battlefield(&e, p0, llanowar_elves()).expect("Elf");
    float_all_mana(&mut e, p0, 10);

    cast_with_floating(&mut e, p0, changeling_titan());
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    choose_objects(&mut e, p0, vec![elf]);
    pass_until(&mut e, stack_is_empty);
    let titan = on_battlefield(&e, p0, changeling_titan()).expect("Titan");
    assert_eq!(pt(&e, titan), (7, 7));
    assert_eq!(e.state().object(elf).expect("exiled Elf").zone, Zone::Exile);
    assert!(
        e.state()
            .object(titan)
            .expect("Titan")
            .characteristics()
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::TREEFOLK)
    );

    let (mut empty_e, ep0, _) = cr_start(Duel::new(SEED, forest()).hand(0, &[changeling_titan()]));
    float_all_mana(&mut empty_e, ep0, 5);
    cast_with_floating(&mut empty_e, ep0, changeling_titan());
    pass_until(&mut empty_e, stack_is_empty);
    assert!(on_battlefield(&empty_e, ep0, changeling_titan()).is_none());
}
