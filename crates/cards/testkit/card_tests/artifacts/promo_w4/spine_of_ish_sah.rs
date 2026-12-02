//! `cards/artifacts/.../spine_of_ish_sah.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn spine_of_ish_sah() -> CardIndex {
    card_index("02f062f5-8012-4440-ac12-49fc49822106")
}

/// ETB destroys target permanent, and when Spine of Ish Sah dies it returns to
/// its owner's hand.
#[test]
fn spine_of_ish_sah_destroys_permanent_on_etb_and_returns_to_hand_on_death() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .battlefield(1, &[hill_giant()])
        .hand(0, &[spine_of_ish_sah(), disenchant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let giant = on_battlefield(&engine, p1, hill_giant()).expect("Hill Giant on board");

    // Cast Spine ({7}) -> ETB destroys p1's Hill Giant.
    let seven_lands: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(7).collect();
    tap_mana_where(&mut engine, p0, |id| seven_lands.contains(&id));
    cast_with_floating(&mut engine, p0, spine_of_ish_sah());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![giant],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    let spine = on_battlefield(&engine, p0, spine_of_ish_sah()).expect("Spine on board");
    assert_eq!(engine.state().object(giant).unwrap().zone, Zone::Graveyard);

    // Disenchant Spine -> dies trigger returns it to owner's hand.
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, disenchant());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![spine],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, spine_of_ish_sah()).is_none());
    assert!(in_hand(&engine, p0, spine_of_ish_sah()).is_some());
}
