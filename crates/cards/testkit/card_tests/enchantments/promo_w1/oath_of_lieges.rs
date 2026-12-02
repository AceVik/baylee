//! `cards/1998/src/exo/oath_of_lieges.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn oath_of_lieges() -> CardIndex {
    card_index("87038354-6762-4069-be34-7d40ae308a8d")
}

fn step_upkeep_oath(engine: &mut Engine<RegistryLookup>, active: PlayerId, target: PlayerId) {
    pass_until(
        engine,
        |e| matches!(e.pending(), Pending::ChooseTargets { player, .. } if *player == active),
    );
    engine
        .apply(
            active,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![target],
            },
        )
        .unwrap();
    pass_until(engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo { player, .. } | Pending::ChooseCards { player, .. } if *player == active
        ) || stack_is_empty(e)
    });
    if matches!(engine.pending(), Pending::YesNo { .. }) {
        engine.apply(active, PlayerAction::YesNo(true)).unwrap();
        pass_until(engine, |e| {
            matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == active)
                || stack_is_empty(e)
        });
    }
    if let Pending::ChooseCards { options, .. } = engine.pending().clone() {
        engine
            .apply(
                active,
                PlayerAction::ChooseObjects {
                    objects: vec![options[0]],
                },
            )
            .unwrap();
    }
    pass_until(engine, stack_is_empty);
}

/// `Oath of Lieges` ({1}{W}, Enchantment):
/// At each player's upkeep, if an opponent controls more lands, that player
/// tutors a basic land onto the battlefield; when equal or ahead, nothing triggers.
#[test]
fn oath_of_lieges_ramps_whichever_player_trails_on_lands() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[oath_of_lieges(), plains(), plains()])
        .battlefield(1, &[forest(), forest(), forest(), forest()])
        .hand(0, &[plains(), plains()])
        .start();
    keep_mulligans(&mut engine);

    // P0 has 2 lands < P1's 4 -> P0 triggers on upkeep and puts a Plains onto battlefield (3 lands).
    step_upkeep_oath(&mut engine, p0, p1);
    reach_main_phase(&mut engine, p0);
    assert_eq!(all_on_battlefield(&engine, p0, plains()).len(), 3);

    // P0 plays 4th Plains so P0 (4) ties P1 (4); P1's upkeep does NOT trigger Oath.
    play_land(&mut engine, p0, plains());
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(all_on_battlefield(&engine, p1, forest()).len(), 4);
    assert!(all_on_battlefield(&engine, p1, plains()).is_empty());

    // P0 (4) == P1 (4) on P0's upkeep -> no trigger; P0 plays 5th Plains -> P1 (4 < 5) triggers!
    reach_their_main_phase(&mut engine, p0);
    assert_eq!(all_on_battlefield(&engine, p0, plains()).len(), 4);
    play_land(&mut engine, p0, plains());

    step_upkeep_oath(&mut engine, p1, p0);
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(all_on_battlefield(&engine, p1, plains()).len(), 1);
}
