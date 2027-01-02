//! The planar deck, the plane it shows and the planar die of a Planechase
//! game (CR 901), played with one planar deck for the whole table (CR
//! 901.15).
//!
//! The face-up card and temporarily revealed chaos sources have objects.
//! Turning a card up and handing it on both happen within the command
//! zone (CR 311.2).
use crate::choice::{GrantedActionKind, GrantedActionOffer};
use crate::event::{GameEvent, JournalEntry};
use crate::granted::GrantedAction;
use crate::rng::GameRng;
use crate::state::{CardLookup, GameState};
use crate::trigger::PendingTrigger;
use crate::turn::Phase;
use crate::zone::{Zone, ZoneLocation, ZonePosition};
use baylee_cards_dsl::{Duration, Effect, SpecialActionCost, SpecialActionTiming};
use baylee_core::ids::{AbilityRef, DamageSourceRef, GrantedActionId, ObjectId, PlayerId};
use baylee_core::mana::ManaCost;
use baylee_core::planar::PlanarFace;
use baylee_core::preset::DeckEntry;
use smallvec::SmallVec;

/// What a Planechase game holds beside its zones.
///
/// The deck is a list here and no zone: its order is hidden from everybody,
/// and only the face-up plane is listed in the command zone of its owner,
/// the planar controller (CR 311.2, CR 901.15b).
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Planar {
    /// The face-down planar deck, the top card last. Never in a view, a log
    /// line or a fork.
    pub(crate) deck: Vec<DeckEntry>,
    /// The face-up plane; `None` until the opening hands are kept (CR 901.5).
    pub face_up: Option<ObjectId>,
    /// The planar controller (CR 311.5).
    pub controller: PlayerId,
    /// How often each seat took the special action of rolling the planar die
    /// this turn, which is what its next roll costs (CR 901.9).
    pub rolls: SmallVec<[u32; 8]>,
}

#[cfg(any(test, feature = "test-support"))]
impl Planar {
    /// The face-down deck, the top card last, for a card's own test.
    #[must_use]
    pub fn deck_for_tests(&self) -> &[DeckEntry] {
        &self.deck
    }
}

impl std::fmt::Debug for Planar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Planar")
            .field("remaining", &self.deck.len())
            .field("face_up", &self.face_up)
            .field("controller", &self.controller)
            .field("rolls", &self.rolls)
            .finish()
    }
}

impl Planar {
    /// Number of cards in the face-down deck, excluding the current plane.
    #[must_use]
    pub fn remaining(&self) -> u32 {
        u32::try_from(self.deck.len()).unwrap_or(u32::MAX)
    }

    /// Only the multiset is public. Shuffling the live order with a known
    /// policy seed would let a search recover it by undoing the shuffle.
    #[cfg(any(test, feature = "fork"))]
    pub(crate) fn redeal(&mut self, rng: &mut GameRng) {
        self.deck.sort_unstable_by_key(|card| card.card);
        rng.shuffle(&mut self.deck);
    }

    pub(crate) fn deal(
        entries: &[DeckEntry],
        controller: PlayerId,
        seats: u8,
        rng: &mut GameRng,
    ) -> Self {
        let mut deck = entries.to_vec();
        rng.shuffle(&mut deck);
        Self {
            deck,
            face_up: None,
            controller,
            rolls: smallvec::smallvec![0; usize::from(seats)],
        }
    }
}

impl GameState {
    /// Read a plane's static "you" for each head of the controlling
    /// team (CR 901.12c). An effect of a resolved ability still has a
    /// single controller, even if its source was that same plane.
    pub(crate) fn static_you(
        &self,
        fx: &crate::effects::ContinuousEffect,
        player: PlayerId,
    ) -> PlayerId {
        if self.two_headed_giant()
            && fx.origin.is_static()
            && self
                .planar
                .as_ref()
                .is_some_and(|p| p.face_up.is_some() && p.face_up == fx.source)
            && self.turn_member(player, fx.controller)
        {
            player
        } else {
            fx.controller
        }
    }

    /// The controller also owns the shared deck (CR 901.15b). Changing
    /// seats within the command zone preserves counters and incarnation.
    pub(crate) fn hand_plane_to(&mut self, player: PlayerId) {
        let Some(planar) = &mut self.planar else {
            return;
        };
        let old = std::mem::replace(&mut planar.controller, player);
        if old == player {
            return;
        }
        let Some(id) = planar.face_up else { return };
        self.zones.remove(id, ZoneLocation::Command(old));
        self.zones
            .insert(id, ZoneLocation::Command(player), ZonePosition::Top, true);
        let plane = self.object_mut(id).expect("face-up plane");
        plane.owner = player;
        plane.base_controller = player;
        plane.controller = player;
        plane.zone_owner = Some(player);
        self.invalidate_projections();
    }

