//! `cards/2002/src/tor/dawn_of_the_dead.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn dawn_of_the_dead() -> CardIndex {
    card_index("309e61f5-1fc7-4481-8d3a-9b35d335c99f")
}

/// `Dawn of the Dead` ({2}{B}{B}{B}, Enchantment):
/// Upkeep makes you lose 1 life and lets you return a creature card from your
/// graveyard with haste until EOT, then exiles it at the next end step.
#[test]
fn dawn_of_the_dead_loses_life_and_reanimates_with_haste_then_exiles() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[dawn_of_the_dead(), mountain(), grizzly_bears()])
        .hand(0, &[shock()])
        .start();
    keep_mulligans(&mut engine);

    // Turn 1 upkeep: no creature in graveyard, loses 1 life (20 -> 19).
    reach_main_phase(&mut engine, p0);
    assert_eq!(life_of(&engine, p0), 19);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    cast_from_hand(&mut engine, p0, shock());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bears],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, grizzly_bears()).is_some());

    // Turn 2 upkeep: target Grizzly Bears in graveyard (trigger order may be either way).
    pass_until(&mut engine, |e| {
        e.state().turn.active == p0
            && matches!(e.pending(), Pending::ChooseTargets { player, .. } if *player == p0)
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![bears],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                player,
                prompt: YesNoPrompt::MayDo,
                ..
            } if *player == p0
        )
    });
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    // Lose 1 life (19 -> 18); Grizzly Bears returned with Haste and attacks same turn!
    let reanimated = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    assert!(keywords(&engine, reanimated).contains(KeywordSet::HASTE));

    reach_their_main_phase(&mut engine, p0);
    assert_eq!(life_of(&engine, p0), 18);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(reanimated, Defender::Player(p1))],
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
    assert_eq!(life_of(&engine, p1), 18);

    // End step delayed trigger exiles Grizzly Bears.
    reach_their_main_phase(&mut engine, p1);
    assert!(on_battlefield(&engine, p0, grizzly_bears()).is_none());
    assert!(in_graveyard(&engine, p0, grizzly_bears()).is_none());
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Exile(p0)),
        &[reanimated]
    );
}
