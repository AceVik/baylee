//! `crates/cards/sets/2007/src/lrw/nova_chaser.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn nova_chaser() -> CardIndex {
    card_index("997f5847-04c2-498a-a294-d3355fbb7424")
}

fn incandescent_soulstoke() -> CardIndex {
    card_index("934bd9f9-937b-4c6b-a849-012ae6bd3321")
}

#[test]
fn nova_chaser_champions_elemental_tramples_and_returns_on_death() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, mountain())
            .battlefield(0, &[incandescent_soulstoke()])
            .battlefield(1, &[llanowar_elves()])
            .hand(0, &[nova_chaser(), hero_s_downfall()]),
    );
    let soulstoke = on_battlefield(&e, p0, incandescent_soulstoke()).expect("Soulstoke");
    let blocker = on_battlefield(&e, p1, llanowar_elves()).expect("opp Elf");
    float_all_mana(&mut e, p0, 7);
    cast_with_floating(&mut e, p0, nova_chaser());
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    choose_objects(&mut e, p0, vec![soulstoke]);
    pass_until(&mut e, stack_is_empty);

    let chaser = on_battlefield(&e, p0, nova_chaser()).expect("Nova Chaser");
    assert_eq!(pt(&e, chaser), (10, 2));
    assert_eq!(
        e.state().object(soulstoke).expect("exiled").zone,
        Zone::Exile
    );

    cross_turn(&mut e, p0, p1);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(chaser, Defender::Player(p1))],
        },
    )
    .unwrap();
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseBlockers { .. })
    });
    e.apply(
        p1,
        PlayerAction::DeclareBlockers {
            blockers: vec![(blocker, chaser)],
        },
    )
    .unwrap();
    finish_combat(&mut e);
    assert_eq!(e.state().players[1].life, 11);

    float_all_mana(&mut e, p0, 3);
    cast_with_floating(&mut e, p0, hero_s_downfall());
    choose_targets(&mut e, p0, vec![chaser], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state()
            .object(soulstoke)
            .expect("returned Soulstoke")
            .zone,
        Zone::Battlefield
    );
}
