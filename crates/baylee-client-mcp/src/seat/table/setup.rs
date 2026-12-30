//! Waiting-room state and authority-confirmed changes for a paired seat.
use super::{Hub, Table, ipc, status};
use crate::seat::setup_tools::Import;
use baylee_core::mcp::{Profile, Table as Rules};
use baylee_seat::deck::Deck;
use serde_json::{Value, json};
use std::{collections::BTreeMap, time::Duration};
use tokio::sync::oneshot;
use uuid::Uuid;

const MAX_DECKS: usize = 12;

/// One authorized change for the room that owns the seat.
pub enum Edit {
    /// Assign this submitted deck to the chair.
    Deck(Box<Deck>),
    /// Change the chair's name and icon.
    Profile(Profile),
}

/// A pending chair edit. The lobby resolves it once at the authority.
pub struct SetupRequest {
    id: ipc::Id,
    /// The edit requested by the companion.
    pub edit: Edit,
    reply: oneshot::Sender<Value>,
}

impl SetupRequest {
    /// Zero-based chair this request is authorized to change.
    #[must_use]
    pub const fn seat(&self) -> u8 {
        self.id.seat
    }
}

#[derive(Default)]
pub(super) struct Setup {
    rules: Option<Rules>,
    shared_deck: Option<baylee_core::deckrow::SharedDeck>,
    current_deck: Option<String>,
    deck_locked: bool,
    submitted: Option<Box<Deck>>,
    deck_blocked: bool,
    profile: Profile,
    decks: BTreeMap<Uuid, Deck>,
    queued: Option<SetupRequest>,
    busy: bool,
}

impl Setup {
    pub(super) fn same_deck(&self) -> bool {
        self.rules
            .as_ref()
            .is_some_and(|rules| rules.preset.modes.same_deck)
    }

    pub(super) fn published(&self) -> bool {
        self.rules.is_some()
    }
    pub(super) fn started(&mut self, format: baylee_core::preset::FormatId) {
        if let Some(rules) = &mut self.rules {
            rules.waiting = false;
            rules.engine_format = Some(format);
        }
        if let Some(request) = self.queued.take() {
            self.busy = false;
            let _ = request.reply.send(status("setup_closed"));
        }
    }

    pub(super) fn ready_problem(&self) -> Option<&'static str> {
        if self.busy {
            Some("setup_pending")
        } else if self.waiting() && self.current_deck.is_none() {
            Some("deck_required")
        } else if self.waiting() && self.deck_blocked {
            Some("deck_not_legal")
        } else {
            None
        }
    }

    fn waiting(&self) -> bool {
        self.rules.as_ref().is_some_and(|rules| rules.waiting)
    }
}

impl Table {
    /// Publish only the public room projection and the assigned chair's deck name.
    pub fn publish_setup(&self, seat: u8, rules: Rules, deck: Option<String>, deck_blocked: bool) {
        let locked = deck.is_some();
        self.publish_setup_with_lock(seat, rules, deck, deck_blocked, locked, None);
    }

    /// Only the authority knows whether a visible deck is a default or an assignment.
    pub fn publish_setup_with_lock(
        &self,
        seat: u8,
        rules: Rules,
        deck: Option<String>,
        deck_blocked: bool,
        deck_locked: bool,
        shared_deck: Option<baylee_core::deckrow::SharedDeck>,
    ) {
        if let Some(binding) = self.hub.state().bindings.get_mut(&seat) {
            if rules.waiting
                && (deck_blocked
                    || (binding.setup.rules.is_some()
                        && (binding.setup.shared_deck != shared_deck
                            || binding.setup.current_deck != deck
                            || binding.setup.deck_locked != deck_locked)))
            {
                binding.confirmed = false;
            }
            binding.setup.shared_deck = shared_deck;
            binding.setup.rules = Some(rules);
            if deck_locked || binding.setup.current_deck != deck {
                binding.setup.submitted = None;
            }
            binding.setup.deck_locked = deck_locked;
            if deck_locked
                && binding
                    .setup
                    .queued
                    .as_ref()
                    .is_some_and(|request| matches!(request.edit, Edit::Deck(_)))
            {
                binding.setup.busy = false;
                if let Some(request) = binding.setup.queued.take() {
                    let _ = request.reply.send(status("deck_locked"));
                }
            }
            binding.setup.current_deck = deck;
            binding.setup.deck_blocked = deck_blocked;
            if binding.api.is_some() {
                binding.changed();
            }
        }
    }

    /// Take the queued change for one chair without holding the broker lock.
    pub fn take_setup(&self, seat: u8) -> Option<SetupRequest> {
        self.hub
            .state()
            .bindings
            .get_mut(&seat)?
            .setup
            .queued
            .take()
    }

