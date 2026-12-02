//! `crates/cards/sets/2008/src/mor/supreme_exemplar.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn supreme_exemplar() -> CardIndex {
    card_index("bb9ed5c8-0437-4705-9133-9863786e6af8")
}

#[test]
fn supreme_exemplar_champions_elemental_and_returns_when_destroyed() {
    let (mut e, p0, _p1) = cr_start(
        Duel::new(SEED, island())
            .battlefield(0, &[earth_elemental()])
            .hand(0, &[supreme_exemplar(), hero_s_downfall()]),
    );
    let elem = on_battlefield(&e, p0, earth_elemental()).expect("Elemental");
    float_all_mana(&mut e, p0, 10);
    cast_with_floating(&mut e, p0, supreme_exemplar());
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    choose_objects(&mut e, p0, vec![elem]);
    pass_until(&mut e, stack_is_empty);

    let exemplar = on_battlefield(&e, p0, supreme_exemplar()).expect("Exemplar");
    assert_eq!(pt(&e, exemplar), (10, 10));
    assert!(keywords(&e, exemplar).contains(KeywordSet::FLYING));
    assert_eq!(e.state().object(elem).expect("exiled").zone, Zone::Exile);

    cast_with_floating(&mut e, p0, hero_s_downfall());
    choose_targets(&mut e, p0, vec![exemplar], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().object(elem).expect("returned").zone,
        Zone::Battlefield
    );
}
