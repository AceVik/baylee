//! `cards/artifacts/.../fleetwheel_cruiser.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn fleetwheel_cruiser() -> CardIndex {
    card_index("7b6b9c5a-d2ba-48b9-8efc-a3003c610130")
}

/// ETB self-animates as a 5/3 trample haste artifact creature that attacks on
/// arrival, reverts at cleanup, and later requires Crew 2.
#[test]
fn fleetwheel_cruiser_animates_and_tramples_on_etb_then_crews_two() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[gray_ogre(), plains(), plains(), plains(), plains()])
        .battlefield(1, &[llanowar_elves()])
        .hand(0, &[fleetwheel_cruiser()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, fleetwheel_cruiser());
    pass_until(&mut engine, stack_is_empty);

    let cruiser = on_battlefield(&engine, p0, fleetwheel_cruiser()).expect("Cruiser on board");
    let chump = on_battlefield(&engine, p1, llanowar_elves()).expect("p1 Elves on board");
    assert!(types(&engine, cruiser).contains(TypeSet::CREATURE));
    assert_eq!(pt(&engine, cruiser), (5, 3));
    assert!(keywords(&engine, cruiser).contains(KeywordSet::TRAMPLE));
    assert!(keywords(&engine, cruiser).contains(KeywordSet::HASTE));

    // Attacks immediately with haste; 5 trample over 1/1 deals 4 combat damage to p1.
    let blocks = attack_and_collect_blocks(&mut engine, cruiser, p1);
    assert!(!blocks.is_empty());
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(chump, cruiser)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert_eq!(engine.state().object(chump).unwrap().zone, Zone::Graveyard);
    assert_eq!(engine.state().players[1].life, 16);

    // Next turn it reverted to noncreature until Crew 2 is activated.
    reach_their_main_phase(&mut engine, p1);
    assert!(!types(&engine, cruiser).contains(TypeSet::CREATURE));
    assert!(walk_to_own_main(&mut engine, p0));
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");
    activate(&mut engine, p0, fleetwheel_cruiser(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![ogre],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(types(&engine, cruiser).contains(TypeSet::CREATURE));
}