    /// Check that a queued edit still belongs to this chair's live pairing.
    #[must_use]
    pub fn owns_setup(&self, request: &SetupRequest) -> bool {
        self.hub
            .state()
            .bindings
            .get(&request.seat())
            .is_some_and(|binding| {
                binding.id == request.id
                    && !(binding.setup.deck_locked && matches!(request.edit, Edit::Deck(_)))
            })
    }

    /// Return the authority's disposition to the companion.
    pub fn finish_setup(&self, request: SetupRequest, result: Result<(), String>) {
        let mut state = self.hub.state();
        let Some(binding) = state
            .bindings
            .get_mut(&request.seat())
            .filter(|binding| binding.id == request.id)
        else {
            let _ = request.reply.send(status("expired"));
            return;
        };
        binding.setup.busy = false;
        let reply = match result {
            Ok(()) => {
                binding.confirmed = false;
                match request.edit {
                    Edit::Deck(_) if binding.setup.deck_locked => status("deck_locked"),
                    Edit::Deck(deck) => {
                        binding.setup.current_deck = Some(deck.name.clone());
                        binding.setup.submitted = Some(deck);
                        binding.setup.deck_blocked = false;
                        json!({"status":"updated", "deck":binding.setup.current_deck})
                    }
                    Edit::Profile(profile) => {
                        binding.setup.profile = profile;
                        status("updated")
                    }
                }
            }
            Err(reason) => json!({
                "status": "setup_refused",
                "reason": baylee_protocol::refusal::clean_text(&reason),
            }),
        };
        binding.changed();
        let _ = request.reply.send(reply);
    }

    /// The last applied profile for a local seat.
    #[must_use]
    pub fn profile(&self, seat: u8) -> Option<Profile> {
        self.hub
            .state()
            .bindings
            .get(&seat)
            .map(|binding| binding.setup.profile.clone())
    }
}

impl Hub {
    pub(super) fn setup_view(&self, id: ipc::Id) -> Value {
        let state = self.state();
        let Some(binding) = state
            .bindings
            .get(&id.seat)
            .filter(|binding| binding.id == id)
        else {
            return status("expired");
        };
        let Some(rules) = &binding.setup.rules else {
            return status("waiting");
        };
        let decks: Vec<_> = binding
            .setup
            .decks
            .iter()
            .map(|(id, deck)| json!({"deck_id": id, "name": deck.name}))
            .collect();
        json!({
            "status": "ok",
            "seat": format!("P{}", id.seat + 1),
            "table": rules,
            "deck": binding.setup.current_deck,
            "shared_deck": binding.setup.shared_deck,
            "deck_locked": binding.setup.deck_locked,
            "allowed_coverage": ["Implemented", "Generated"],
            "own_deck": binding.setup.submitted.as_deref().map(Deck::upload),
            "templates": if binding.setup.deck_locked { &[][..] } else { TEMPLATES },
            "deck_blocked": binding.setup.deck_blocked,
            "setup_pending": binding.setup.busy,
            "profile": binding.setup.profile,
            "imported_decks": decks,
        })
    }

    pub(super) async fn set_deck(&self, id: ipc::Id, input: Import) -> Value {
        let deck = match self.read_deck(id, input, false).await {
            Ok(deck) => deck,
            Err(reply) => return reply,
        };
        self.edit(id, |_| Some(Edit::Deck(Box::new(deck)))).await
    }

    async fn read_deck(&self, id: ipc::Id, input: Import, store: bool) -> Result<Deck, Value> {
        if let Some(problem) = Self::import_problem(&self.state(), id, store) {
            return Err(status(problem));
        }
        let Ok(parsed) = tokio::task::spawn_blocking(move || parse_deck(input)).await else {
            return Err(status("invalid_deck"));
        };
        parsed.map_err(|reason| {
            json!({
                "status": "invalid_deck",
                "reason": baylee_protocol::refusal::clean_text(&reason),
            })
        })
    }

    pub(super) async fn import_deck(&self, id: ipc::Id, input: Import) -> Value {
        let deck = match self.read_deck(id, input, true).await {
            Ok(deck) => deck,
            Err(reply) => return reply,
        };
        let mut state = self.state();
        if let Some(problem) = Self::import_problem(&state, id, true) {
            return status(problem);
        }
        let binding = state
            .bindings
            .get_mut(&id.seat)
            .expect("checked under the same lock");
        let deck_id = Uuid::now_v7();
        let reply = json!({"status": "imported", "deck_id": deck_id, "name": deck.name});
        binding.setup.decks.insert(deck_id, deck);
        reply
    }

