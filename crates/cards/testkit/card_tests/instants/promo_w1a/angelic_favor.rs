//! `cards/sets/2000/src/nem/angelic_favor.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "37162c6e-ac31-4386-9d1e-76aa66070b35"
fn angelic_favor() -> CardIndex {
    card_index("37162c6e-ac31-4386-9d1e-76aa66070b35")
}

/// `Angelic Favor` ({3}{W}): may only be cast during combat, can be cast by
/// tapping an untapped creature you control if you control a Plains, creates a
/// 4/4 white Angel token with flying, and exiles it at the next end step.
#[test]
fn angelic_favor_only_during_combat_and_exiles_angel_at_end_step() {
    let mut engine = lk::game(
        SEED,
        &[index::PLAINS, index::GRIZZLY_BEARS],
        &[],
        &[angelic_favor()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);

    lk::float(&mut engine, P0, &[(ManaColor::White, 4)]);
    assert!(
        !lk::castable(&engine, P0, angelic_favor()),
        "cannot be cast during a main phase"
    );

    lk::to_step(&mut engine, P0, Step::CombatBegin);
    assert!(
        lk::castable(&engine, P0, angelic_favor()),
        "Plains plus an untapped creature unlocks the alternative cost in combat"
    );
    cast_with_floating(&mut engine, P0, angelic_favor());
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        let alt = options
            .iter()
            .find(|o| matches!(o.kind, CastModeKind::Alternative(0)))
            .unwrap_or_else(|| panic!("expected alternative cost option in {options:?}"));
        engine
            .apply(
                P0,
                PlayerAction::ChooseMode(usize::try_from(alt.index).unwrap()),
            )
            .unwrap();
    }
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected creature tap choice, got {:?}", engine.pending());
    };
    assert_eq!(player, P0);
    assert_eq!((min, max), (1, 1));
    assert_eq!(prompt, ChoicePrompt::CostTap);
    assert_eq!(options, vec![bears]);
    engine
        .apply(
            P0,
            PlayerAction::ChooseObjects {
                objects: vec![bears],
            },
        )
        .unwrap();
    lk::settle(&mut engine);

    assert!(
        lk::tapped(&engine, bears),
        "alternative cost tapped the creature"
    );
    let tokens = tokens_of(&engine, P0);
    assert_eq!(tokens.len(), 1, "created one Angel token");
    let angel = tokens[0];
    assert_eq!(pt(&engine, angel), (4, 4));
    assert!(keywords(&engine, angel).contains(KeywordSet::FLYING));
    assert_eq!(
        engine
            .state()
            .object(angel)
            .unwrap()
            .characteristics()
            .colors,
        ColorSet::of(Color::White)
    );

    reach_their_main_phase(&mut engine, P1);
    assert!(
        tokens_of(&engine, P0).is_empty(),
        "Angel token left the battlefield at the end step"
    );
    assert!(
        engine.state().journal.entries().iter().any(|e| matches!(
            e.event,
            GameEvent::ZoneChanged {
                object,
                to: Zone::Exile,
                ..
            } if object == angel
        )),
        "Angel token was exiled at the beginning of the next end step"
    );
}

/// Without a Plains, the alternative cost is unavailable and the printed
/// `{3}{W}` mana cost must be paid instead.
#[test]
fn angelic_favor_requires_plains_for_alternative_cost() {
    let mut engine = lk::game(
        SEED,
        &[index::FOREST, index::GRIZZLY_BEARS],
        &[],
        &[angelic_favor()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);

    lk::to_step(&mut engine, P0, Step::CombatBegin);
    assert!(
        !lk::castable(&engine, P0, angelic_favor()),
        "without a Plains, tapping a creature cannot pay the spell's cost"
    );

    lk::float(&mut engine, P0, &[(ManaColor::White, 4)]);
    assert!(lk::castable(&engine, P0, angelic_favor()));
    lk::cast_at(&mut engine, P0, angelic_favor(), &[], &[]);

    assert!(
        !lk::tapped(&engine, bears),
        "creature stays untapped when paid with mana"
    );
    assert_eq!(tokens_of(&engine, P0).len(), 1);
}
