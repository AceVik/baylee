//! `crates/cards/sets/2007/src/lrw/ingot_chewer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn ingot_chewer() -> CardIndex {
    card_index("127795e6-3f0e-4318-95ad-ccb1912580ac")
}

#[test]
fn ingot_chewer_evoke_destroys_target_artifact_and_sacrifices_self() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, mountain())
            .battlefield(1, &[sol_ring()])
            .hand(0, &[ingot_chewer()]),
    );
    let ring = on_battlefield(&e, p1, sol_ring()).expect("opp Sol Ring");
    float_all_mana(&mut e, p0, 1);
    cast_with_floating(&mut e, p0, ingot_chewer());
    let evoke = choose_cast_kind(&e, CastModeKind::Alternative(0));
    e.apply(p0, PlayerAction::ChooseMode(evoke)).unwrap();

    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseTargets { .. })
    });
    choose_targets(&mut e, p0, vec![ring], vec![]);
    pass_until(&mut e, stack_is_empty);

    assert!(on_battlefield(&e, p0, ingot_chewer()).is_none());
    assert_eq!(
        e.state().object(ring).expect("destroyed Sol Ring").zone,
        Zone::Graveyard
    );
}
