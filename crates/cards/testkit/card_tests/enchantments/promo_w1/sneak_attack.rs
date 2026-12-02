//! `cards/1998/src/usg/sneak_attack.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn sneak_attack() -> CardIndex {
    card_index("e7aee670-e6ac-4b3a-b3d1-7b7013db8f3d")
}

/// `Sneak Attack` ({3}{R}, Enchantment):
/// `{R}` puts a creature card from hand onto the battlefield with haste so it
/// can attack immediately, then sacrifices it at the next end step (and only
/// creature cards may be chosen, or none at all).
#[test]
fn sneak_attack_puts_creature_with_haste_and_sacrifices_at_end_step() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[sneak_attack(), mountain(), mountain()])
        .hand(0, &[earth_elemental(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elem_in_hand = in_hand(&engine, p0, earth_elemental()).unwrap();
    let forest_in_hand = in_hand(&engine, p0, forest()).unwrap();
    let mountains = all_on_battlefield(&engine, p0, mountain());

    // First activation: decline by choosing no cards.
    tap_mana_where(&mut engine, p0, |id| id == mountains[0]);
    activate(&mut engine, p0, sneak_attack(), 0);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == p0),
    );
    let Pending::ChooseCards { options, min, .. } = engine.pending().clone() else {
        unreachable!()
    };
    assert_eq!(min, 0);
    assert!(options.contains(&elem_in_hand));
    assert!(!options.contains(&forest_in_hand));
    engine
        .apply(p0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, earth_elemental()).is_none());

    // Second activation: put Earth Elemental onto battlefield with haste, attack, then sacrifice at end step.
    tap_mana_where(&mut engine, p0, |id| id == mountains[1]);
    activate(&mut engine, p0, sneak_attack(), 0);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![elem_in_hand],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    let elem = on_battlefield(&engine, p0, earth_elemental()).unwrap();
    assert!(keywords(&engine, elem).contains(KeywordSet::HASTE));

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(elem, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert_eq!(life_of(&engine, p1), 16);

    // Advance past P0's end step -> Earth Elemental is sacrificed.
    reach_their_main_phase(&mut engine, p1);
    assert!(on_battlefield(&engine, p0, earth_elemental()).is_none());
    assert!(in_graveyard(&engine, p0, earth_elemental()).is_some());
}
