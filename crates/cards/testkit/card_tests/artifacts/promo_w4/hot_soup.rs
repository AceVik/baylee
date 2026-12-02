//! `cards/artifacts/.../hot_soup.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn hot_soup() -> CardIndex {
    card_index("a853e48b-1e15-4492-a5b4-9924b1a4cf9a")
}

/// Equipped creature can't be blocked, and any damage dealt to it triggers
/// its destruction even when that damage isn't lethal.
#[test]
fn hot_soup_grants_unblockable_and_destroys_bearer_when_dealt_damage() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                hot_soup(),
                serra_angel(),
                mountain(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .battlefield(1, &[serra_angel()])
        .hand(0, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let angel = on_battlefield(&engine, p0, serra_angel()).expect("p0 Serra Angel on board");

    // Equip {3} onto 4/4 Serra Angel.
    tap_all_mana_but(&mut engine, p0, Some(mountain()));
    activate(&mut engine, p0, hot_soup(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![angel],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(keywords(&engine, angel).contains(KeywordSet::UNBLOCKABLE));

    // Opponent's flying Serra Angel cannot block Hot Soup bearer.
    let blocks = attack_and_collect_blocks(&mut engine, angel, p1);
    assert!(blocks.is_empty());
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert_eq!(engine.state().players[1].life, 16);

    // Deal nonlethal 3 damage with Lightning Bolt: Hot Soup trigger destroys Serra Angel.
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, lightning_bolt());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![angel],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(angel).unwrap().zone, Zone::Graveyard);
}