    fn import_problem(state: &super::State, id: ipc::Id, store: bool) -> Option<&'static str> {
        let Some(binding) = state
            .bindings
            .get(&id.seat)
            .filter(|binding| binding.id == id)
        else {
            return Some("expired");
        };
        if binding.setup.rules.is_none() && !state.context.contains_key(&id.seat) {
            Some("waiting")
        } else if !binding.setup.waiting() {
            Some("setup_closed")
        } else if binding.setup.deck_locked {
            Some("deck_locked")
        } else if store && binding.setup.decks.len() >= MAX_DECKS {
            Some("deck_limit")
        } else {
            None
        }
    }

    pub(super) async fn select_deck(&self, id: ipc::Id, deck_id: &str) -> Value {
        if let Some(name) = deck_id
            .strip_prefix("template:")
            .filter(|name| TEMPLATES.contains(name))
        {
            if let Some(problem) = Self::import_problem(&self.state(), id, false) {
                return status(problem);
            }
            let name = name.to_owned();
            let Ok(Ok(deck)) = tokio::task::spawn_blocking(move || template(&name)).await else {
                return status("invalid_deck");
            };
            return self.edit(id, |_| Some(Edit::Deck(Box::new(deck)))).await;
        }
        let Ok(deck_id) = Uuid::parse_str(deck_id) else {
            return status("unknown_deck");
        };
        self.edit(id, |setup| {
            setup
                .decks
                .get(&deck_id)
                .cloned()
                .map(Box::new)
                .map(Edit::Deck)
        })
        .await
    }

    pub(super) async fn profile(&self, id: ipc::Id, profile: Profile) -> Value {
        if !profile.valid() {
            return status("invalid_profile");
        }
        self.edit(id, |_| Some(Edit::Profile(profile))).await
    }

    async fn edit(&self, id: ipc::Id, build: impl FnOnce(&Setup) -> Option<Edit>) -> Value {
        let receive = {
            let mut state = self.state();
            let Some(binding) = state
                .bindings
                .get_mut(&id.seat)
                .filter(|binding| binding.id == id)
            else {
                return status("expired");
            };
            if !binding.setup.waiting() {
                return status("setup_closed");
            }
            if binding.setup.busy {
                return status("setup_pending");
            }
            let Some(edit) = build(&binding.setup) else {
                return status("unknown_deck");
            };
            if binding.setup.deck_locked && matches!(edit, Edit::Deck(_)) {
                return status("deck_locked");
            }
            let (reply, receive) = oneshot::channel();
            binding.setup.busy = true;
            binding.setup.queued = Some(SetupRequest { id, edit, reply });
            binding.changed();
            receive
        };
        match tokio::time::timeout(Duration::from_secs(8), receive).await {
            Ok(Ok(reply)) => reply,
            Ok(Err(_)) => status("expired"),
            Err(_) => status("setup_pending"),
        }
    }
}

const TEMPLATES: &[&str] = &[
    "Victory",
    "Allytifact",
    "Green Stompy",
    "Blue Fliers Tempo",
    "Red Burn",
];

fn template(name: &str) -> Result<Deck, String> {
    let rows = match name {
        "Green Stompy" => include_str!("../../../../../data/decks/eval/green-stompy.txt"),
        "Blue Fliers Tempo" => include_str!("../../../../../data/decks/eval/blue-fliers.txt"),
        "Red Burn" => include_str!("../../../../../data/decks/eval/red-burn.txt"),
        _ => {
            let deck = Deck::acceptance(name).map_err(|why| why.to_string())?;
            deck.check_agent_pool()?;
            return Ok(deck);
        }
    };
    // Drop the evaluation printing identifiers. The room chooses its own prints.
    let document = rows
        .lines()
        .skip(1)
        .map(|row| row.rsplit_once(" (").map_or(row, |(card, _)| card))
        .collect::<Vec<_>>()
        .join("\n");
    parse_deck(Import {
        document,
        name: Some(name.into()),
    })
}

#[test]
fn all_public_templates_resolve() {
    for &name in TEMPLATES {
        let deck = template(name).unwrap();
        assert_eq!(deck.name, name);
        if deck.commanders.is_empty() {
            assert_eq!(deck.list.main.iter().map(|row| row.count).sum::<u32>(), 60);
        }
    }
}

pub(super) fn parse_deck(input: Import) -> Result<Deck, String> {
    let mut deck = Deck::from_text_bounded(&input.document, "Imported deck", 250)
        .map_err(|why| why.to_string())?;
    if let Some(name) = input.name {
        deck.name = name;
    }
    if deck.name.trim().is_empty()
        || deck.name.len() > 64
        || deck.name.chars().any(|c| {
            c.is_control() || matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
        })
    {
        return Err("Choose a deck name of 1–64 bytes without control characters.".into());
    }
    if deck.list.main.is_empty() || deck.list.commanders.len() > 2 {
        return Err("A deck needs a main deck and can have at most two commanders.".into());
    }
    deck.check_agent_pool()?;
    deck.list.name.clone_from(&deck.name);
    Ok(deck)
}
