//! Revealing planes for chaos (CR 311.7). The deck is stored bottom first.
//! Only the revealed group has object handles, and none of those handles
//! enters the command-zone list or takes the face-up plane's place.
use super::{AwaitingOp, Resolution};
use crate::choice::{ArrangePile, ArrangePlace, ArrangePrompt, Pending};
use crate::event::GameEvent;
use crate::object::{CardRef, Characteristics, GameObject};
use crate::state::{CardLookup, GameState};
use crate::text_changes::TextChangeMap;
use crate::trigger::PendingTrigger;
use crate::zone::Zone;
use baylee_cards_dsl::{AbilityDef, Trigger, TriggerZone};
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_core::preset::DeckEntry;

fn create_plane(state: &mut GameState, player: PlayerId, entry: DeckEntry) -> ObjectId {
    let def = state
        .bases
        .card(entry.card)
        .expect("a plane admitted at setup");
    let base = Characteristics::of_card(def, state.names.intern(def.name()));
    state.timestamp += 1;
    let timestamp = state.timestamp;
    state.arena.insert_with(|id| {
        let card = CardRef {
            index: entry.card,
            print: entry.print,
        };
        let mut plane = GameObject::new_card(id, player, card, base);
        plane.zone = Zone::Command;
        plane.zone_owner = Some(player);
        plane.timestamp = timestamp;
        plane.controlled_since = timestamp;
        plane.deck_choices = entry.choices;
        plane
    })
}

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

/// Handles only a planar bottom pile. An ordinary library arrangement has
/// no command-zone cards. The choice validator already checks the exact
/// permutation. Keep the entries intact, including their printing metadata.
pub(super) fn put_back(state: &mut GameState, bottom: &[ObjectId]) -> bool {
    let Some(planar) = state.planar.as_ref() else {
        return false;
    };
    if bottom.is_empty() || bottom.len() > planar.deck.len() {
        return false;
    }
    let start = planar.deck.len() - bottom.len();
    let mut group = planar.deck[start..].to_vec();
    let mut ordered = Vec::with_capacity(group.len());
    for &id in bottom.iter().rev() {
        let Some(object) = state.object(id) else {
            return false;
        };
        if object.zone != Zone::Command || planar.face_up == Some(id) {
            return false;
        }
        let Some(card) = object.card else {
            return false;
        };
        let Some(i) = group
            .iter()
            .position(|entry| entry.card == card.index && entry.print == card.print)
        else {
            return false;
        };
        ordered.push(group.swap_remove(i));
    }
    let deck = &mut state.planar.as_mut().expect("checked above").deck;
    deck.truncate(start);
    deck.splice(..0, ordered);
    for &id in bottom {
        state.arena.remove(id);
    }
    true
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

    #[doc(hidden)]
    pub fn order_planes_for_tests(
        &mut self,
        bottom: &[ObjectId],
    ) -> Vec<baylee_core::ids::CardIndex> {
        assert!(put_back(self, bottom));
        self.planar
            .as_ref()
            .unwrap()
            .deck
            .iter()
            .map(|e| e.card)
            .collect()
    }
}
