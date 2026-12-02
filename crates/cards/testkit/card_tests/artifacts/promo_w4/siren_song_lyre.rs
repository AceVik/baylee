//! `cards/artifacts/.../siren_song_lyre.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn siren_song_lyre() -> CardIndex {
    card_index("400da7e6-43f8-4539-8959-ec60a3cc431b")
}

/// Equip `{2}` grants `{2}, {T}: Tap target creature`, which pays by tapping
/// the equipped creature rather than the Equipment.
#[test]
fn siren_song_lyre_grants_tap_creature_ability_to_equipped_creature() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                siren_song_lyre(),
                gray_ogre(),
                plains(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .battlefield(1, &[hill_giant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let lyre = on_battlefield(&engine, p0, siren_song_lyre()).expect("Lyre on board");
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");
    let giant = on_battlefield(&engine, p1, hill_giant()).expect("Hill Giant on board");
    let granted = baylee_engine::choice::granted_ability(0);

    assert!(!priority_offer(&engine).abilities.contains(&(ogre, granted)));

    // Equip {2}.
    let two_lands: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(2).collect();
    tap_mana_where(&mut engine, p0, |id| two_lands.contains(&id));
    activate(&mut engine, p0, siren_song_lyre(), 0);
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

    assert!(priority_offer(&engine).abilities.contains(&(ogre, granted)));

    // Activate granted {2}, {T} targeting p1's Hill Giant.
    tap_all_mana(&mut engine, p0);
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: ogre,
                ability_index: granted,
            },
        )
        .unwrap();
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

    assert!(is_tapped(&engine, ogre));
    assert!(!is_tapped(&engine, lyre));
    assert!(is_tapped(&engine, giant));
}
