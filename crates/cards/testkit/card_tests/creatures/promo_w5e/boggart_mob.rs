//! `crates/cards/sets/2007/src/lrw/boggart_mob.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn boggart_mob() -> CardIndex {
    card_index("f5e2da6c-35fa-4f46-bfae-8ac8907c8300")
}

#[test]
fn boggart_mob_champions_goblin_and_spawns_token_on_combat_damage() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, swamp())
            .battlefield(0, &[festering_goblin()])
            .hand(0, &[boggart_mob(), hero_s_downfall()]),
    );
    let gob = on_battlefield(&e, p0, festering_goblin()).expect("Goblin");
    float_all_mana(&mut e, p0, 7);
    cast_with_floating(&mut e, p0, boggart_mob());
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    choose_objects(&mut e, p0, vec![gob]);
    pass_until(&mut e, stack_is_empty);
    let mob = on_battlefield(&e, p0, boggart_mob()).expect("Boggart Mob");
    assert_eq!(e.state().object(gob).expect("championed").zone, Zone::Exile);

    cross_turn(&mut e, p0, p1);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(mob, Defender::Player(p1))],
        },
    )
    .unwrap();
    finish_combat(&mut e);
    assert_eq!(e.state().players[1].life, 15);
    assert_eq!(tokens_of(&e, p0).len(), 1);
    assert_eq!(pt(&e, tokens_of(&e, p0)[0]), (1, 1));

    float_all_mana(&mut e, p0, 3);
    cast_with_floating(&mut e, p0, hero_s_downfall());
    choose_targets(&mut e, p0, vec![mob], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().object(gob).expect("returned Goblin").zone,
        Zone::Battlefield
    );
}
