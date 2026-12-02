//! `crates/cards/sets/2008/src/mor/unstoppable_ash.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn unstoppable_ash() -> CardIndex {
    card_index("4c0fa2f9-721e-45ac-ad74-68ad2523c658")
}

fn ashenmoor_gouger() -> CardIndex {
    card_index("eaedc09f-43b8-42db-a645-0ac3baf1de12")
}

#[test]
fn unstoppable_ash_champions_warrior_and_pumps_toughness_when_blocked() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, forest())
            .battlefield(0, &[ashenmoor_gouger()])
            .battlefield(1, &[serra_angel()])
            .hand(0, &[unstoppable_ash(), hero_s_downfall()]),
    );
    let gouger = on_battlefield(&e, p0, ashenmoor_gouger()).expect("Warrior");
    let angel = on_battlefield(&e, p1, serra_angel()).expect("opp Angel");

    float_all_mana(&mut e, p0, 4);
    cast_with_floating(&mut e, p0, unstoppable_ash());
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    choose_objects(&mut e, p0, vec![gouger]);
    pass_until(&mut e, stack_is_empty);

    let ash = on_battlefield(&e, p0, unstoppable_ash()).expect("Unstoppable Ash");
    assert!(keywords(&e, ash).contains(KeywordSet::TRAMPLE));
    assert_eq!(
        e.state().object(gouger).expect("championed").zone,
        Zone::Exile
    );

    cross_turn(&mut e, p0, p1);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(ash, Defender::Player(p1))],
        },
    )
    .unwrap();
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseBlockers { .. })
    });
    e.apply(
        p1,
        PlayerAction::DeclareBlockers {
            blockers: vec![(angel, ash)],
        },
    )
    .unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(pt(&e, ash), (5, 10));
    finish_combat(&mut e);

    assert_eq!(
        e.state().object(angel).expect("killed Angel").zone,
        Zone::Graveyard
    );
    assert_eq!(
        e.state().object(ash).expect("Ash survived").zone,
        Zone::Battlefield
    );
    assert_eq!(e.state().players[1].life, 19);

    float_all_mana(&mut e, p0, 3);
    cast_with_floating(&mut e, p0, hero_s_downfall());
    choose_targets(&mut e, p0, vec![ash], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().object(gouger).expect("returned Warrior").zone,
        Zone::Battlefield
    );
}
