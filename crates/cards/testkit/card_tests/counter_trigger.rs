//! Play a response to a trigger that puts counters on the event object.

use super::legends_kit::{self as lk, P0};
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

/// Cast the creature and stop at the first priority after it enters.
#[track_caller]
pub fn enter(e: &mut Engine<RegistryLookup>, card: ObjectId) {
    e.apply(P0, PlayerAction::CastSpell { card }).unwrap();
    pass_until(e, |e| {
        e.state().zones.contains(card, ZoneLocation::Battlefield)
            && matches!(e.pending(), Pending::Priority { player: P0, .. })
    });
}

/// Resolve Cloudshift and any fresh entry trigger. Stop with the original
/// trigger still waiting, so its contribution can be measured separately.
#[track_caller]
pub fn blink(e: &mut Engine<RegistryLookup>, source: ObjectId, creature: ObjectId) -> ObjectId {
    let &[trigger] = e.state().zones.list(ZoneLocation::Stack).as_slice() else {
        panic!("one trigger expected");
    };
    let ability = e.state().object(trigger).unwrap();
    assert_eq!(ability.ability.unwrap().source, source);
    assert_eq!(ability.event_object, Some(creature));
    let before = identity(e, creature);
    lk::float(e, P0, &[(ManaColor::White, 1)]);
    cast_with_floating(e, P0, index::CLOUDSHIFT);
    lk::aim(e, &[creature], &[]);
    pass_until(e, |e| {
        e.state().zones.list(ZoneLocation::Stack).as_slice() == [trigger]
            && matches!(e.pending(), Pending::Priority { .. })
    });
    assert!(
        e.state()
            .zones
            .contains(creature, ZoneLocation::Battlefield)
    );
    assert_ne!(before, identity(e, creature));
    trigger
}

/// Check that the ability resolved even if it could no longer put counters.
#[track_caller]
pub fn resolve(e: &mut Engine<RegistryLookup>, trigger: ObjectId) {
    lk::settle(e);
    assert!(e.journal().entries().iter().any(|entry| matches!(
        entry.event,
        GameEvent::StackObjectResolved { object } if object == trigger
    )));
}
