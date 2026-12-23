//! `cards/enchantments/sagas/mv_4/revival_of_the_ancestors.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// On to player 0's next first main phase, where the Saga's next chapter waits.
fn next_main(e: &mut Engine<RegistryLookup>) {
    pass_until(e, |e| e.state().turn.active == P1);
    pass_until(e, |e| {
        e.state().turn.active == P0 && e.state().turn.phase == Phase::FirstMain
    });
}

/// Chapter II divides its three counters as the ability goes on the stack
/// (CR 601.2d), two to one Spirit and one to another.
#[test]
fn chapter_two_distributes_three_counters_as_announced() {
    let saga = index::REVIVAL_OF_THE_ANCESTORS;
    let mut e = kit::game_now(SEED, &[], &[], &[saga], &[]);
    kit::float(
        &mut e,
        P0,
        &[
            (ManaColor::White, 1),
            (ManaColor::Black, 1),
            (ManaColor::Green, 2),
        ],
    );
    cast_with_floating(&mut e, P0, saga);
    kit::settle(&mut e);
    let saga_id = kit::obj(&e, P0, saga);
    let spirits: Vec<ObjectId> = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|id| *id != saga_id)
        .collect();
    assert_eq!(spirits.len(), 3);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    assert!(
        e.apply(
            P0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![]
            }
        )
        .is_err(),
        "one, two, or three"
    );
    kit::aim(&mut e, &spirits[..2], &[]);
    let Pending::ChooseNumber { min, max, .. } = e.pending().clone() else {
        panic!("the division, got {:?}", e.pending());
    };
    assert_eq!((min, max), (1, 2));
    e.apply(P0, PlayerAction::ChooseNumber(2)).unwrap();
    kit::settle(&mut e);
    assert_eq!(
        spirits.iter().map(|s| pt(&e, *s)).collect::<Vec<_>>(),
        [(3, 3), (2, 2), (1, 1)]
    );
    next_main(&mut e);
    kit::settle(&mut e);
    assert!(on_battlefield(&e, P0, saga).is_none());
    for spirit in spirits {
        assert!(keywords(&e, spirit).contains(KeywordSet::TRAMPLE.union(KeywordSet::LIFELINK)));
    }
}
