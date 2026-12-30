//! Revealing planes for chaos (CR 311.7). The deck is stored bottom first.
//! Only the revealed group has object handles, and none of those handles
//! enters the command-zone list or takes the face-up plane's place.
use super::{AwaitingOp, Resolution};
use crate::choice::{ArrangePile, ArrangePlace, ArrangePrompt, Pending};
use crate::event::GameEvent;
use crate::planar::{create_plane, put_back};
use crate::state::GameState;
use crate::text_changes::TextChangeMap;
use crate::trigger::PendingTrigger;
use crate::zone::Zone;
use baylee_cards_dsl::{AbilityDef, Trigger, TriggerZone};
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_core::preset::DeckEntry;

/// The planar controller controls the abilities (CR 311.7). Save each
/// ability list now, before the sources disappear. The ordinary queue asks
/// for order, modes and targets after the resolving ability has finished.
fn trigger_chaos(state: &mut GameState, source: ObjectId, controller: PlayerId) {
    let object = state.object(source).expect("just revealed");
    let list = object.ability_list(state.bases.as_ref());
    let version = object.version;
    let timestamp = object.timestamp;
    for (index, ability) in list.abilities.iter().enumerate() {
        let AbilityDef::Triggered {
            trigger: Trigger::ChaosEnsues,
            zone: TriggerZone::Command,
            ..
        } = ability
        else {
            continue;
        };
        state.reflexive.push(PendingTrigger {
            source,
            controller,
            timestamp,
            source_version: Some(version),
            ability_index: u32::try_from(index).expect("printed ability index"),
            abilities: Some(list.clone()),
            text: TextChangeMap::IDENTITY,
            event_counters: None,
            related_objects: None,
            found_objects: None,
            grantor: None,
            event_subject: None,
            event_ability: None,
            event_object_identity: None,
            counter_source_version: None,
            event_object: None,
            event_mana_value: None,
            event_tap_snapshot: None,
            event_departure: None,
            event_mana: None,
            event_amount: None,
            event_player: None,
            implicit_target: None,
            synthetic_effects: None,
            synthetic_target: None,
            once_per_turn: false,
            chosen_mode: None,
            synthetic_condition: None,
            in_chosen_order: false,
        });
    }
}

pub(super) fn chaos_of_revealed_planes(
    state: &mut GameState,
    res: &mut Resolution,
    count: u8,
) -> Option<Pending> {
    let player = res.controller;
    let planar = state.planar.as_ref()?;
    let controller = planar.controller;
    let entries: Vec<_> = planar
        .deck
        .iter()
        .rev()
        .take(usize::from(count))
        .copied()
        .collect();
    if entries.is_empty() {
        return None;
    }
    let cards: Vec<_> = entries
        .into_iter()
        .map(|entry| create_plane(state, controller, entry))
        .collect();
    state.journal.record(GameEvent::Revealed {
        player,
        cards: cards.clone(),
    });
    for &source in &cards {
        trigger_chaos(state, source, controller);
    }
    if cards.len() == 1 {
        assert!(put_back(state, &cards));
        return None;
    }
    res.awaiting = Some(AwaitingOp::DigBottom);
    let n = u32::try_from(cards.len()).expect("at most the requested number");
    Some(Pending::Arrange {
        player,
        cards,
        piles: vec![ArrangePile::all_of(ArrangePlace::LibraryBottom, n)],
        prompt: ArrangePrompt::Order,
    })
}

// PLANE-DIE: tests deal a known group without rolling or shuffling.
#[cfg(feature = "test-support")]
impl GameState {
    #[doc(hidden)]
    pub fn seed_planes_for_tests(
        &mut self,
        controller: PlayerId,
        source: ObjectId,
        deck: Vec<DeckEntry>,
    ) {
        self.planar = Some(Box::new(crate::planar::Planar {
            controller,
            face_up: Some(source),
            deck,
            rolls: smallvec::smallvec![0;self.players.len()],
        }));
    }
}
