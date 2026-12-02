//! `cards/sets/2000/src/inv/stand.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "6343aa78-2df6-41f3-9366-4933f9e6a93e"
fn stand() -> CardIndex {
    card_index("6343aa78-2df6-41f3-9366-4933f9e6a93e")
}

/// `Stand` ({W}): prevents the next 2 damage that would be dealt to target
/// creature this turn, letting a 2/2 survive a 3-damage `Lightning Bolt`.
#[test]
fn stand_prevents_next_two_damage_to_target_creature() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[],
        &[stand(), lightning_bolt()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);

    lk::float(&mut engine, P0, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut engine, P0, stand());
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        let slot = options
            .iter()
            .find(|o| matches!(o.kind, CastModeKind::Face(0)))
            .expect("Stand (face 0) is offered");
        engine
            .apply(
                P0,
                PlayerAction::ChooseMode(usize::try_from(slot.index).unwrap()),
            )
            .unwrap();
    }
    lk::aim(&mut engine, &[bears], &[]);
    lk::settle(&mut engine);

    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut engine, P0, lightning_bolt(), &[bears], &[]);

    assert!(
        on_battlefield(&engine, P0, index::GRIZZLY_BEARS).is_some(),
        "preventing 2 of 3 damage saves the 2/2"
    );
    assert_eq!(lk::damage_on(&engine, bears), 1);
}

/// `Deliver` ({2}{U}): returns target permanent to its owner's hand.
#[test]
fn deliver_returns_target_permanent_to_owners_hand() {
    let mut engine = lk::game(SEED, &[], &[index::SOL_RING], &[stand()], &[]);
    let ring = lk::obj(&engine, P1, index::SOL_RING);

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut engine, P0, stand());
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        let slot = options
            .iter()
            .find(|o| matches!(o.kind, CastModeKind::Face(1)))
            .expect("Deliver (face 1) is offered");
        engine
            .apply(
                P0,
                PlayerAction::ChooseMode(usize::try_from(slot.index).unwrap()),
            )
            .unwrap();
    }
    lk::aim(&mut engine, &[ring], &[]);
    lk::settle(&mut engine);

    assert!(on_battlefield(&engine, P1, index::SOL_RING).is_none());
    assert!(in_hand(&engine, P1, index::SOL_RING).is_some());
}
