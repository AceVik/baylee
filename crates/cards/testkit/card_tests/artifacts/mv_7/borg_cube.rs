//! `cards/artifacts/mv_7/borg_cube.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn borg_cube() -> CardIndex {
    card_index("a59b854c-0e04-4581-b9d3-1516263d7ace")
}

fn set_counters(engine: &mut Engine<RegistryLookup>, id: ObjectId, kind: CounterKind, n: u16) {
    let state = engine.dev_state_mut(PlayerId::new(0)).expect("harness");
    state.object_mut(id).expect("object").counters.set(kind, n);
    state.invalidate_projections();
    engine.refresh_offer();
}

fn choose_up_to_one(engine: &mut Engine<RegistryLookup>, player: PlayerId, target: ObjectId) {
    engine
        .apply(
            player,
            PlayerAction::ChooseTargets {
                objects: vec![target],
                players: vec![],
            },
        )
        .unwrap();
}

/// Borg Cube (a59b854c-0e04-4581-b9d3-1516263d7ace) — {5}{W}{B} Artifact — Spacecraft (6/6):
/// Affinity for artifact creatures;
/// Whenever this Spacecraft enters or attacks, assimilate a creature card exiled with it.
/// If you can't, exile up to one target creature;
/// Station; 12+ | Artifact creatures you control have flying.
#[test]
fn borg_cube_reduces_cost_exiles_on_etb_and_assimilates_with_flying_anthem_on_attack() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                swamp(),
                swamp(),
                ornithopter(),
                ornithopter(),
                ornithopter(),
                hill_giant(),
            ],
        )
        .battlefield(1, &[hill_giant(), gray_ogre()])
        .hand(0, &[borg_cube()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let opp_giant = on_battlefield(&engine, p1, hill_giant()).unwrap();
    let opp_ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();
    let my_giant = on_battlefield(&engine, p0, hill_giant()).unwrap();

    // Three Ornithopters reduce {5}{W}{B} by {3} -> payable with 2 Plains + 2 Swamps!
    tap_all_mana(&mut engine, p0);
    cast_from_hand(&mut engine, p0, borg_cube());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    choose_up_to_one(&mut engine, p0, opp_giant);
    pass_until(&mut engine, stack_is_empty);

    let cube = on_battlefield(&engine, p0, borg_cube()).unwrap();
    assert_eq!(
        engine.state().object(opp_giant).unwrap().zone,
        Zone::Exile,
        "ETB has no exiled card to assimilate, so it exiles target Hill Giant"
    );

    // Station from 9 -> 12 with 3-power Hill Giant: Cube becomes 6/6 creature and grants Flying to artifact creatures!
    set_counters(&mut engine, cube, CounterKind::Charge, 9);
    activate(&mut engine, p0, borg_cube(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![my_giant],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, cube, CounterKind::Charge), 12);
    assert!(keywords(&engine, cube).contains(KeywordSet::FLYING));

    // Next turn of p0: attack with Borg Cube, targeting Gray Ogre as fallback.
    assert!(walk_to_own_main(&mut engine, p1));
    assert!(walk_to_own_main(&mut engine, p0));
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(cube, Defender::Player(p1))],
            },
        )
        .unwrap();
    while !matches!(engine.pending(), Pending::ChooseBlockers { .. }) {
        match engine.pending().clone() {
            Pending::ChooseTargets { player, .. } => {
                choose_up_to_one(&mut engine, player, opp_ogre);
            }
            Pending::ChooseCards {
                player, options, ..
            } => {
                engine
                    .apply(
                        player,
                        PlayerAction::ChooseObjects {
                            objects: vec![options[0]],
                        },
                    )
                    .unwrap();
            }
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            other => panic!("unexpected pending during Borg Cube attack: {other:?}"),
        }
    }

    let assimilated = engine.state().object(opp_giant).unwrap();
    assert_eq!(assimilated.zone, Zone::Battlefield);
    assert_eq!(assimilated.controller, p0);
    assert_eq!(pt(&engine, opp_giant), (4, 4), "3/3 + one +1/+1 counter");
    let ch = assimilated.characteristics();
    assert!(
        ch.types
            .contains(TypeSet::ARTIFACT.union(TypeSet::CREATURE))
    );
    assert!(
        ch.subtypes
            .contains(baylee_core::generated::subtypes::creature::BORG)
    );
    assert!(
        !ch.subtypes
            .contains(baylee_core::generated::subtypes::creature::GIANT)
    );
    assert!(
        keywords(&engine, opp_giant).contains(KeywordSet::FLYING),
        "assimilated Borg artifact creature gets flying from Borg Cube's 12+ anthem"
    );
    assert_eq!(
        engine.state().object(opp_ogre).unwrap().zone,
        Zone::Battlefield,
        "assimilating a card prevents the 'If you can't' exile fallback"
    );
}
