//! `cards/sets/2000/src/inv/spite.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "b829de81-04cd-498e-9f31-074f23e2a488"
fn spite() -> CardIndex {
    card_index("b829de81-04cd-498e-9f31-074f23e2a488")
}

/// `Spite` ({3}{U}): counters target noncreature spell and cannot target a
/// creature spell.
#[test]
fn spite_counters_noncreature_spell_and_ignores_creature_spell() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[index::GRIZZLY_BEARS, index::SOL_RING],
        &[spite()],
    );

    lk::float(&mut engine, P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut engine, P0, index::GRIZZLY_BEARS);
    lk::pass_once(&mut engine);
    lk::float(&mut engine, P1, &[(ManaColor::Blue, 4)]);
    assert!(
        !lk::castable(&engine, P1, spite()),
        "Spite cannot target a creature spell"
    );
    lk::settle(&mut engine);
    assert!(on_battlefield(&engine, P0, index::GRIZZLY_BEARS).is_some());

    lk::float(&mut engine, P0, &[(ManaColor::Colorless, 1)]);
    cast_with_floating(&mut engine, P0, index::SOL_RING);
    let ring_spell = on_stack(&engine, index::SOL_RING).expect("Sol Ring on stack");
    lk::pass_once(&mut engine);
    lk::float(&mut engine, P1, &[(ManaColor::Blue, 4)]);
    assert!(lk::castable(&engine, P1, spite()));
    cast_with_floating(&mut engine, P1, spite());
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        let slot = options
            .iter()
            .find(|o| matches!(o.kind, CastModeKind::Face(0)))
            .expect("Spite (face 0) is offered");
        engine
            .apply(
                P1,
                PlayerAction::ChooseMode(usize::try_from(slot.index).unwrap()),
            )
            .unwrap();
    }
    lk::aim(&mut engine, &[ring_spell], &[]);
    lk::settle(&mut engine);

    assert!(on_battlefield(&engine, P0, index::SOL_RING).is_none());
    assert!(in_graveyard(&engine, P0, index::SOL_RING).is_some());
}

/// `Malice` ({3}{B}): destroys target nonblack creature (ignoring regeneration
/// shields) and excludes black creatures from its target list.
#[test]
fn malice_destroys_nonblack_creature_ignoring_regeneration() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[living_wall(), index::SCATHE_ZOMBIES],
        &[spite()],
        &[],
    );
    let wall = lk::obj(&engine, P1, living_wall());
    let zombies = lk::obj(&engine, P1, index::SCATHE_ZOMBIES);

    reach_their_main_phase(&mut engine, P1);
    lk::float(&mut engine, P1, &[(ManaColor::Colorless, 1)]);
    raise_a_shield(&mut engine, P1, wall, 0);

    lk::pass_once(&mut engine);
    lk::float(&mut engine, P0, &[(ManaColor::Black, 4)]);
    cast_with_floating(&mut engine, P0, spite());
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        let slot = options
            .iter()
            .find(|o| matches!(o.kind, CastModeKind::Face(1)))
            .expect("Malice (face 1) is offered");
        engine
            .apply(
                P0,
                PlayerAction::ChooseMode(usize::try_from(slot.index).unwrap()),
            )
            .unwrap();
    }
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected Malice target prompt, got {:?}", engine.pending());
    };
    assert!(options.contains(&wall));
    assert!(
        !options.contains(&zombies),
        "black creature is not a legal target: {options:?}"
    );
    lk::aim(&mut engine, &[wall], &[]);
    lk::settle(&mut engine);

    assert!(
        in_graveyard(&engine, P1, living_wall()).is_some(),
        "Malice destroys through a regeneration shield"
    );
    assert!(on_battlefield(&engine, P1, index::SCATHE_ZOMBIES).is_some());
}
