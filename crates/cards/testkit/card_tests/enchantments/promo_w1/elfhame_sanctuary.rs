//! `cards/2001/src/pls/elfhame_sanctuary.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn elfhame_sanctuary() -> CardIndex {
    card_index("6f98f270-f6ff-4029-bcdd-3e7f6483eb5d")
}

/// `Elfhame Sanctuary` ({1}{G}, Enchantment):
/// At your upkeep, searching your library for a basic land card and putting it
/// into your hand skips your draw step this turn; declining lets you draw
/// normally.
#[test]
fn elfhame_sanctuary_optional_upkeep_search_skips_draw_step_only_when_used() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[forest(), forest()])
        .hand(0, &[elfhame_sanctuary()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, elfhame_sanctuary());
    pass_until(&mut engine, stack_is_empty);

    // Turn 2 upkeep: accept search -> fetches 1 Plains to hand and skips turn 2 draw step.
    let lib_before_t2 = library_size(&engine, p0);
    let hand_before_t2 = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    pass_until(&mut engine, |e| {
        e.state().turn.active == p0
            && matches!(
                e.pending(),
                Pending::YesNo { player, .. } | Pending::ChooseCards { player, .. } if *player == p0
            )
    });
    if matches!(engine.pending(), Pending::YesNo { .. }) {
        engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
        pass_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == p0)
        });
    }
    let Pending::ChooseCards {
        options,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(prompt, ChoicePrompt::SearchLibrary);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![options[0]],
            },
        )
        .unwrap();
    reach_main_phase(&mut engine, p0);
    assert_eq!(library_size(&engine, p0), lib_before_t2 - 1);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before_t2 + 1
    );

    // Turn 3 upkeep: decline search -> draws normally on turn 3 draw step.
    let lib_before_t3 = library_size(&engine, p0);
    let hand_before_t3 = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    pass_until(&mut engine, |e| {
        e.state().turn.active == p0
            && matches!(
                e.pending(),
                Pending::YesNo { player, .. } | Pending::ChooseCards { player, .. } if *player == p0
            )
    });
    match engine.pending().clone() {
        Pending::YesNo { .. } => {
            engine.apply(p0, PlayerAction::YesNo(false)).unwrap();
        }
        Pending::ChooseCards { .. } => {
            engine
                .apply(p0, PlayerAction::ChooseObjects { objects: vec![] })
                .unwrap();
        }
        other => panic!("expected upkeep search prompt, got {other:?}"),
    }
    reach_main_phase(&mut engine, p0);
    assert_eq!(library_size(&engine, p0), lib_before_t3 - 1);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before_t3 + 1
    );
}
