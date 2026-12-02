//! `cards/instants/mv_3/branching_bolt.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "13f63b98-40b0-499b-bb5d-640b95a6ea1c"
fn branching_bolt() -> CardIndex {
    card_index("13f63b98-40b0-499b-bb5d-640b95a6ea1c")
}

/// Branching Bolt (`{1}{R}{G}`): choosing both modes deals 3 damage to a target
/// creature with flying and 3 damage to a target creature without flying; each
/// mode can also be chosen alone.
#[test]
fn branching_bolt_can_choose_both_modes_or_single_mode() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::SERRA_ANGEL, index::HILL_GIANT, index::OBSIANUS_GOLEM],
        &[branching_bolt(), branching_bolt()],
        &[],
    );
    let angel = lk::obj(&engine, P1, index::SERRA_ANGEL);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);
    let golem = lk::obj(&engine, P1, index::OBSIANUS_GOLEM);

    // Choose both modes (bitmask 0b11 = 3): 3 to flying Angel, 3 to non-flying Giant.
    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Red, 2), (ManaColor::Green, 1)],
    );
    cast_with_floating(&mut engine, P0, branching_bolt());
    let Pending::ChooseCastMode { options, .. } = engine.pending().clone() else {
        panic!("expected modal choice, got {:?}", engine.pending());
    };
    let both = options
        .iter()
        .find(|o| matches!(o.kind, CastModeKind::Modes(3)))
        .expect("both-modes option offered");
    engine
        .apply(
            P0,
            PlayerAction::ChooseMode(usize::try_from(both.index).unwrap()),
        )
        .unwrap();

    // First target prompt: flying creatures only.
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected flying target prompt, got {:?}", engine.pending());
    };
    assert_eq!(
        options,
        vec![angel],
        "mode 0 targets only creatures with flying"
    );
    lk::aim(&mut engine, &[angel], &[]);

    // Second target prompt: non-flying creatures only.
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!(
            "expected non-flying target prompt, got {:?}",
            engine.pending()
        );
    };
    assert!(!options.contains(&angel));
    assert!(options.contains(&giant));
    lk::aim(&mut engine, &[giant], &[]);
    lk::settle(&mut engine);

    assert_eq!(
        lk::damage_on(&engine, angel),
        3,
        "Serra Angel took 3 damage"
    );
    assert_eq!(
        lk::zone_of(&engine, giant),
        Zone::Graveyard,
        "3/3 Hill Giant died to 3 damage"
    );

    // Choose only mode 1 (non-flying, bitmask 0b10 = 2) targeting Obsianus Golem.
    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Red, 2), (ManaColor::Green, 1)],
    );
    cast_with_floating(&mut engine, P0, branching_bolt());
    let Pending::ChooseCastMode { options, .. } = engine.pending().clone() else {
        panic!("expected modal choice, got {:?}", engine.pending());
    };
    let ground_only = options
        .iter()
        .find(|o| matches!(o.kind, CastModeKind::Modes(2)))
        .expect("non-flying-only option offered");
    engine
        .apply(
            P0,
            PlayerAction::ChooseMode(usize::try_from(ground_only.index).unwrap()),
        )
        .unwrap();
    lk::aim(&mut engine, &[golem], &[]);
    lk::settle(&mut engine);

    assert_eq!(lk::damage_on(&engine, golem), 3);
    assert_eq!(
        lk::damage_on(&engine, angel),
        3,
        "Serra Angel untouched by mode 1 alone"
    );
}
