//! `Seize the Day` (`ODY`), played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::ids::Defender;

fn seize_the_day() -> CardIndex {
    card_index("2a6abd59-e448-46f1-9af8-bb9040645971")
}

/// `Seize the Day` untaps target creature and adds an additional combat phase
/// followed by an additional main phase; casting it again from the graveyard
/// via Flashback `{2}{R}` grants a third combat phase in the same turn and
/// exiles it afterward.
#[test]
fn seize_the_day_untaps_and_grants_extra_combat_and_main_including_flashback() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                fangren_hunter(),
            ],
        )
        .hand(0, &[seize_the_day()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let turn_one = engine.state().turn.number;
    let hunter = on_battlefield(&engine, p0, fangren_hunter()).unwrap();
    let lands = all_on_battlefield(&engine, p0, mountain());

    // Normal Combat 1: Fangren Hunter attacks for 4 (20 -> 16) and taps.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(hunter, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.active == p0
            && e.state().turn.step == Step::Main
            && stack_is_empty(e)
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == p0)
    });
    assert_eq!(life_of(&engine, p1), 16);
    assert!(is_tapped(&engine, hunter));

    // Postcombat Main: cast Seize the Day ({3}{R}) targeting tapped Hunter.
    tap_mana_where(&mut engine, p0, |id| lands[..4].contains(&id));
    cast_with_floating(&mut engine, p0, seize_the_day());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![hunter],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));
    assert!(!is_tapped(&engine, hunter), "Seize the Day untapped Hunter");

    // Additional Combat 2 in the SAME turn: Hunter attacks again (16 -> 12).
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    assert_eq!(
        engine.state().turn.number,
        turn_one,
        "additional combat happens on the same turn"
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(hunter, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.active == p0
            && e.state().turn.step == Step::Main
            && stack_is_empty(e)
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == p0)
    });
    assert_eq!(engine.state().turn.number, turn_one);
    assert_eq!(life_of(&engine, p1), 12);
    assert!(is_tapped(&engine, hunter));

    // Additional Main: Flashback Seize the Day ({2}{R}) targeting Hunter.
    let seize = in_graveyard(&engine, p0, seize_the_day()).unwrap();
    tap_mana_where(&mut engine, p0, |id| lands[4..7].contains(&id));
    engine
        .apply(p0, PlayerAction::CastSpell { card: seize })
        .unwrap();
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let fb = choose_cast_kind(&engine, CastModeKind::Flashback);
        engine.apply(p0, PlayerAction::ChooseMode(fb)).unwrap();
    }
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![hunter],
                players: vec![],
            },
        )
        .unwrap();
    assert_eq!(engine.state().players[0].mana_pool.total(), 0);
    pass_until(&mut engine, |e| at_rest(e, p0));
    assert!(!is_tapped(&engine, hunter));
    assert_eq!(engine.state().object(seize).unwrap().zone, Zone::Exile);

    // Additional Combat 3 in the SAME turn: Hunter attacks a third time (12 -> 8).
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    assert_eq!(engine.state().turn.number, turn_one);
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(hunter, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.active == p0
            && e.state().turn.step == Step::Main
            && stack_is_empty(e)
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == p0)
    });
    assert_eq!(engine.state().turn.number, turn_one);
    assert_eq!(life_of(&engine, p1), 8);
}
