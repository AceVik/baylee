//! `cards/2001/src/pls/sleeping_potion.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn sleeping_potion() -> CardIndex {
    card_index("c8fbcef0-2cbf-4a59-8322-374dd9153ebf")
}

/// `Sleeping Potion` ({1}{U}, Enchantment — Aura):
/// ETB taps enchanted creature; it doesn't untap during untap steps; when it
/// becomes the target of a spell or ability, sacrifice `Sleeping Potion`.
#[test]
fn sleeping_potion_taps_and_locks_creature_until_targeted_then_sacrifices() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[island(), island(), mountain()])
        .battlefield(1, &[earth_elemental()])
        .hand(0, &[sleeping_potion(), shock()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elemental = on_battlefield(&engine, p1, earth_elemental()).unwrap();
    assert!(!is_tapped(&engine, elemental));

    let islands = all_on_battlefield(&engine, p0, island());
    tap_mana_where(&mut engine, p0, |id| islands.contains(&id));
    cast_with_floating(&mut engine, p0, sleeping_potion());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![elemental],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(is_tapped(&engine, elemental), "ETB taps enchanted creature");
    assert!(on_battlefield(&engine, p0, sleeping_potion()).is_some());

    // P1's turn: enchanted Earth Elemental fails to untap during P1's untap step.
    reach_their_main_phase(&mut engine, p1);
    assert!(is_tapped(&engine, elemental));

    // P0's turn 2: target Earth Elemental with Shock -> Sleeping Potion sacrifices itself.
    reach_their_main_phase(&mut engine, p0);
    let mtn = on_battlefield(&engine, p0, mountain()).unwrap();
    tap_mana_where(&mut engine, p0, |id| id == mtn);
    cast_with_floating(&mut engine, p0, shock());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![elemental],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, sleeping_potion()).is_some());

    // Now unenchanted, Earth Elemental untaps normally on P1's next untap step.
    reach_their_main_phase(&mut engine, p1);
    assert!(!is_tapped(&engine, elemental));
}
