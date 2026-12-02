//! `crates/cards/sets/2007/src/lrw/aethersnipe.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn aethersnipe() -> CardIndex {
    card_index("3e0be003-4f42-4917-b85d-46baf2afd734")
}

#[test]
fn aethersnipe_evoke_bounces_nonland_permanent_and_sacrifices_self() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, island())
            .battlefield(1, &[sol_ring()])
            .hand(0, &[aethersnipe()]),
    );
    let ring = on_battlefield(&e, p1, sol_ring()).expect("opp Sol Ring");
    float_all_mana(&mut e, p0, 3);
    cast_with_floating(&mut e, p0, aethersnipe());
    let evoke = choose_cast_kind(&e, CastModeKind::Alternative(0));
    e.apply(p0, PlayerAction::ChooseMode(evoke)).unwrap();

    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseTargets { .. })
    });
    choose_targets(&mut e, p0, vec![ring], vec![]);
    pass_until(&mut e, stack_is_empty);

    assert!(on_battlefield(&e, p0, aethersnipe()).is_none());
    assert_eq!(
        e.state().object(ring).expect("bounced Sol Ring").zone,
        Zone::Hand
    );
}
