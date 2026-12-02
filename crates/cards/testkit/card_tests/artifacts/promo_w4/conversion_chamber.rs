//! `cards/artifacts/.../conversion_chamber.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn conversion_chamber() -> CardIndex {
    card_index("46af64c9-2ab5-4e63-98db-cfb885a96109")
}

/// `{2}, {T}` exiles an artifact card from any graveyard to add a charge
/// counter; removing a charge counter creates a 3/3 Phyrexian Golem token.
#[test]
fn conversion_chamber_exiles_graveyard_artifact_for_charge_then_makes_golem() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[conversion_chamber(), plains(), plains()])
        .hand(1, &[ornithopter()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let chamber = on_battlefield(&engine, p0, conversion_chamber()).expect("Chamber on board");
    let opp_thopter = hand_to_graveyard(&mut engine, p1, ornithopter());
    assert_eq!(
        engine.state().object(opp_thopter).unwrap().zone,
        Zone::Graveyard
    );
    assert!(!ability_offered(&engine, chamber, 1));

    // Ability 0: exile Ornithopter from p1's graveyard -> 1 charge counter.
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, conversion_chamber(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![opp_thopter],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().object(opp_thopter).unwrap().zone,
        Zone::Exile
    );
    assert_eq!(counters_on(&engine, chamber, CounterKind::Charge), 1);

    // Next p0 main phase: ability 1 removes 1 charge counter and makes a 3/3 artifact creature.
    assert!(walk_to_own_main(&mut engine, p1));
    assert!(walk_to_own_main(&mut engine, p0));
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, conversion_chamber(), 1);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(counters_on(&engine, chamber, CounterKind::Charge), 0);
    let golem = tokens_of(&engine, p0)[0];
    assert_eq!(pt(&engine, golem), (3, 3));
    let t = types(&engine, golem);
    assert!(t.contains(TypeSet::ARTIFACT) && t.contains(TypeSet::CREATURE));
}
