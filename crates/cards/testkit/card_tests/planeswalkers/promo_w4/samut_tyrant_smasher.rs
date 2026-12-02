//! `crates/cards/sets/2019/src/pwar/samut_tyrant_smasher.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn samut_tyrant_smasher() -> CardIndex {
    card_index("80405d7a-f533-44bd-ac85-890476cf2b78")
}

#[test]
fn samut_tyrant_smasher_grants_haste_pumps_and_scries() {
    let (mut e, p0, p1) = pw_start(
        Duel::new(SEED, mountain())
            .battlefield(0, &[samut_tyrant_smasher()])
            .hand(0, &[gray_ogre()]),
    );
    let samut = on_battlefield(&e, p0, samut_tyrant_smasher()).expect("Samut");
    float_all_mana(&mut e, p0, 4);
    cast_with_floating(&mut e, p0, gray_ogre());
    pass_until(&mut e, stack_is_empty);
    let ogre = on_battlefield(&e, p0, gray_ogre()).expect("Ogre");
    assert!(keywords(&e, ogre).contains(KeywordSet::HASTE));

    activate(&mut e, p0, samut_tyrant_smasher(), 1);
    choose_targets(&mut e, p0, vec![ogre], vec![]);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::Arrange { .. })
    });
    let Pending::Arrange { cards, .. } = e.pending().clone() else {
        unreachable!();
    };
    e.apply(p0, look_answer(&cards, &[])).unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, samut, CounterKind::Loyalty), 4);
    assert_eq!(pt(&e, ogre), (4, 3));

    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(ogre, Defender::Player(p1))],
        },
    )
    .unwrap();
    pass_until(&mut e, |eng| {
        eng.state().turn.phase == Phase::SecondMain && stack_is_empty(eng)
    });
    assert_eq!(e.state().players[1].life, 16);
}
