//! `Swift Kick` — `{3}{R}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn swift_kick() -> CardIndex {
    card_index("8c54fd75-e89f-490e-90dd-788f22b6e316")
}

/// Oracle: "Target creature you control gets +1/+0 until end of turn. It fights target creature you don't control."
#[test]
fn swift_kick_pumps_before_fighting_and_trades_against_opponent_creature() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[swift_kick()])
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                index::HILL_GIANT,
            ],
        )
        .battlefield(1, &[index::AZURE_DRAKE])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let giant = on_battlefield(&engine, p0, index::HILL_GIANT).unwrap();
    let drake = on_battlefield(&engine, p1, index::AZURE_DRAKE).unwrap();

    cast_from_hand(&mut engine, p0, swift_kick());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!(
            "expected own fighter target choice, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(options, vec![giant]);
    aim_at(&mut engine, p0, giant);

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!(
            "expected opponent foe target choice, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(options, vec![drake]);
    aim_at(&mut engine, p0, drake);

    pass_until(&mut engine, stack_is_empty);

    // 4/3 Giant kills 2/4 Drake and survives with 2 damage marked.
    assert!(in_graveyard(&engine, p1, index::AZURE_DRAKE).is_some());
    assert!(on_battlefield(&engine, p0, index::HILL_GIANT).is_some());
    assert_eq!(pt(&engine, giant), (4, 3));
    assert_eq!(partials_w1b_kit::damage_on(&engine, giant), 2);

    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    assert_eq!(pt(&engine, giant), (3, 3));
    assert_eq!(partials_w1b_kit::damage_on(&engine, giant), 0);
}
