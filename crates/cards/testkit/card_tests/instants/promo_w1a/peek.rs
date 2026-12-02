//! `cards/sets/2001/src/ody/peek.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "873abbf4-c9b5-4b8f-8cd0-613cf3b9b1d5"
fn peek() -> CardIndex {
    card_index("873abbf4-c9b5-4b8f-8cd0-613cf3b9b1d5")
}

/// `Peek` ({U}): privately looks at target player's hand (without publicly
/// revealing it) and draws a card.
#[test]
fn peek_looks_at_target_players_hand_and_draws_a_card() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[peek()],
        &[index::GRIZZLY_BEARS, index::LIGHTNING_BOLT],
    );
    let p1_bears = in_hand(&engine, P1, index::GRIZZLY_BEARS).unwrap();
    let p1_bolt = in_hand(&engine, P1, index::LIGHTNING_BOLT).unwrap();
    let journal_before = engine.state().journal.entries().len();

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut engine, P0, peek());
    match engine.pending().clone() {
        Pending::ChoosePlayer { options, .. } => {
            assert!(options.contains(&P0) && options.contains(&P1));
            engine.apply(P0, PlayerAction::ChoosePlayer(P1)).unwrap();
        }
        Pending::ChooseTargets { .. } => lk::aim(&mut engine, &[], &[P1]),
        other => panic!("expected target player prompt, got {other:?}"),
    }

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
        panic!("expected LookAtHand prompt, got {:?}", engine.pending());
    };
    assert_eq!(player, P0);
    assert_eq!(prompt, ChoicePrompt::LookAtHand);
    assert_eq!((min, max), (0, 0));
    assert_eq!(options.len(), 2);
    assert!(options.contains(&p1_bears) && options.contains(&p1_bolt));
    engine
        .apply(P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    lk::settle(&mut engine);

    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(P0)).len(),
        1,
        "caster drew a card"
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(P1)).len(),
        2,
        "target player's hand is untouched"
    );
    assert!(
        !engine.state().journal.entries()[journal_before..]
            .iter()
            .any(|e| matches!(e.event, GameEvent::Revealed { .. })),
        "looking at a hand must not publicly reveal it"
    );
}
