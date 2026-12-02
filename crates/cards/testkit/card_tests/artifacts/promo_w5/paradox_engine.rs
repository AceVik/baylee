//! `cards/artifacts/.../paradox_engine.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn paradox_engine() -> CardIndex {
    card_index("d38937a6-ab1c-4de8-a278-d81a6ce0d921")
}

fn prodigal_sorcerer() -> CardIndex {
    card_index("5e961d15-5972-4e4b-9385-1cd7cd7c6bbe")
}

/// Whenever you cast a spell, untaps all nonland permanents you control while
/// leaving your tapped lands tapped and ignoring opponent spells.
#[test]
fn paradox_engine_untaps_nonland_permanents_you_control_on_your_spell() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                paradox_engine(),
                prodigal_sorcerer(),
                sol_ring(),
                mountain(),
            ],
        )
        .battlefield(1, &[prodigal_sorcerer(), mountain()])
        .hand(0, &[lightning_bolt()])
        .hand(1, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let tim = on_battlefield(&engine, p0, prodigal_sorcerer()).expect("Sorcerer on board");
    let ring = on_battlefield(&engine, p0, sol_ring()).expect("Sol Ring on board");
    let mtn = on_battlefield(&engine, p0, mountain()).expect("Mountain on board");

    // Tap both Prodigal Sorcerer and Sol Ring (+ Mountain to cast Lightning Bolt).
    activate(&mut engine, p0, prodigal_sorcerer(), 0);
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
    assert!(is_tapped(&engine, tim));
    assert_eq!(engine.state().players[1].life, 19);

    tap_all_mana(&mut engine, p0);
    assert!(is_tapped(&engine, ring));
    assert!(is_tapped(&engine, mtn));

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

    // Nonlands untap cleanly; Mountain stays tapped.
    assert!(!is_tapped(&engine, tim));
    assert!(!is_tapped(&engine, ring));
    assert!(is_tapped(&engine, mtn));
    assert_eq!(engine.state().players[1].life, 16);

    // Now tap Sorcerer again, pass to p1's turn, and confirm p1's spell does NOT untap p0's Sorcerer.
    activate(&mut engine, p0, prodigal_sorcerer(), 0);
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
    assert!(is_tapped(&engine, tim));

    reach_their_main_phase(&mut engine, p1);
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

    assert!(is_tapped(&engine, tim));
}
