//! `crates/cards/sets/2008/src/mor/nevermaker.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn nevermaker() -> CardIndex {
    card_index("38a2ef3e-3311-4e0a-807d-e5ccdd05af49")
}

#[test]
fn nevermaker_evoke_puts_target_nonland_permanent_on_top_of_library() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, island())
            .battlefield(1, &[gray_ogre(), island()])
            .hand(0, &[nevermaker()]),
    );
    let ogre = on_battlefield(&e, p1, gray_ogre()).expect("opp Ogre");
    let opp_island = on_battlefield(&e, p1, island()).expect("opp Island");

    float_all_mana(&mut e, p0, 4);
    cast_with_floating(&mut e, p0, nevermaker());
    let evoke = choose_cast_kind(&e, CastModeKind::Alternative(0));
    e.apply(p0, PlayerAction::ChooseMode(evoke)).unwrap();
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!();
    };
    assert!(options.contains(&ogre));
    assert!(!options.contains(&opp_island));
    choose_targets(&mut e, p0, vec![ogre], vec![]);
    pass_until(&mut e, stack_is_empty);

    assert!(on_battlefield(&e, p0, nevermaker()).is_none());
    assert_eq!(
        e.state()
            .zones
            .list(ZoneLocation::Library(p1))
            .last()
            .copied(),
        Some(ogre)
    );
}
