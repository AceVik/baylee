//! `cards/2001/src/ody/steam_vines.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn steam_vines() -> CardIndex {
    card_index("1e687c04-b573-425d-b2d1-0e0cbe02bb52")
}

/// `Steam Vines` ({1}{R}{R}, Enchantment — Aura):
/// When enchanted land becomes tapped, destroy it, deal 1 damage to that land's
/// controller, and that player attaches `Steam Vines` to a land of their
/// choice (or it goes to graveyard when no lands remain).
#[test]
fn steam_vines_destroys_tapped_land_pings_controller_and_relocates() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[mountain(), mountain(), mountain()])
        .battlefield(1, &[forest(), plains()])
        .hand(0, &[steam_vines()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p1_forest = on_battlefield(&engine, p1, forest()).unwrap();
    let p1_plains = on_battlefield(&engine, p1, plains()).unwrap();

    cast_from_hand(&mut engine, p0, steam_vines());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![p1_forest],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    let vines = on_battlefield(&engine, p0, steam_vines()).unwrap();
    assert_eq!(aura_kit::attached_to(&engine, vines), Some(p1_forest));

    // P1 taps enchanted Forest -> destroyed, P1 takes 1 damage, P1 picks Plains to reattach.
    reach_their_main_phase(&mut engine, p1);
    engine
        .apply(p1, PlayerAction::ActivateManaAbility { source: p1_forest })
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == p1),
    );
    let Pending::ChooseCards {
        options,
        min,
        max,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((min, max), (1, 1));
    assert!(matches!(prompt, ChoicePrompt::NewHost { aura } if aura == vines));
    assert!(
        !options.contains(&p1_forest),
        "destroyed land is not an option"
    );
    assert!(options.contains(&p1_plains));
    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![p1_plains],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, forest()).is_some());
    assert_eq!(life_of(&engine, p1), 19);
    assert_eq!(aura_kit::attached_to(&engine, vines), Some(p1_plains));
}
