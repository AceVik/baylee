//! `cards/instants/mv_3/steady_progress.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "d2145ad3-fe7e-459b-b155-1b3ed089e936"
fn steady_progress() -> CardIndex {
    card_index("d2145ad3-fe7e-459b-b155-1b3ed089e936")
}

/// Steady Progress (`{2}{U}`): proliferates chosen permanents and players with
/// counters (adding one counter of each kind already present) and draws a card.
#[test]
fn steady_progress_proliferates_permanents_and_players_and_draws() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::OBSIANUS_GOLEM],
        &[steady_progress()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let golem = lk::obj(&engine, P1, index::OBSIANUS_GOLEM);

    {
        let s = engine.dev_state_mut(P0).expect("harness setup");
        s.object_mut(bears)
            .unwrap()
            .counters
            .set(CounterKind::P1P1, 1);
        s.object_mut(golem)
            .unwrap()
            .counters
            .set(CounterKind::M1M1, 1);
        s.players[1].poison = 1;
        s.invalidate_projections();
    }
    engine.refresh_offer();
    let lib_before = library_size(&engine, P0);

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut engine, P0, steady_progress());
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::Proliferate,
                ..
            }
        )
    });
    engine
        .apply(
            P0,
            PlayerAction::ChooseObjects {
                objects: vec![bears, golem],
            },
        )
        .unwrap();

    while let Pending::YesNo {
        prompt: YesNoPrompt::ProliferatePlayer { player },
        ..
    } = engine.pending().clone()
    {
        lk::yes_no(&mut engine, player == P1);
    }
    lk::settle(&mut engine);

    assert_eq!(counters_on(&engine, bears, CounterKind::P1P1), 2);
    assert_eq!(counters_on(&engine, golem, CounterKind::M1M1), 2);
    assert_eq!(engine.state().players[1].poison, 2);
    assert_eq!(library_size(&engine, P0), lib_before - 1, "drew 1 card");
}