    /// Hand over before any of the departing seats' objects disappear
    /// (CR 800.4p). Both heads leave together (CR 901.12b).
    pub(crate) fn planar_controller_leaves(&mut self, leaving: &[PlayerId]) {
        let Some(planar) = &self.planar else { return };
        let player = planar.controller;
        if !leaving.contains(&player) {
            return;
        }
        let heir = (1..self.players.len())
            .map(|offset| self.turn_order_player(player, offset))
            .find(|&next| !self.has_left(next) && !leaving.contains(&next));
        if let Some(heir) = heir {
            self.hand_plane_to(heir);
        } else {
            self.planar = None;
        }
    }
}

/// After the last opening-hand action and any concessions (CR 103.7, 901.5).
pub(crate) fn set_starting_plane(state: &mut GameState) {
    let player = state.turn.active;
    turn_up(state, player, None);
}

/// A revealed card can be the source of a chaos ability (CR 311.7).
/// Only `turn_up` installs the object as the plane the table is on.
pub(crate) fn create_plane(state: &mut GameState, player: PlayerId, entry: DeckEntry) -> ObjectId {
    let def = state
        .bases
        .card(entry.card)
        .expect("plane admitted at setup");
    let id = state.create_admitted_card(player, entry, def, &[]);
    let object = state.object_mut(id).expect("fresh plane");
    object.zone = Zone::Command;
    object.zone_owner = Some(player);
    id
}

fn turn_up(state: &mut GameState, player: PlayerId, from: Option<ObjectId>) {
    let planar = state.planar.as_mut().expect("planar deck");
    let entry = planar
        .deck
        .pop()
        .expect("a plane is turned down before the next turns up");
    let to = create_plane(state, player, entry);
    state.track_card_statics(to, state.bases.card(entry.card).expect("admitted plane"));
    state
        .zones
        .insert(to, ZoneLocation::Command(player), ZonePosition::Top, true);
    let planar = state.planar.as_mut().expect("planar deck");
    planar.controller = player;
    planar.face_up = Some(to);
    state.invalidate_projections();
    state
        .journal
        .record(GameEvent::Planeswalked { player, from, to });
}

/// Return a revealed group to the bottom of the planar deck. The
/// arrangement lists the bottom card last, while the deck stores it
/// first. A library arrangement must pass through here unchanged.
pub(crate) fn put_back(state: &mut GameState, bottom: &[ObjectId]) -> bool {
    let Some(planar) = &state.planar else {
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
        if object.zone != Zone::Command
            || planar.face_up == Some(id)
            || !object
                .base
                .types
                .contains(baylee_core::types::TypeSet::PLANE)
        {
            return false;
        }
        let Some(card) = object.card else {
            return false;
        };
        let Some(index) = group
            .iter()
            .position(|entry| entry.card == card.index && entry.print == card.print)
        else {
            return false;
        };
        ordered.push(group.swap_remove(index));
    }
    let deck = &mut state.planar.as_mut().expect("planar deck").deck;
    deck.truncate(start);
    deck.splice(..0, ordered);
    for &id in bottom {
        state.arena.remove(id);
    }
    true
}

/// Naya allows any number of land plays. Only this printed grant on
/// the active plane is unlimited. Adding finite bonuses to the counter's
/// limit must not confer the same permission.
pub(crate) fn unlimited_lands(state: &GameState, player: PlayerId) -> bool {
    let Some(plane) = state.planar.as_ref().and_then(|p| p.face_up) else {
        return false;
    };
    state.effects.iter().any(|fx| {
        fx.source == Some(plane)
            && fx.origin == crate::effects::EffectOrigin::Static
            && matches!(
                fx.modifier,
                baylee_cards_dsl::Modifier::ExtraLandDrops(u8::MAX)
            )
            && state.turn_member(player, fx.controller)
    })
}

/// Priority is the caller's question. Neither flash nor an extra permission
/// to cast a sorcery can open this window (CR 116.2i).
pub(crate) fn roll_action(state: &GameState, player: PlayerId) -> Option<GrantedAction> {
    let planar = state.planar.as_ref()?;
    if !matches!(state.turn.phase, Phase::FirstMain | Phase::SecondMain)
        || !state.zones.stack_is_empty()
        || !state.is_active_player(player)
        || state.has_left(player)
    {
        return None;
    }
    let object = planar.face_up?;
    let count = planar.rolls[usize::from(player.get())];
    Some(GrantedAction {
        player,
        offer: GrantedActionOffer {
            id: GrantedActionId::PLANAR_ROLL,
            source: DamageSourceRef {
                object,
                version: state.object(object)?.version,
            },
            ability: None,
            timing: SpecialActionTiming::Priority,
            cost: SpecialActionCost::Mana(ManaCost::from_symbol_generic(count)),
            effect: GrantedActionKind::RollPlanarDie,
        },
    })
}

