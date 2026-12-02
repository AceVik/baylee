//! `crates/cards/sets/2008/src/mor/spitebellows.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn spitebellows() -> CardIndex {
    card_index("fee18f57-4ae5-4df8-af3b-f82ed2157ac3")
}

#[test]
fn spitebellows_evoke_deals_six_damage_to_target_creature() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, mountain())
            .battlefield(1, &[serra_angel()])
            .hand(0, &[spitebellows()]),
    );
    let angel = on_battlefield(&e, p1, serra_angel()).expect("opp Angel");
    float_all_mana(&mut e, p0, 3);
    cast_with_floating(&mut e, p0, spitebellows());
    let evoke = choose_cast_kind(&e, CastModeKind::Alternative(0));
    e.apply(p0, PlayerAction::ChooseMode(evoke)).unwrap();

    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseTargets { .. })
    });
    choose_targets(&mut e, p0, vec![angel], vec![]);
    pass_until(&mut e, stack_is_empty);

    assert!(on_battlefield(&e, p0, spitebellows()).is_none());
    assert_eq!(
        e.state().object(angel).expect("killed Angel").zone,
        Zone::Graveyard
    );
}
