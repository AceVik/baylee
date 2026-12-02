//! `cards/sets/1997/src/wth/urborg_justice.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "d8e2dea9-0e96-4ce4-a070-9893f44cf0cc"
fn urborg_justice() -> CardIndex {
    card_index("d8e2dea9-0e96-4ce4-a070-9893f44cf0cc")
}

/// `Urborg Justice` ({B}{B}): target opponent sacrifices a creature for each
/// creature put into your graveyard from the battlefield this turn (ignoring
/// creatures put into an opponent's graveyard).
#[test]
fn urborg_justice_counts_only_creatures_put_into_your_graveyard_from_battlefield() {
    let mut engine = lk::game(
        SEED,
        &[index::LLANOWAR_ELVES, index::SAVANNAH_LIONS],
        &[
            index::GRIZZLY_BEARS,
            index::HILL_GIANT,
            index::OBSIANUS_GOLEM,
            index::LLANOWAR_ELVES,
        ],
        &[shock(), shock(), shock(), urborg_justice()],
        &[],
    );
    let p0_elves = lk::obj(&engine, P0, index::LLANOWAR_ELVES);
    let p0_lions = lk::obj(&engine, P0, index::SAVANNAH_LIONS);
    let p1_elves = lk::obj(&engine, P1, index::LLANOWAR_ELVES);
    let golem = lk::obj(&engine, P1, index::OBSIANUS_GOLEM);

    // Kill two of P0's creatures and one of P1's creatures this turn.
    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Red, 3), (ManaColor::Black, 2)],
    );
    lk::cast_at(&mut engine, P0, shock(), &[p0_elves], &[]);
    lk::cast_at(&mut engine, P0, shock(), &[p0_lions], &[]);
    lk::cast_at(&mut engine, P0, shock(), &[p1_elves], &[]);

    cast_with_floating(&mut engine, P0, urborg_justice());
    match engine.pending().clone() {
        Pending::ChoosePlayer { options, .. } => {
            assert_eq!(options, vec![P1], "only opponents may be targeted");
            engine.apply(P0, PlayerAction::ChoosePlayer(P1)).unwrap();
        }
        Pending::ChooseTargets { .. } => lk::aim(&mut engine, &[], &[P1]),
        other => panic!("expected target opponent prompt, got {other:?}"),
    }

    // 2 creatures died into P0's graveyard -> P1 must sacrifice 2 of 3 creatures (keep 1).
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected keep creatures prompt, got {:?}", engine.pending());
    };
    assert_eq!(player, P1);
    assert_eq!(prompt, ChoicePrompt::KeepCreatures);
    assert_eq!(options.len(), 3);
    assert_eq!(
        (min, max),
        (1, 1),
        "only the 2 creatures that entered P0's graveyard count, so P1 keeps 1 of 3"
    );
    engine
        .apply(
            P1,
            PlayerAction::ChooseObjects {
                objects: vec![golem],
            },
        )
        .unwrap();
    lk::settle(&mut engine);

    assert!(on_battlefield(&engine, P1, index::OBSIANUS_GOLEM).is_some());
    assert!(in_graveyard(&engine, P1, index::GRIZZLY_BEARS).is_some());
    assert!(in_graveyard(&engine, P1, index::HILL_GIANT).is_some());
}
