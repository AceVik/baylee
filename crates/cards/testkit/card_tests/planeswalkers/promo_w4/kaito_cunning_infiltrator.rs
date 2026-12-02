//! `crates/cards/sets/2024-q4/src/fdn/kaito_cunning_infiltrator.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn kaito_cunning_infiltrator() -> CardIndex {
    card_index("f6d3f145-00e0-47cd-91d8-0381c19a000d")
}

#[test]
fn kaito_cunning_infiltrator_loots_triggers_on_damage_and_emblem_ninjas() {
    let (mut e, p0, p1) = pw_start(
        Duel::new(SEED, island())
            .battlefield(0, &[kaito_cunning_infiltrator(), gray_ogre()])
            .battlefield(1, &[serra_angel()])
            .hand(0, &[island()])
            .hand(1, &[lightning_bolt()]),
    );
    let kaito = on_battlefield(&e, p0, kaito_cunning_infiltrator()).expect("Kaito");
    let ogre = on_battlefield(&e, p0, gray_ogre()).expect("Ogre");
    let drop_island = in_hand(&e, p0, island()).expect("Island");

    activate(&mut e, p0, kaito_cunning_infiltrator(), 1);
    choose_targets(&mut e, p0, vec![ogre], vec![]);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    choose_objects(&mut e, p0, vec![drop_island]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(counters_on(&e, kaito, CounterKind::Loyalty), 4);
    assert!(keywords(&e, ogre).contains(KeywordSet::UNBLOCKABLE));
    assert_eq!(
        e.state().object(drop_island).expect("discarded").zone,
        Zone::Graveyard
    );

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
        matches!(eng.pending(), Pending::ChooseBlockers { .. })
    });
    let Pending::ChooseBlockers { blockers, .. } = e.pending().clone() else {
        panic!("expected ChooseBlockers, got {:?}", e.pending());
    };
    assert!(blockers.is_empty());
    e.apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut e, |eng| {
        eng.state().turn.phase == Phase::SecondMain && stack_is_empty(eng)
    });
    assert_eq!(counters_on(&e, kaito, CounterKind::Loyalty), 5);

    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, kaito_cunning_infiltrator(), 2);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(tokens_of(&e, p0).len(), 1);
    assert_eq!(pt(&e, tokens_of(&e, p0)[0]), (2, 1));

    set_loyalty(&mut e, p0, kaito, 9);
    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, kaito_cunning_infiltrator(), 3);
    pass_until(&mut e, stack_is_empty);
    reach_their_main_phase(&mut e, p1);
    float_all_mana(&mut e, p1, 2);
    cast_with_floating(&mut e, p1, lightning_bolt());
    choose_targets(&mut e, p1, vec![], vec![p0]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(tokens_of(&e, p0).len(), 2);
}