/// Only taking the special action raises the price (CR 901.9).
pub(crate) fn paid_roll(state: &mut GameState, player: PlayerId) {
    state.planar.as_mut().expect("paid planar roll").rolls[usize::from(player.get())] += 1;
    roll(state, player);
}

/// One draw, no numerical result (CR 901.3a, 901.9d). An effect that
/// instructs a player to roll uses this same die, even during a response.
pub(crate) fn roll(state: &mut GameState, player: PlayerId) {
    let face = match state.rng.below(6) {
        0 => PlanarFace::Planeswalk,
        1 => PlanarFace::Chaos,
        _ => PlanarFace::Blank,
    };
    state
        .journal
        .record(GameEvent::PlanarDieRolled { player, face });
    // "Whenever you roll one or more dice" hears this die too (CR 706.7).
    state.note_chance(player);
}

/// The roll triggers a rule of the game, controlled by the roller even
/// when someone else controls the plane (CR 901.8).
pub(crate) fn collect(events: &[JournalEntry], triggers: &mut Vec<PendingTrigger>) {
    for entry in events {
        let GameEvent::PlanarDieRolled {
            player,
            face: PlanarFace::Planeswalk,
        } = entry.event
        else {
            continue;
        };
        triggers.push(PendingTrigger {
            source: ObjectId::NO_SOURCE,
            ability_index: AbilityRef::SYNTHETIC,
            controller: player,
            timestamp: 0,
            synthetic_effects: Some(&[Effect::Planeswalk]),
            text: crate::text_changes::TextChangeMap::IDENTITY,
            event_player: Some(player),
            event_counters: None,
            source_version: None,
            related_objects: None,
            found_objects: None,
            grantor: None,
            event_subject: None,
            event_ability: None,
            event_object_identity: None,
            counter_source_version: None,
            event_mana: None,
            event_mana_value: None,
            event_tap_snapshot: None,
            event_departure: None,
            event_amount: None,
            abilities: None,
            event_object: None,
            implicit_target: None,
            once_per_turn: false,
            synthetic_target: None,
            chosen_mode: None,
            synthetic_condition: None,
            in_chosen_order: false,
        });
    }
}

/// The outgoing plane hears the departure and the incoming plane the
/// arrival. Neither can observe the other's part of a resolution.
pub(crate) fn while_face_up(events: &[JournalEntry], source: ObjectId) -> &[JournalEntry] {
    let start = events
        .iter()
        .position(|row| {
            matches!(row.event,
        GameEvent::Planeswalked { to, .. } if to == source)
        })
        .unwrap_or(0);
    let end = events
        .iter()
        .position(|row| {
            matches!(row.event,
        GameEvent::Planeswalked { from: Some(id), .. } if id == source)
        })
        .map_or(events.len(), |at| at + 1);
    &events[start..end]
}

/// Only the planar controller planeswalks (CR 701.31), whoever rolled.
/// The old plane goes under first, so even a one-card deck cycles.
pub(crate) fn planeswalk(state: &mut GameState) {
    let Some((player, old)) = state
        .planar
        .as_ref()
        .and_then(|p| Some((p.controller, p.face_up?)))
    else {
        return;
    };
    state.remember_damage_source(old);
    state.zones.remove(old, ZoneLocation::Command(player));
    let plane = state.arena.remove(old).expect("face-up plane");
    let card = plane.card.expect("a plane is a card");
    // Keep its last face for the trigger scan (CR 901.11b). The scan
    // captures the ability list before discarding this object.
    state.ceased.push(plane);
    state.offboard_static_candidates.retain(|&id| id != old);
    state.printed_pt_cda.retain(|&(id, _)| id != old);
    state.planar.as_mut().expect("planar deck").deck.insert(
        0,
        DeckEntry {
            card: card.index,
            print: card.print,
            rule_print: None,
            choices: baylee_core::card_metadata::DeckChoices::default(),
        },
    );
    state
        .effects
        .remove_where(|fx| fx.duration == Duration::UntilPlaneswalk);
    turn_up(state, player, Some(old));
    // The following instruction may already need the new plane's rules.
    let lookup = state.bases.clone();
    state.sync_board_rules(lookup.as_ref());
    state.refresh_characteristics();
}
