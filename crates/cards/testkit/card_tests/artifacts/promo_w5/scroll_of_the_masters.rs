//! `cards/artifacts/.../scroll_of_the_masters.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn scroll_of_the_masters() -> CardIndex {
    card_index("f2c7adde-492b-4585-8385-42d7e0d6e914")
}

/// Gains a lore counter whenever you cast a noncreature spell (ignoring
/// creatures and opponent spells) and pumps target creature you control
/// `+1/+1` per lore counter for `{3}, {T}`.
#[test]
fn scroll_of_the_masters_counts_noncreature_casts_and_pumps_your_creature() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                scroll_of_the_masters(),
                gray_ogre(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .battlefield(1, &[mountain()])
        .hand(0, &[lightning_bolt(), ornithopter(), lightning_bolt()])
        .hand(1, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let scroll = on_battlefield(&engine, p0, scroll_of_the_masters()).expect("Scroll on board");
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");

    // 1. Casting creature Ornithopter does NOT add a lore counter.
    cast_with_floating(&mut engine, p0, ornithopter());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, scroll, CounterKind::Lore), 0);

    // 2. Casting two red instants gives 2 lore counters.
    let two_lands: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(2).collect();
    tap_mana_where(&mut engine, p0, |id| two_lands.contains(&id));
    for _ in 0..2 {
        cast_with_floating(&mut engine, p0, lightning_bolt());
        pass_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        engine
            .apply(
                p0,
                PlayerAction::ChooseTargets {
                    objects: vec![],
                    players: vec![p1],
                },
            )
            .unwrap();
        pass_until(&mut engine, stack_is_empty);
    }
    assert_eq!(counters_on(&engine, scroll, CounterKind::Lore), 2);

    // 3. Activate {3}, {T}: Gray Ogre gets +2/+2 until EOT (4/4).
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, scroll_of_the_masters(), 1);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ogre],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, ogre), (4, 4));

    // Opponent casting Lightning Bolt does NOT add a lore counter, and pump expires.
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(pt(&engine, ogre), (2, 2));
    tap_all_mana(&mut engine, p1);
    cast_with_floating(&mut engine, p1, lightning_bolt());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, scroll, CounterKind::Lore), 2);
}
