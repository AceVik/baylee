//! `crates/cards/sets/2007/src/lrw/horde_of_notions.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn horde_of_notions() -> CardIndex {
    card_index("a7656948-4d7d-47f7-b8a1-fc9716155e37")
}

#[test]
fn horde_of_notions_plays_target_elemental_from_graveyard_for_free() {
    let (mut e, p0, _p1) = cr_start(
        Duel::new(SEED, forest())
            .battlefield(0, &[horde_of_notions()])
            .hand(0, &[earth_elemental()]),
    );
    let horde = on_battlefield(&e, p0, horde_of_notions()).expect("Horde");
    assert!(keywords(&e, horde).contains(KeywordSet::VIGILANCE));
    assert!(keywords(&e, horde).contains(KeywordSet::TRAMPLE));
    assert!(keywords(&e, horde).contains(KeywordSet::HASTE));
    let dead_elem = hand_to_graveyard(&mut e, p0, earth_elemental());

    float_all_mana(&mut e, p0, 1);
    activate(&mut e, p0, horde_of_notions(), 0);
    choose_targets(&mut e, p0, vec![dead_elem], vec![]);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    choose_objects(&mut e, p0, vec![dead_elem]);
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        e.apply(p0, PlayerAction::ChooseMode(0)).unwrap();
    }
    pass_until(&mut e, stack_is_empty);

    assert_eq!(
        e.state().object(dead_elem).expect("recast Elemental").zone,
        Zone::Battlefield
    );
    assert_eq!(e.state().players[0].mana_pool.total(), 0);
}
