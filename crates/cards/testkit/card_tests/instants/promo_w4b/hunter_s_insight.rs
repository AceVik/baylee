//! `Hunter's Insight` — `{2}{G}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn hunters_insight() -> CardIndex {
    card_index("cf8a0782-f545-445e-abac-d9063dad696b")
}

/// Oracle: "Choose target creature you control. Whenever that creature deals
/// combat damage to a player or planeswalker this turn, draw that many cards."
#[test]
fn hunters_insight_draws_cards_equal_to_chosen_creatures_combat_damage_only_this_turn() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[hunters_insight()])
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                forest(),
                index::HILL_GIANT,
                index::ELITE_VANGUARD,
            ],
        )
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let giant = on_battlefield(&engine, p0, index::HILL_GIANT).unwrap();
    let vanguard = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();
    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();

    // Choose Hill Giant (3/3); opponent's Grizzly Bears excluded from target menu.
    cast_from_hand(&mut engine, p0, hunters_insight());
    let options = aim_at(&mut engine, p0, giant);
    assert!(options.contains(&giant));
    assert!(options.contains(&vanguard));
    assert!(!options.contains(&bears), "must control target creature");
    pass_until(&mut engine, stack_is_empty);

    let lib_before = library_size(&engine, p0);
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();

    // Attack unblocked with both Hill Giant (3 power) and unchosen Elite Vanguard (2 power).
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![
                    (giant, Defender::Player(p1)),
                    (vanguard, Defender::Player(p1)),
                ],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| e.state().turn.phase == Phase::SecondMain);

    assert_eq!(life_of(&engine, p1), 15, "3 + 2 combat damage dealt");
    assert_eq!(
        library_size(&engine, p0),
        lib_before - 3,
        "drew exactly 3 cards for Hill Giant's 3 damage (not Vanguard's 2)"
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 3
    );

    // Next own turn: delayed trigger has expired (draw count only increases by 1 from draw step).
    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    let lib_turn2 = library_size(&engine, p0);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(giant, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| e.state().turn.phase == Phase::SecondMain);
    assert_eq!(
        library_size(&engine, p0),
        lib_turn2,
        "delayed combat-damage trigger expired at end of first turn"
    );
}
