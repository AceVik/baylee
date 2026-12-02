//! `crates/cards/sets/2003/src/lgn/echo_tracer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn echo_tracer() -> CardIndex {
    card_index("34efa2fe-95ef-4a06-9a84-97f03ec68908")
}

/// Echo Tracer ({2}{U} 2/2 Human Wizard, Morph {2}{U}):
/// "When this creature is turned face up, return target creature to its owner's hand."
#[test]
fn echo_tracer_turns_face_up_and_bounces_target_creature() {
    let mut e = lk::game(
        SEED,
        &[],
        &[index::HILL_GIANT],
        &[echo_tracer()],
        &[],
    );
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, echo_tracer());
    if let Pending::ChooseCastMode { options, .. } = e.pending().clone() {
        let morph = options
            .iter()
            .position(|o| matches!(o.kind, CastModeKind::Disguise))
            .expect("morph cast offered");
        e.apply(lk::P0, PlayerAction::ChooseMode(morph)).unwrap();
    }
    lk::settle(&mut e);

    let tracer = lk::obj(&e, lk::P0, echo_tracer());
    assert!(
        e.state()
            .object(tracer)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );

    // Turn face up for {2}{U}: trigger bounces opponent's Hill Giant to hand.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 2)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: tracer,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[giant], &[]);
    lk::settle(&mut e);

    assert!(
        !e.state()
            .object(tracer)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, tracer), (2, 2));
    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert!(on_battlefield(&e, lk::P1, index::HILL_GIANT).is_none());
    assert!(in_hand(&e, lk::P1, index::HILL_GIANT).is_some());
}
