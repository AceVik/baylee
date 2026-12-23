use super::{hits, me, permanent, rule, state};
use crate::event::{Cause, GameEvent, JournalEntry};
use crate::zone::Zone;
use baylee_cards_dsl::{Filter, ReplacementRule, Trigger, ZoneRef};
use baylee_core::types::TypeSet;

/// "Whenever one or more permanents enter" under "creatures entering don't
/// cause abilities to trigger": the creature of the group causes nothing, and
/// the land that entered with it still does, once.
#[test]
fn a_group_that_enters_triggers_for_the_members_that_may_cause_it() {
    let mut state = state();
    let watcher = permanent(&mut state, me(), "Watcher");
    let creature = permanent(&mut state, me(), "Creature");
    let land = permanent(&mut state, me(), "Land");
    for (id, types) in [(creature, TypeSet::CREATURE), (land, TypeSet::LAND)] {
        std::sync::Arc::make_mut(&mut state.object_mut(id).unwrap().base).types = types;
        state.invalidate_projections();
        state.refresh_characteristics();
        assert_eq!(state.object(id).unwrap().characteristics().types, types);
    }
    let entry = |seq, object| JournalEntry {
        seq,
        event: GameEvent::ZoneChanged {
            object,
            from: Zone::Library,
            to: Zone::Battlefield,
            cause: Cause::Effect,
            place: None,
        },
        tap_observation: None,
        departure: None,
        damage_source_version: None,
        excess_damage: 0,
        same_damage: false,
        aside: false,
    };
    let together = [entry(1, creature), entry(2, land)];
    let alone = [entry(1, creature)];
    let group = Trigger::ChangesZoneAll {
        origin: None,
        destination: Some(ZoneRef::Battlefield),
        filter: &Filter::Any,
        exclude_self: false,
    };
    let of = |state: &_, batch: &[JournalEntry]| {
        batch
            .iter()
            .map(|entry| hits(&group, &entry.event, batch, state, watcher, me()))
            .collect::<Vec<_>>()
    };
    assert_eq!(of(&state, &together), [1, 0]);
    assert_eq!(of(&state, &alone), [1]);
    rule(
        &mut state,
        me(),
        ReplacementRule::EntryTriggerSuppress(&Filter::CREATURE),
    );
    assert_eq!(of(&state, &together), [0, 1]);
    assert_eq!(of(&state, &alone), [0]);
    // A card that leaves the library is another event, whatever it becomes.
    let left = Trigger::ChangesZoneAll {
        origin: Some(ZoneRef::Library),
        destination: None,
        filter: &Filter::Any,
        exclude_self: false,
    };
    assert_eq!(
        hits(&left, &alone[0].event, &alone, &state, watcher, me()),
        1
    );
}
