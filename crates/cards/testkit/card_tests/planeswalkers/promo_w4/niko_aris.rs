//! `crates/cards/sets/2021-q1/src/khm/niko_aris.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn niko_aris() -> CardIndex {
    card_index("781162c4-9c0f-436c-b9a5-214e60e009e4")
}

#[test]
fn niko_aris_shards_unblockable_bounce_and_drawn_damage() {
    let (mut e, p0, p1) = pw_start(
        Duel::new(SEED, island())
            .battlefield(0, &[gray_ogre()])
            .battlefield(1, &[serra_angel()])
            .hand(0, &[niko_aris()]),
    );
    let ogre = on_battlefield(&e, p0, gray_ogre()).expect("Ogre");
    let foe_angel = on_battlefield(&e, p1, serra_angel()).expect("opp Angel");

    float_all_mana(&mut e, p0, 6);
    cast_with_floating(&mut e, p0, niko_aris());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let normal = choose_cast_kind(&e, CastModeKind::Normal);
        e.apply(p0, PlayerAction::ChooseMode(normal)).unwrap();
    }
    e.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(tokens_of(&e, p0).len(), 2);

    activate(&mut e, p0, niko_aris(), 1);
    choose_targets(&mut e, p0, vec![ogre], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert!(keywords(&e, ogre).contains(KeywordSet::UNBLOCKABLE));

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
    assert_eq!(e.state().players[1].life, 18);
    assert_eq!(
        e.state().object(ogre).expect("bounced Ogre").zone,
        Zone::Hand
    );

    cross_turn(&mut e, p0, p1);
    let shard = tokens_of(&e, p0)[0];
    float_all_mana(&mut e, p0, 3);
    e.apply(
        p0,
        PlayerAction::ActivateAbility {
            source: shard,
            ability_index: 0,
        },
    )
    .unwrap();
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::Arrange { .. })
    });
    let Pending::Arrange { cards, .. } = e.pending().clone() else {
        unreachable!();
    };
    e.apply(p0, look_answer(&cards, &[])).unwrap();
    pass_until(&mut e, stack_is_empty);

    e.dev_state_mut(p1).unwrap().set_tapped(foe_angel, true);
    e.refresh_offer();
    activate(&mut e, p0, niko_aris(), 2);
    choose_targets(&mut e, p0, vec![foe_angel], vec![]);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().object(foe_angel).expect("killed Angel").zone,
        Zone::Graveyard
    );

    cross_turn(&mut e, p0, p1);
    activate(&mut e, p0, niko_aris(), 3);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(tokens_of(&e, p0).len(), 2);
}
