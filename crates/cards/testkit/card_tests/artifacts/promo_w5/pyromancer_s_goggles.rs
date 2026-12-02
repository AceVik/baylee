//! `cards/artifacts/.../pyromancer_s_goggles.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn pyromancer_s_goggles() -> CardIndex {
    card_index("f76bcbfe-483f-4e63-8425-76feca1abf3e")
}

/// `{T}: Add {R}` copies a red instant or sorcery spell cast with that mana
/// (letting you choose new targets), without copying non-red spells.
#[test]
fn pyromancer_s_goggles_copies_red_instant_and_allows_retarget() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[pyromancer_s_goggles(), hill_giant()])
        .battlefield(1, &[hill_giant()])
        .hand(0, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let opp_giant = on_battlefield(&engine, p1, hill_giant()).expect("p1 Hill Giant on board");

    activate(&mut engine, p0, pyromancer_s_goggles(), 0);
    cast_with_floating(&mut engine, p0, lightning_bolt());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    // Aim original Lightning Bolt at p1; Goggles copy trigger resolves and prompts retarget.
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![opp_giant],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().object(opp_giant).unwrap().zone,
        Zone::Graveyard
    );
    assert_eq!(engine.state().players[1].life, 17);
}

/// Non-instant, non-sorcery red spells (such as creatures) paid with Goggles
/// mana are not copied.
#[test]
fn pyromancer_s_goggles_does_not_copy_red_creature_spell() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[pyromancer_s_goggles(), plains(), plains()])
        .hand(0, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, pyromancer_s_goggles(), 0);
    cast_with_floating(&mut engine, p0, gray_ogre());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(all_on_battlefield(&engine, p0, gray_ogre()).len(), 1);
}
