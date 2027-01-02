//! Playing with no gateway: the same lobby, answered in this process.
//!
//! Offline used to be one button that dealt a fixed duel — Allytifact against
//! the house, two seats, no choices — and everything the lobby can do was on
//! the other side of an account. That is a strange line to draw: a table of
//! AI chairs needs no server, and neither does a deck builder whose pool is
//! the compiled registry.
//!
//! So offline is **not a second lobby**. `LobbyRequest`/`LobbyEvent` is
//! already a complete, transport-free protocol between the state machine and
//! whatever performs it, and [`lobby::http`](super::http) is one performer.
//! This is the other one: it answers the same requests out of the registry
//! and a file, and every screen above it — the deck list, the builder, the
//! printing picker, the room with its chairs, the ready button, the start
//! button — is the code that was already there. The one thing the shell has
//! to know is which host to install, and [`SeatHandover::local`] says so.
//!
//! What is *not* offered is the half that needs other people: there is no
//! sign-in, no joining somebody else's table, and no handing the room on.
//! Those requests are refused in words rather than ignored, because a button
//! that does nothing is the bug this module is otherwise fixing.

#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use super::*;
use crate::settings::Refused;
use client_core::lobby::local_table;
use client_core::lobby::shelf::portrait::Portrait;
use client_core::lobby::{DeckSummary, GameListing, GameSeat, SeatHandover};

use baylee_core::preset::{AIProfile, GamePreset, SeatController};

/// The name under which the offline deck file is stored.
///
/// Read and written through [`crate::settings::store`], which is a config-dir
/// file natively and `localStorage` in a browser — the same pair the client's
/// own settings already use, so offline decks survive a restart everywhere
/// the client runs and nothing new had to be invented to hold them.
const DECKS: &str = "offline-decks.json";
const PORTRAITS: &str = "offline-portraits.json";

#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
mod mcp;
pub(super) mod migrate;
mod rules;
mod sets;
#[cfg(any(test, all(feature = "dev-control", not(target_arch = "wasm32"))))]
mod showcase;
pub(super) use sets::even_index;

/// The id of the one room offline play arranges.
///
/// A constant rather than a generated id because there is exactly one table
/// and one player: an id exists here to satisfy a protocol that was written
/// for a lobby with many.
const ROOM: &str = "offline";

/// A deck as the gateway's own store writes one.
///
/// Deliberately the gateway's field names and not a shape of this module's
/// own, so the file is liftable: a player who later makes an account has a
/// document whose deck rows go straight into `POST /decks`, rather than one
/// that has to be translated by something nobody has written yet.
/// `account_id` is carried for the same reason and is always `"offline"`.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
struct StoredDeck {
    id: String,
    #[serde(default)]
    account_id: String,
    name: String,
    cards: Vec<String>,
    #[serde(default)]
    sideboard: Vec<String>,
    /// None, one, or two under the partner rule. A file written before
    /// there could be two names a `commander` string this no longer reads,
    /// so such a deck comes back with an empty command zone rather than
    /// with a name in the wrong shape — the builder says so, and one save
    /// puts it right.
    #[serde(default)]
    commanders: Vec<String>,
    /// What it plays; a file written before there was a choice says nothing,
    /// and the deck is read off its commanders ([`StoredDeck::format`]).
    #[serde(default)]
    format: Option<String>,
    #[serde(default)]
    sleeve: Option<String>,
    #[serde(default)]
    playmat: Option<String>,
    #[serde(default)]
    updated_at: u64,
    /// Derived data can never make a deck unreadable or break its import.
    #[serde(skip)]
    portrait: std::sync::OnceLock<Portrait>,
}

impl StoredDeck {
    fn portrait_key(&self) -> String {
        Portrait::key(
            &self.format(),
            &self.cards,
            &self.sideboard,
            &self.commanders,
        )
    }

    fn portrait(&self) -> &Portrait {
        self.portrait.get_or_init(|| {
            Portrait::of(
                &self.format(),
                &self.cards,
                &self.sideboard,
                &self.commanders,
            )
        })
    }

    /// What it plays: what it says, else the gateway's reading of a deck
    /// that says nothing.
    fn format(&self) -> String {
        let format = match &self.format {
            Some(format) => baylee_cards::formats::canonical_format(format),
            None => baylee_cards::decks::format_of(&self.commanders),
        };
        format.to_string()
    }

    /// The save timestamp for sorting (`Sort::LastSaved`). If `updated_at` was
    /// not yet recorded on disk, a v7 UUID deck id still carries its creation
    /// timestamp, whereas built-in decks (`builtin:*`) stay at `0`.
    fn effective_updated_at(&self) -> u64 {
        if self.updated_at > 0 {
            return self.updated_at;
        }
        if !self.id.starts_with(BUILTIN)
            && let Ok(parsed) = uuid::Uuid::parse_str(&self.id)
            && let Some(ts) = parsed.get_timestamp()
        {
            return ts.to_unix().0;
        }
        0
    }
}

/// The offline deck file.
///
/// Written whole and read row by row, which is the asymmetry [`read_decks`]
/// exists for.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
struct DeckFile {
    #[serde(default)]
    decks: Vec<StoredDeck>,
}

/// Only authored decks. A chat lookup never attempts repair or writes a file.
pub(super) fn chat_decks() -> Vec<super::chat_decks::Item> {
    use super::chat_decks::{Item, Rows, Source};
    let Some(text) = crate::settings::store::read_named(DECKS) else {
        return Vec::new();
    };
    let Ok(file) = serde_json::from_str::<serde_json::Value>(&text) else {
        return Vec::new();
    };
    file.get("decks")
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|row| serde_json::from_value::<StoredDeck>(row.clone()).ok())
        .filter(|d| !d.id.starts_with(BUILTIN))
        .map(|d| {
            let format = d.format();
            let digest = &d.portrait().digest;
            let info = DeckSummary {
                id: d.id.clone(),
                name: d.name.clone(),
                format: format.clone(),
                cards: d.cards.len(),
                sideboard: d.sideboard.len(),
                copies: digest.copies,
                side_copies: digest.side_copies,
                identity: digest.identity.clone(),
                leaders: digest.leaders.clone(),
                signature: digest.signature.clone(),
                updated_at: d.effective_updated_at(),
                ..Default::default()
            };
            Item {
                info,
                source: Source::Device(Rows {
                    name: d.name,
                    format,
                    cards: d.cards,
                    sideboard: d.sideboard,
                    commanders: d.commanders,
                }),
            }
        })
        .collect()
}

/// Every deck in the file that still reads, and no opinion about the rest.
///
/// This is the one document in the client holding work a player *authored*.
/// Settings can be set again and preferences are a screenful of switches,
/// but a deck is an evening, and the derived reader would refuse the whole
/// `Vec<StoredDeck>` over a single row — one retired field, one type that
/// changed shape, and forty decks are gone. `#[serde(default)]` on every
/// field of `StoredDeck` does not help: it fills a field that is *missing*
/// and says nothing about one that is present and wrong. That is exactly the
/// bargain `Keymap` already struck in `client-core` — drop the row you
/// cannot read, keep the ones you can.
///
/// The rescue is the other half. A file that fails even to be JSON is set
/// aside before anything overwrites it, because the moment the decks are
/// really lost is not the bad write — it is the next *good* one.
fn read_decks() -> Vec<StoredDeck> {
    let Some(text) = crate::settings::store::read_named(DECKS) else {
        return Vec::new();
    };
    // Deliberately two steps. The outer shape is a wrapper with one field,
    // so a failure here is the file itself being unreadable rather than any
    // particular deck being wrong — different damage, different answer.
    let Ok(raw) = serde_json::from_str::<serde_json::Value>(&text) else {
        crate::settings::store::set_aside(DECKS);
        return Vec::new();
    };
    let Some(rows) = raw.get("decks").and_then(serde_json::Value::as_array) else {
        return Vec::new();
    };
    let cached = crate::settings::store::read_named(PORTRAITS)
        .and_then(|text| {
            serde_json::from_str::<std::collections::BTreeMap<String, Portrait>>(&text).ok()
        })
        .unwrap_or_default();
    rows.iter()
        .filter_map(|row| serde_json::from_value::<StoredDeck>(row.clone()).ok())
        .inspect(|deck| {
            if let Some(hit) = cached.get(&deck.portrait_key()) {
                let _ = deck.portrait.set(hit.clone());
            }
        })
        .collect()
}

/// A change the disk refused, in the player's language with the system's
/// own reason.
fn not_saved(why: &Refused, lang: Lang) -> LobbyEvent {
    LobbyEvent::Failed(Phrase::SeatNotSaved.fill(lang, &[&why.words(lang)]))
}

/// One chair at the offline table.
#[derive(Clone, Debug)]
struct Chair {
    kind: SeatKind,
    /// Which difficulty an AI chair plays at, by the names
    /// `AIProfile::NAMED` gives them.
    ai: String,
    /// The deck this chair brings, by the id [`Offline::decks`] lists.
    /// `None` beside a [`Chair::set`] until the start draws one of it.
    deck: Option<String>,
    /// The decks the start draws one of (two or more, by id), kept beside
    /// the drawn one while the game runs.
    set: Vec<String>,
    /// True only after a deliberate deck assignment. The initial house
    /// deck is a fallback and a companion can replace it.
    deck_locked: bool,
    ready: bool,
    /// The side this chair plays for, numbered from 1. `None` is a chair on
    /// its own side, which is what a free-for-all is.
    team: Option<u8>,
}

/// A table arranged offline, before it starts.
#[derive(Clone)]
struct Room {
    keyboard: usize,
    places: baylee_protocol::seating::SeatLayout,
    team_names: baylee_protocol::seating::TeamNames,
    /// Decks submitted by paired seats for this room only.
    mcp_decks: std::collections::BTreeMap<usize, StoredDeck>,
    /// Engine format of the running game.
    format: Option<baylee_core::preset::FormatId>,
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    mcp: Option<baylee_client_mcp::seat::Table>,
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    pairing: Option<mcp::Opening>,
    setup: baylee_core::preset::RoomSetup,
    /// What the host holds decks to. It names no list: those are a gateway's,
    /// and a format's own bans are the ones compiled in.
    rules: baylee_cardtext::RulesPick,
    name: String,
    chairs: Vec<Chair>,
    /// Set by the start button. The lobby watches for it through the game
    /// list exactly as it watches an online room fill up, which is why
    /// starting needs no special event.
    playing: bool,
}

impl Room {
    fn ready(&self, at: usize, chair: &Chair) -> bool {
        #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
        if at != self.keyboard && chair.kind == SeatKind::Human {
            return self
                .mcp
                .as_ref()
                .and_then(|table| table.pairing(u8::try_from(at).ok()?))
                .is_some_and(|pair| pair.ready);
        }
        at == self.keyboard || chair.ready
    }

    fn seating(&mut self, command: baylee_protocol::seating::SeatCommand) -> Option<()> {
        use baylee_protocol::seating::{Occupant, Outcome, Seating};
        if self.playing {
            return None;
        }
        let chairs: Vec<_> = self
            .chairs
            .iter()
            .enumerate()
            .map(|(i, c)| {
                if i == self.keyboard {
                    return Occupant::Player;
                }
                #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
                if self
                    .pairing
                    .as_ref()
                    .is_some_and(|p| usize::from(p.seat) == i)
                {
                    return Occupant::Bound;
                }
                if c.kind == SeatKind::Ai {
                    Occupant::House
                } else {
                    Occupant::Bound
                }
            })
            .collect();
        let authority = Seating {
            actor: u8::try_from(self.keyboard).ok()?,
            host: true,
            chairs: &chairs,
        };
        let result = self
            .places
            .apply(authority, command, &mut self.setup.seats)?;
        if result == Outcome::Exchange {
            let (a, b) = (usize::from(command.from), usize::from(command.to));
            let teams = (self.chairs[a].team, self.chairs[b].team);
            self.chairs.swap(a, b);
            self.chairs[a].team = teams.0;
            self.chairs[b].team = teams.1;
            if self.keyboard == a {
                self.keyboard = b;
            } else if self.keyboard == b {
                self.keyboard = a;
            }
        }
        Some(())
    }
}

/// Writes one named document, or says why it could not.
type Keep = fn(&str, &str) -> Result<(), Refused>;

/// Everything offline play holds.
pub(crate) struct Offline {
    /// The LAN party this client hosts or joined. Dropping it leaves it.
    pub(super) lan: Option<super::lan::party::Party>,
    /// Decks the player built here, plus the two the acceptance file carries.
    decks: Vec<StoredDeck>,
    room: Option<Room>,
    /// The preset the start button built, waiting for the shell to install a
    /// host for it.
    ///
    /// Built at the moment of starting rather than when the host asks for it,
    /// because that is when the chairs' decks are known to resolve — a deck
    /// that no longer parses is a refusal the player should read on the room
    /// screen, not a black window after the lobby has already gone away.
    started: Option<GamePreset>,
    /// What writes a change back to the deck file: the client's own store.
    ///
    /// `None` only for a catalogue nobody edits and in tests. A test that
    /// wrote the store would edit the decks of whoever ran it, which is a
    /// thing a test suite may never do; one hands in a store that refuses.
    keep: Option<Keep>,
}

/// Makes the list of every card beside the game, which the first deck that is
/// opened offline would else wait for. A browser starts no thread: there the
/// attempt fails, and that deck waits as it always did.
fn read_cards_ahead() {
    drop(
        std::thread::Builder::new()
            .name("card list".into())
            .spawn(baylee_cards::pool::every_row),
    );
}

impl Offline {
    /// Public starters and card catalogue for Central's gateway-free lobby.
    pub(crate) fn catalogue() -> Self {
        Self {
            decks: builtin_decks(),
            room: None,
            started: None,
            lan: None,
            keep: None,
        }
    }

    /// Reads the deck file and stands the built-in decks beside it.
    ///
    /// Row by row, never all-or-nothing — see [`read_decks`].
    pub(crate) fn load() -> Self {
        read_cards_ahead();
        let mut decks = builtin_decks();
        decks.extend(read_decks());
        Self {
            decks,
            room: None,
            started: None,
            lan: None,
            keep: Some(crate::settings::store::keep_named),
        }
    }

    /// The preset the start button built, taken once.
    pub(crate) fn take_started(&mut self) -> Option<GamePreset> {
        self.started.take()
    }

    /// The validated room survives handing the preset to its worker. The
    /// one-click duel skips `ListGames`, so read the room itself in both flows.
    /// Only this private presentation copy gives AI chairs a player label.
    pub(crate) fn playing_summary(&self, lang: Lang) -> Option<GameSummary> {
        let room = self.room.as_ref().filter(|room| room.playing)?;
        let mut game = self.summary(room, lang);
        for (at, chair) in game.seats.iter_mut().enumerate() {
            if let Some(ai) = &chair.ai {
                chair.player = Some(ai_seat_name(profile(ai), lang, at, room.keyboard));
            }
        }
        Some(game)
    }

    /// Breaks the table up: no room, and nothing waiting to start.
    ///
    /// Offline a table lives exactly as long as the host in this process
    /// does, so the game ending *is* the table ending — and nothing was
    /// saying so. A room left standing goes on answering `ListGames` with a
    /// row that is `yours` and `"playing"`, which is precisely what
    /// `Lobby::reclaim_a_seat` exists to notice: it asked for the ticket to
    /// that chair, offline refused in words, and a player who had done
    /// nothing wrong came back from a duel to a red line in the corner and a
    /// table still listed as running.
    ///
    /// `started` goes with the room rather than being left to be taken later:
    /// a preset for a table that no longer exists is a duel nobody asked for.
    pub(crate) fn close_table(&mut self) {
        if let Some(party) = self.lan.as_mut() {
            party.stood_up();
        }
        self.room = None;
        self.started = None;
    }

    /// Writes back the decks that are this player's own.
    ///
    /// The built-ins are filtered out rather than written: they come from the
    /// acceptance file, they would be re-added on the next start, and a copy
    /// in the store would quietly stop tracking the file it was copied from.
    ///
    /// # Errors
    ///
    /// What the disk said when it refused them: a full one, a folder that may
    /// not be written. The file then holds what it held before.
    fn save(&self) -> Result<(), Refused> {
        let Some(keep) = self.keep else {
            return Ok(());
        };
        let file = DeckFile {
            decks: self
                .decks
                .iter()
                .filter(|d| !d.id.starts_with(BUILTIN))
                .cloned()
                .collect(),
        };
        let text = serde_json::to_string_pretty(&file).map_err(|e| Refused::Said(e.to_string()))?;
        keep(DECKS, &text)?;
        // The portraits are read off the decks again where they are missing,
        // so a disk that refuses these loses nothing.
        let portraits: std::collections::BTreeMap<_, _> = file
            .decks
            .iter()
            .map(|deck| (deck.portrait_key(), deck.portrait()))
            .collect();
        if let Ok(text) = serde_json::to_string(&portraits) {
            let _ = keep(PORTRAITS, &text);
        }
        Ok(())
    }

    /// Answers one request, the way the gateway would have.
    ///
    /// The language is the player-facing half of an answer: this performer is
    /// both sides of the table, so the chair it calls "you" is named in the
    /// words the lobby is speaking. A gateway needs none, because its rows are
    /// account names.
    #[allow(clippy::too_many_lines)] // one arm per request, as `http::build`
    pub(crate) fn perform(&mut self, request: LobbyRequest, lang: Lang) -> LobbyEvent {
        if let Some(event) = self.at_the_party(&request, lang) {
            return event;
        }
        match request {
            LobbyRequest::Library(request) => self.library(request, lang),
            LobbyRequest::ListDecks => {
                let artists = super::thumbnails::cached_artists();
                LobbyEvent::Decks(
                self.decks
                    .iter()
                    .filter(|d| {
                        !d.id.starts_with(BUILTIN)
                            || !self.decks.iter().any(|u| {
                                !u.id.starts_with(BUILTIN) && u.name.eq_ignore_ascii_case(&d.name)
                            })
                    })
                    .map(|d| {
                        let portrait = d.portrait();
                        let mut digest = portrait.digest.clone();
                        credit_cached_artists(&mut digest, &artists);
                        DeckSummary {
                            legality: portrait.legality.clone(),
                            style: Some(portrait.style),
                            id: d.id.clone(),
                            name: d.name.clone(),
                            format: d.format(),
                            cards: d.cards.len(),
                            sideboard: d.sideboard.len(),
                            copies: digest.copies,
                            side_copies: digest.side_copies,
                            identity: digest.identity,
                            commanders: d.commanders.clone(),
                            leaders: digest.leaders,
                            signature: digest.signature,
                            unplayable: digest.unplayable,
                            missing: digest.missing,
                            updated_at: d.effective_updated_at(),
                            // Nothing is blocked where no gateway is asked.
                            blocked: Vec::new(),
                        }
                    })
                    .collect(),
            )
            }
            LobbyRequest::LoadPool => LobbyEvent::Pool {
                cards: baylee_cards::pool::every_row().iter().map(client_core::deckbuilder::PoolCard::from_registry).collect(),
                // No catalog, so no rules text and no translated names. The
                // builder draws every card as textless and says so once,
                // which is the same thing it does against a gateway that has
                // no `DATABASE_URL`.
                has_text: false,
                keeps_waiting: true,
            },
            LobbyRequest::LoadPrintings { card } => LobbyEvent::Printings {
                card,
                printings: reference_printing(card).into_iter().collect(),
                from_catalog: false,
            },
            LobbyRequest::LoadDeck { deck_id } => self.deck(&deck_id).map_or_else(
                || LobbyEvent::Failed("no such deck".to_string()),
                |d| LobbyEvent::DeckLoaded {
                    id: d.id.clone(),
                    name: d.name.clone(),
                    cards: d.cards.clone(),
                    sideboard: d.sideboard.clone(),
                    commanders: d.commanders.clone(),
                    format: d.format(),
                },
            ),
            LobbyRequest::SaveDeck {
                deck_id,
                name,
                cards,
                sideboard,
                commanders,
                format,
            } => self.save_deck(deck_id, name, cards, sideboard, commanders, format, lang),
            LobbyRequest::DeleteDeck { deck_id } => {
                let before = self.decks.clone();
                self.decks.retain(|d| d.id != deck_id);
                if let Err(why) = self.save() {
                    self.decks = before;
                    return not_saved(&why, lang);
                }
                self.forget_deck(&deck_id);
                LobbyEvent::DeckDeleted
            }
            LobbyRequest::ListGames(_) => LobbyEvent::Games(GameListing::of(
                self.room
                    .as_ref()
                    .map(|room| self.summary(room, lang))
                    .into_iter()
                    .collect(),
            )),
            // An offline engine cannot survive this process. Only the online
            // sign-in flow asks, but the performer still answers exhaustively.
            LobbyRequest::ListSeats => {
                LobbyEvent::Seats(client_core::lobby::resume::Listing::default())
            }
            // Lists are a gateway's: offline a deck is held to its format's
            // shape, and the builder says what it could not ask.
            LobbyRequest::ListBanlists => LobbyEvent::Banlists(Vec::new()),
            LobbyRequest::LoadRoomList { .. } => LobbyEvent::RoomList(None),
            LobbyRequest::LoadBanlist { .. }
            | LobbyRequest::CopyBanlist { .. }
            | LobbyRequest::SaveBanlist { .. }
            | LobbyRequest::DeleteBanlist { .. }
            | LobbyRequest::ChooseRoomList { .. } => {
                LobbyEvent::Failed(Phrase::ListNeedsGateway.text(lang).to_string())
            }
            LobbyRequest::ChooseRoomRules { rules, .. } => self.rule(rules, lang),
            LobbyRequest::CreateGame {
                deck_id,
                mode,
                chairs,
                name,
                ai,
                ..
            } => {
                let seated = self.open_room(&deck_id, chairs, name);
                // Play's difficulty caret: the house chair plays at it, as
                // the gateway's does for `mode: "ai"`.
                if let Some(ai) = ai.filter(|a| baylee_core::preset::AIProfile::named(a).is_some())
                    && let Some(room) = self.room.as_mut()
                    && let Some(chair) = room.chairs.get_mut(1)
                {
                    chair.ai = ai;
                }
                // `mode: "ai"` is the one-tap duel, and online it means the
                // table is arranged *and* the engine ordered before the
                // answer comes back — the seat handed over is usable at once,
                // and the lobby takes it straight to the table. Answering it
                // with a seat and no game behind it is a button that fails
                // every time it is pressed: the shell takes the handover,
                // finds nothing to install and drops the player back.
                if mode == GameMode::Ai {
                    self.match_house(&deck_id);
                    match self.start(lang) {
                        LobbyEvent::Moved => seated,
                        refusal => refusal,
                    }
                } else {
                    seated
                }
            }
            LobbyRequest::ConfigureRoom { update, .. } => self.configure_room(update),
            LobbyRequest::McpOffer { .. } => LobbyEvent::Failed(Phrase::PlaceChanged.text(lang).into()),
            LobbyRequest::Seating { game_id, command } => {
                if game_id == ROOM
                    && self.room.as_mut().and_then(|r| r.seating(command)).is_some()
                {
                    LobbyEvent::Moved
                } else {
                    LobbyEvent::Failed(Phrase::PlaceChanged.text(lang).into())
                }
            }
            LobbyRequest::RenameTeam { game_id, command } => {
                if game_id == ROOM
                    && let Some(room) = self.room.as_mut().filter(|r| !r.playing)
                    && room.team_names.rename(&command, room.chairs.iter().filter_map(|s| s.team)).is_ok()
                {
                    LobbyEvent::Moved
                } else {
                    LobbyEvent::Failed(Phrase::PlaceChanged.text(lang).into())
                }
            }
            LobbyRequest::SetSeat {
                seat,
                kind,
                ai,
                deck_id,
                team,
                ..
            } => self.set_seat(seat, kind, ai, deck_id, team),
            LobbyRequest::SetChairDecks { seat, decks, .. } => self.set_chair_decks(seat, decks),
            LobbyRequest::LoadChairDecks { .. } => LobbyEvent::ChairDecks(
                client_core::lobby::Reading::Table(self.table_decks()),
            ),
            LobbyRequest::SetReady { ready, .. } => {
                if let Some(room) = self.room.as_mut()
                    && let Some(chair) = room.chairs.get_mut(room.keyboard)
                {
                    chair.ready = ready;
                }
                LobbyEvent::Moved
            }
            LobbyRequest::StartGame { .. } => self.start(lang),
            LobbyRequest::LeaveGame { .. } => {
                self.close_table();
                LobbyEvent::Left
            }
            // The half that needs other people. Refused in words rather than
            // ignored: a button that answers nothing is indistinguishable
            // from a client that has stopped working.
            LobbyRequest::Register { .. }
            | LobbyRequest::LogIn { .. }
            | LobbyRequest::ChangePassword { .. }
            | LobbyRequest::PlayAsGuest { .. }
            | LobbyRequest::LogOut { .. }
            | LobbyRequest::Depart { .. }
            | LobbyRequest::DeleteAccount { .. }
            | LobbyRequest::JoinGame { .. }
            | LobbyRequest::HandOver { .. }
            | LobbyRequest::RemovePlayer { .. }
            // Nothing here can be handed back: the table lives in this
            // process, so a client that restarts has lost the game itself and
            // not merely the ticket to it.
            | LobbyRequest::TakeSeat { .. }
            | LobbyRequest::Rematch { .. }
            | LobbyRequest::HostedProfiles
            | LobbyRequest::OrderHosted { .. }
            | LobbyRequest::CancelHosted { .. } => {
                LobbyEvent::Failed("offline play has no gateway to ask".to_string())
            }
        }
    }

    /// One stored deck by id.
    /// A deck as a LAN party's host gets it, unless it is past what one takes.
    pub(super) fn sent_deck(&self, id: &str) -> Option<baylee_party_client::room::SentDeck> {
        let deck = self.deck(id)?;
        let sent = baylee_party_client::room::SentDeck {
            name: deck.name.clone(),
            format: deck.format(),
            cards: deck.cards.clone(),
            sideboard: deck.sideboard.clone(),
            commanders: deck.commanders.clone(),
        };
        sent.measured().is_ok().then_some(sent)
    }

    fn deck(&self, id: &str) -> Option<&StoredDeck> {
        self.decks.iter().find(|d| d.id == id)
    }

    /// Creates or overwrites one deck. One the disk refused is not kept in
    /// memory either: the list would show a deck that is gone at the next
    /// start.
    #[allow(clippy::too_many_arguments)] // the fields of `LobbyRequest::SaveDeck`
    fn save_deck(
        &mut self,
        deck_id: Option<String>,
        name: String,
        cards: Vec<String>,
        sideboard: Vec<String>,
        commanders: Vec<String>,
        format: Option<String>,
        lang: Lang,
    ) -> LobbyEvent {
        // An edit of a built-in becomes a deck of the player's own. The file
        // it came from is read every launch, so writing over it would be a
        // change that lasts until the next start and then silently is not
        // there — which is worse than plainly making a copy.
        let existing = deck_id.filter(|id| !id.starts_with(BUILTIN));
        let fresh = existing.is_none();
        let now_id = uuid::Uuid::now_v7();
        let now_secs = now_id.get_timestamp().map_or(1, |ts| ts.to_unix().0);
        let id = existing.unwrap_or_else(|| now_id.to_string());
        let deck = StoredDeck {
            id: id.clone(),
            account_id: "offline".to_string(),
            name,
            cards,
            sideboard,
            commanders,
            format,
            sleeve: None,
            playmat: None,
            updated_at: now_secs,
            portrait: std::sync::OnceLock::new(),
        };
        deck.portrait();
        let before = self.decks.clone();
        match self.decks.iter_mut().find(|d| d.id == id) {
            Some(slot) => *slot = deck,
            None => self.decks.push(deck),
        }
        if let Err(why) = self.save() {
            self.decks = before;
            return not_saved(&why, lang);
        }
        LobbyEvent::DeckSaved {
            // The same shape the gateway answers with: an id for a new deck,
            // nothing for an edit, because the editor already has one.
            deck_id: fresh.then_some(id),
        }
    }

    /// A distinct name for a duplicated deck, matching how the online builder
    /// names copies (`Phrase::ListCopyName`), so copying a built-in deck never
    /// shadows and hides the original.
    fn copy_name(&self, original: &str, lang: Lang) -> String {
        let base = Phrase::ListCopyName.fill(lang, &[original]);
        if !self
            .decks
            .iter()
            .any(|d| d.name.eq_ignore_ascii_case(&base))
        {
            return base;
        }
        for n in 2usize.. {
            let candidate = format!("{base} ({n})");
            if !self
                .decks
                .iter()
                .any(|d| d.name.eq_ignore_ascii_case(&candidate))
            {
                return candidate;
            }
        }
        base
    }

    fn library(&mut self, request: client_core::lobby::library::Request, lang: Lang) -> LobbyEvent {
        use client_core::lobby::library::{HouseDeck, Reply, Request, Snapshot};
        let reply = match request {
            Request::House => {
                let artists = super::thumbnails::cached_artists();
                Reply::House(
                    self.decks
                        .iter()
                        .filter(|d| d.id.starts_with(BUILTIN))
                        .map(|d| {
                            let mut digest = d.portrait().digest.clone();
                            credit_cached_artists(&mut digest, &artists);
                            HouseDeck {
                                id: d.id.clone(),
                                name: d.name.clone(),
                                format: d.format(),
                                description: String::new(),
                                kind: "house".into(),
                                version: 1,
                                cards: d.cards.len(),
                                sideboard: d.sideboard.len(),
                                commanders: d.commanders.clone(),
                                copies: digest.copies,
                                identity: digest.identity,
                                leaders: digest.leaders,
                                signature: digest.signature,
                                unplayable: digest.unplayable,
                                blocked: Vec::new(),
                            }
                        })
                        .collect(),
                )
            }
            Request::Version(id, 1) if id.starts_with(BUILTIN) => self.deck(&id).map_or_else(
                || Reply::Failed(Phrase::LibraryReadFailed.text(lang).into()),
                |d| {
                    Reply::Version(
                        id.clone(),
                        Snapshot {
                            version: 1,
                            cards: d.cards.clone(),
                            sideboard: d.sideboard.clone(),
                            commanders: d.commanders.clone(),
                        },
                    )
                },
            ),
            Request::Copy(id) => {
                if let Some(d) = self.deck(&id).cloned() {
                    let name = self.copy_name(&d.name, lang);
                    let saved = self.save_deck(
                        None,
                        name,
                        d.cards,
                        d.sideboard,
                        d.commanders,
                        d.format,
                        lang,
                    );
                    match saved {
                        LobbyEvent::DeckSaved { deck_id: Some(id) } => Reply::Copied(id),
                        LobbyEvent::Failed(why) => Reply::Failed(why),
                        _ => Reply::Failed(Phrase::LibraryReadFailed.text(lang).into()),
                    }
                } else {
                    Reply::Failed(Phrase::LibraryReadFailed.text(lang).into())
                }
            }
            _ => Reply::Failed(Phrase::HistoryAccountHint.text(lang).into()),
        };
        LobbyEvent::Library(reply)
    }

    /// A one-tap duel has no setup screen. Prefer a different built-in
    /// deck of the same format, falling back to a mirror match.
    fn match_house(&mut self, deck_id: &str) {
        let Some(player) = self.deck(deck_id) else {
            return;
        };
        let format = player.format();
        let house = self
            .decks
            .iter()
            .find(|deck| {
                deck.id.starts_with(BUILTIN)
                    && deck.id != deck_id
                    && deck.format() == format
                    && deck.commanders.is_empty() == player.commanders.is_empty()
            })
            .unwrap_or(player)
            .id
            .clone();
        if let Some(room) = &mut self.room {
            room.setup.starting_life = if format == "commander" { 40 } else { 20 };
            for chair in room.chairs.iter_mut().skip(1) {
                chair.fix(house.clone());
            }
        }
    }

    /// Opens the offline room and sits the player in chair zero.
    fn open_room(&mut self, deck_id: &str, chairs: usize, name: String) -> LobbyEvent {
        let chairs = chairs.clamp(MIN_CHAIRS, MAX_CHAIRS);
        // Every other chair starts as an AI at the middle difficulty with a
        // deck already in it, because a room that opens with nothing in any
        // chair is a room whose start button is dead for reasons a player has
        // to go and discover. They are all changeable.
        let mut seats = Vec::with_capacity(chairs);
        seats.push(Chair {
            kind: SeatKind::Human,
            ai: String::new(),
            deck: (!deck_id.is_empty()).then(|| deck_id.to_string()),
            set: Vec::new(),
            deck_locked: !deck_id.is_empty(),
            ready: false,
            team: None,
        });
        for at in 1..chairs {
            seats.push(Chair {
                kind: SeatKind::Ai,
                ai: "steady".to_string(),
                deck: self.own_deck(at),
                set: Vec::new(),
                deck_locked: false,
                ready: true,
                team: None,
            });
        }
        self.room = Some(Room {
            keyboard: 0,
            places: baylee_protocol::seating::SeatLayout::default(),
            team_names: baylee_protocol::seating::TeamNames::default(),
            mcp_decks: std::collections::BTreeMap::new(),
            format: None,
            #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
            mcp: None,
            #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
            pairing: None,
            setup: baylee_core::preset::RoomSetup::default(),
            rules: baylee_cardtext::RulesPick::default(),
            name,
            chairs: seats,
            playing: false,
        });
        LobbyEvent::Seated(SeatHandover {
            game_id: ROOM.to_string(),
            seat: 0,
            seat_token: String::new(),
            local: true,
        })
    }

    /// Arranges one chair.
    fn set_seat(
        &mut self,
        seat: u32,
        kind: Option<SeatKind>,
        ai: Option<String>,
        deck_id: Option<String>,
        team: Option<u8>,
    ) -> LobbyEvent {
        let Some(room) = self.room.as_mut() else {
            return LobbyEvent::Failed("no table is open".to_string());
        };
        let Some(chair) = room.chairs.get_mut(seat as usize) else {
            return LobbyEvent::Failed("no such chair".to_string());
        };
        if room.setup.modes.same_deck && deck_id.is_some() && seat as usize != room.keyboard {
            return LobbyEvent::Failed("the table plays the host's deck".into());
        }
        if room.setup.game_type.is_some() && team.is_some_and(|t| t != 0) {
            return LobbyEvent::Failed("this game type requires individual seats".into());
        }
        // The local keyboard follows its player. Only the pairing workflow can
        // assign an opponent to an external controller with its own readiness.
        if let Some(kind) = kind {
            let house = seat as usize != room.keyboard;
            if (kind == SeatKind::Ai) != house {
                return LobbyEvent::Failed(
                    "the keyboard controls your chair and an external chair needs pairing".into(),
                );
            }
            #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
            if house && chair.kind == SeatKind::Human {
                let seat = u8::try_from(seat).expect("a room seat fits in a byte");
                if room.pairing.as_ref().is_some_and(|job| job.seat == seat) {
                    room.pairing = None;
                }
                if let Some(table) = &room.mcp {
                    table.revoke(seat);
                }
                chair.kind = SeatKind::Ai;
                chair.ready = true;
                room.mcp_decks.remove(&usize::from(seat));
            }
        }
        let changed = ai.as_ref().is_some_and(|a| *a != chair.ai)
            || deck_id.as_ref().is_some_and(|d| {
                !chair.deck_locked || !chair.set.is_empty() || chair.deck.as_ref() != Some(d)
            })
            || team.is_some_and(|t| chair.team != (t != 0).then_some(t));
        if let Some(ai) = ai {
            chair.ai = ai;
        }
        if let Some(deck) = deck_id {
            chair.fix(deck);
            room.mcp_decks.remove(&(seat as usize));
        }
        // Zero means "off a side", which is how the gateway spells it too, so
        // that "leave it alone" stays the absent field it is everywhere else.
        if let Some(team) = team
            && chair.team != (team != 0).then_some(team)
        {
            chair.team = (team != 0).then_some(team);
            room.team_names
                .membership_changed(room.chairs.iter().filter_map(|s| s.team));
        }
        if changed {
            room.chairs[room.keyboard].ready = false;
            room.places.changed();
        }
        LobbyEvent::Moved
    }

    fn configure_room(&mut self, update: baylee_core::preset::RoomUpdate) -> LobbyEvent {
        if let Err(why) = update.setup.validate_for_host(update.chairs) {
            return LobbyEvent::Failed(why);
        }
        let Some(room) = self.room.as_mut() else {
            return LobbyEvent::Failed("no table is open".into());
        };
        if room.playing {
            return LobbyEvent::Failed("game already started".into());
        }
        if update.setup.game_type.is_some()
            && room
                .chairs
                .iter()
                .take(update.chairs)
                .any(|s| s.team.is_some())
        {
            return LobbyEvent::Failed("this game type requires individual seats".into());
        }
        if update.chairs <= room.keyboard {
            return LobbyEvent::Failed("someone is sitting there".into());
        }
        let empty = baylee_cards::decks::LoadedDeck {
            name: String::new(),
            main: vec![],
            sideboard: vec![],
            commanders: vec![],
        };
        let refs = vec![&empty; update.chairs];
        let mut probe = baylee_cards::decks::preset_for_all(0, &refs);
        if let Err(why) = baylee_cards::decks::apply_room_setup(&mut probe, &update.setup) {
            return LobbyEvent::Failed(why);
        }
        let changed = room.setup != update.setup || room.chairs.len() != update.chairs;
        #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
        if room
            .pairing
            .as_ref()
            .is_some_and(|job| usize::from(job.seat) >= update.chairs)
        {
            room.pairing = None;
        }
        #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
        if let Some(table) = &room.mcp {
            for at in update.chairs..room.chairs.len() {
                table.revoke(u8::try_from(at).expect("a room seat fits in a byte"));
            }
        }
        let previous_chairs = room.chairs.len();
        room.chairs.truncate(update.chairs);
        room.mcp_decks.retain(|seat, _| *seat < update.chairs);
        while room.chairs.len() < update.chairs {
            room.chairs.push(Chair {
                kind: SeatKind::Ai,
                ai: "steady".into(),
                deck: self.decks.first().map(|d| d.id.clone()),
                set: Vec::new(),
                deck_locked: false,
                ready: true,
                team: None,
            });
        }
        room.team_names.configure(
            previous_chairs,
            room.setup.two_headed_giant,
            update.setup.two_headed_giant,
            room.chairs.iter_mut().map(|chair| &mut chair.team),
        );
        room.name = update.name;
        room.setup = update.setup;
        if changed {
            room.chairs[room.keyboard].ready = false;
            room.places.changed();
            room.places.locked &= u8::MAX >> (8 - update.chairs.min(8));
        }
        LobbyEvent::Moved
    }

    /// Builds the preset and marks the room playing.
    fn start(&mut self, lang: Lang) -> LobbyEvent {
        let Some(room) = self.room.as_ref() else {
            return LobbyEvent::Failed("no table is open".to_string());
        };
        if room.places.offers.iter().any(|o| o.setup) {
            return LobbyEvent::Failed(Phrase::RoomResolveSeats.text(lang).into());
        }
        if let Some(at) = self.turned_away(room) {
            let deck = self.deck_line(room, at, &room.chairs[at]);
            return LobbyEvent::Failed(format!(
                "{deck}: {} {}",
                Phrase::RulesStrictHelp.text(lang),
                Phrase::RulesRefusedAdvice.text(lang)
            ));
        }
        // Drawn here and kept only with the start itself: a start refused
        // below leaves the sets as they were.
        let drawn: Vec<Option<String>> = if room.setup.modes.same_deck {
            vec![None; room.chairs.len()]
        } else {
            room.chairs.iter().map(Chair::draw).collect()
        };
        let mut loaded = Vec::with_capacity(room.chairs.len());
        for (at, chair) in room.chairs.iter().enumerate() {
            if at != room.keyboard && chair.kind == SeatKind::Human && !room.ready(at, chair) {
                return LobbyEvent::Failed(Phrase::RoomMcpNotReady.text(lang).into());
            }
            let deck = match &drawn[at] {
                Some(id) => self.deck(id),
                None => self.chair_deck(room, at, chair),
            };
            let Some(deck) = deck else {
                return LobbyEvent::Failed("a chair has no deck".to_string());
            };
            match baylee_cards::decks::read_lines(
                &deck.name,
                &deck.cards,
                &deck.sideboard,
                &deck.commanders,
            ) {
                Ok(read) => {
                    let missing = read.unplayable();
                    if !missing.is_empty() {
                        let why = super::http::cannot_be_played(lang, missing);
                        return LobbyEvent::Failed(format!("{}: {why}", deck.name));
                    }
                    loaded.push(read);
                }
                Err(why) => return LobbyEvent::Failed(format!("{}: {why}", deck.name)),
            }
        }
        let chairs: Vec<local_table::Seated<'_>> = loaded
            .iter()
            .zip(&room.chairs)
            .map(|(deck, chair)| local_table::Seated {
                deck,
                controller: match chair.kind {
                    SeatKind::Human => SeatController::Open,
                    SeatKind::Ai => SeatController::Ai(profile(&chair.ai)),
                },
                team: chair.team,
            })
            .collect();
        let setup = &room.setup;
        #[cfg(feature = "dev-control")]
        let mut fixture;
        #[cfg(feature = "dev-control")]
        let setup = if let Ok(kind) = std::env::var("BAYLEE_DEV_GAME_TYPE") {
            fixture = setup.clone();
            fixture.game_type = Some(serde_json::from_str(&kind).expect("BAYLEE_DEV_GAME_TYPE"));
            fixture.loop_policy = None;
            &fixture
        } else {
            setup
        };
        let preset = match local_table::new_game(crate::host::fresh_seed(), &chairs, setup) {
            Ok(preset) => preset,
            Err(why) => return LobbyEvent::Failed(why),
        };
        if let Some(room) = self.room.as_mut() {
            for (chair, drawn) in room.chairs.iter_mut().zip(drawn) {
                if drawn.is_some() {
                    chair.deck = drawn;
                }
            }
            room.playing = true;
            room.format = Some(preset.format);
        }
        self.started = Some(preset);
        LobbyEvent::Moved
    }

    fn chair_deck<'a>(
        &'a self,
        room: &'a Room,
        at: usize,
        chair: &Chair,
    ) -> Option<&'a StoredDeck> {
        if room.setup.modes.same_deck {
            return self.deck(room.chairs.get(room.keyboard)?.deck.as_deref()?);
        }
        room.mcp_decks
            .get(&at)
            .or_else(|| chair.deck.as_ref().and_then(|id| self.deck(id)))
    }

    /// What the table's format finds wrong with the decks of the chair at `at`.
    fn deck_warning(&self, room: &Room, at: usize) -> Option<baylee_cardtext::DeckWarning> {
        let decks: Vec<Vec<_>> = room
            .chairs
            .iter()
            .enumerate()
            .map(|(at, chair)| {
                self.possible_decks(room, at, chair)
                    .into_iter()
                    .map(|deck| (deck, deck.format()))
                    .collect()
            })
            .collect();
        let chairs: Vec<_> = decks
            .iter()
            .zip(&room.chairs)
            .map(|(decks, chair)| local_table::Chair {
                decks: decks
                    .iter()
                    .map(|(deck, format)| local_table::Rows {
                        format,
                        cards: &deck.cards,
                        sideboard: &deck.sideboard,
                        commanders: &deck.commanders,
                    })
                    .collect(),
                team: chair.team,
            })
            .collect();
        local_table::deck_warning(&room.setup, &room.rules, &chairs, Some(room.keyboard), at)
    }

    /// The room as the game list describes it.
    fn summary(&self, room: &Room, lang: Lang) -> GameSummary {
        GameSummary {
            shared_deck: room
                .setup
                .modes
                .same_deck
                .then(|| {
                    let deck = self.chair_deck(room, room.keyboard, &room.chairs[room.keyboard])?;
                    Some(baylee_core::deckrow::SharedDeck::from_rows(
                        &deck.cards,
                        &deck.sideboard,
                        &deck.commanders,
                    ))
                })
                .flatten(),
            places: (!room.playing).then(|| room.places.clone()),
            team_names: Some(room.team_names.clone()),
            local_team_names: None,
            rules: client_core::lobby::TableRules {
                format: None,
                list: None,
                terms: Some(client_core::lobby::tablerules::terms_of(
                    &room.rules,
                    &[],
                    None,
                )),
            },
            id: ROOM.to_string(),
            name: room.name.clone(),
            host: Some(Phrase::You.text(lang).to_string()),
            host_guest: false,
            yours: true,
            state: if room.playing { "playing" } else { "waiting" }.to_string(),
            locked: false,
            startable: (!room.setup.two_headed_giant
                || baylee_core::preset::two_headed_giant_teams(room.chairs.iter().map(|c| c.team)))
                && room.chairs.iter().enumerate().all(|(at, c)| {
                    room.ready(at, c) && !self.possible_decks(room, at, c).is_empty()
                })
                && self.turned_away(room).is_none(),
            rematch: false,
            setup: room.setup.clone(),
            clock: None,
            running_secs: None,
            spectators_allowed: false,
            spectators: 0,
            removed: None,
            seats: room
                .chairs
                .iter()
                .enumerate()
                .map(|(at, chair)| GameSeat {
                    seat: at as u32,
                    guest: false,
                    removable: false,
                    off_list: room.rules.strict
                        && self
                            .deck_warning(room, at)
                            .is_some_and(|warning| !warning.problems.is_empty()),
                    deck_warning: self.deck_warning(room, at),
                    kind: chair.kind,
                    ai: (chair.kind == SeatKind::Ai).then(|| chair.ai.clone()),
                    // `taken` means a human owns the chair. Marking AI
                    // chairs occupied hides the host's difficulty controls.
                    taken: chair.kind == SeatKind::Human,
                    player: (chair.kind == SeatKind::Human).then(|| {
                        let label = player_name(at, room.keyboard, lang);
                        #[cfg(not(any(
                            target_arch = "wasm32",
                            target_os = "android",
                            target_os = "ios"
                        )))]
                        if let Some(profile) =
                            room.mcp.as_ref().and_then(|table| table.profile(at as u8))
                        {
                            return profile.display(&label);
                        }
                        label
                    }),
                    you: at == room.keyboard,
                    host: at == room.keyboard,
                    delegated_by: None,
                    mcp_offer: None,
                    mcp_deck_locked: room.setup.modes.same_deck || chair.deck_locked,
                    hosted: None,
                    deck: self.deck_line(room, at, chair),
                    format: self.deck_format(room, at, chair),
                    ready: room.ready(at, chair)
                        && !self.possible_decks(room, at, chair).is_empty(),
                    team: chair.team,
                })
                .collect(),
        }
    }
}

/// The id prefix the acceptance file's decks are listed under.
const BUILTIN: &str = "builtin:";

/// The decks that are there before the player has built one.
///
/// The acceptance file is the only deck data every build carries — it is
/// embedded for the browser — so offline play opens with two real decks
/// rather than an empty list and a builder the player has to visit first.
///
/// A `dev-control` client given `BAYLEE_DEV_DECKS` lists the showcase decks
/// it names instead, in its order ([`showcase`]): the decks a published
/// picture is dealt from.
fn builtin_decks() -> Vec<StoredDeck> {
    #[cfg(all(feature = "dev-control", not(target_arch = "wasm32")))]
    if let Ok(spec) = std::env::var(showcase::VARIABLE) {
        // Loud, like the dev boards: a picture dealt from decks nobody named
        // would be published as if it were the one asked for.
        return showcase::named(&spec)
            .unwrap_or_else(|why| panic!("{}: {why}", showcase::VARIABLE));
    }
    let text = crate::host::acceptance_text();
    baylee_cards::decks::acceptance_names(&text)
        .into_iter()
        .filter_map(|name| {
            let deck = baylee_cards::decks::load_acceptance(&text, &name).ok()?;
            Some(builtin(&name, &deck))
        })
        .collect()
}

/// A built-in deck as the player's own decks are kept, listed as
/// `builtin:<key>`.
///
/// Round-tripped through rows rather than kept as a `LoadedDeck`, so a
/// built-in is the same kind of thing as a deck the player built: it lists,
/// it loads into the builder, and saving it makes a copy of the player's own.
fn builtin(key: &str, deck: &baylee_cards::decks::LoadedDeck) -> StoredDeck {
    let mut main_cards = deck.commanders.clone();
    main_cards.extend_from_slice(&deck.main);
    StoredDeck {
        id: format!("{BUILTIN}{key}"),
        account_id: "offline".to_string(),
        name: deck.name.clone(),
        cards: rows_of(&main_cards),
        sideboard: rows_of(&deck.sideboard),
        commanders: deck
            .commanders
            .iter()
            .filter_map(|c| baylee_cards::by_index(c.index))
            .map(|def| def.name().to_string())
            .collect(),
        format: None,
        sleeve: None,
        playmat: None,
        updated_at: 0,
        portrait: std::sync::OnceLock::new(),
    }
}

/// A card list as the `"N Card Name"` rows a deck is stored as.
///
/// The loaded lists hold one entry per copy, which is what the engine wants
/// and not what a deck file says, so the copies are counted back up. Order is
/// first appearance, so a deck reads the way it was written.
///
/// A copy printed otherwise than the registry's reference printing keeps its
/// printing (`scryfall=`, language, finish) and its deck choices, so two
/// printings of one card are two rows: a deck that pinned its printings
/// (the showcase decks) is drawn in them, not in the registry's.
fn rows_of(cards: &[baylee_cards::decks::DeckCard]) -> Vec<String> {
    let mut rows: Vec<(&baylee_cards::decks::DeckCard, u32)> = Vec::new();
    for card in cards {
        match rows.iter_mut().find(|(seen, _)| {
            seen.index == card.index && seen.print == card.print && seen.choices == card.choices
        }) {
            Some((_, count)) => *count += 1,
            None => rows.push((card, 1)),
        }
    }
    rows.into_iter()
        .filter_map(|(card, count)| {
            let def = baylee_cards::by_index(card.index)?;
            let reference = baylee_cards::decks::reference_print(card.index);
            let print = baylee_core::deckrow::PrintChoice {
                scryfall_id: (card.print.scryfall_id != reference.scryfall_id)
                    .then(|| card.print.scryfall_id.to_string()),
                lang: (card.print.lang != reference.lang).then(|| card.print.lang.clone()),
                finish: (card.print.finish != reference.finish).then_some(card.print.finish),
                choices: card.choices,
                ..Default::default()
            };
            let row = baylee_core::deckrow::Row {
                count,
                name: def.name().to_string(),
                print,
                note: None,
            };
            Some(row.to_string())
        })
        .collect()
}

/// The one printing offline can name: the one codegen referenced.
///
/// A picker with a single entry is the honest answer here — the printing
/// history lives in the catalog, and offline there is no catalog. It is
/// offered rather than refused so the picker opens and shows the player what
/// their card will be drawn as.
fn reference_printing(card: u32) -> Option<client_core::deckbuilder::Printing> {
    let def = baylee_cards::known(baylee_core::ids::CardIndex::new(card))?;
    let rarity = baylee_cards::sides::rarity(def.index).map_or_default(|r| r.word().to_string());
    Some(client_core::deckbuilder::Printing {
        scryfall_id: def.scryfall_id.to_string(),
        oracle_id: def.oracle_id.to_string(),
        rarity,
        layout: if baylee_cards::pool::row_of(def.index).is_some_and(|c| c.has_back_image) {
            "transform".to_string()
        } else {
            String::new()
        },
        lang: "en".to_string(),
        ..Default::default()
    })
}

/// Fills the credits this device has already looked up on a digest's `leaders`
/// and `signature`. A credit belongs to one printing, so it is read by that
/// printing's Scryfall id and never by the card's name (`docs/legal/images.md`
/// §3); until one is known the tile shows no art.
pub(crate) fn credit_cached_artists(
    digest: &mut baylee_core::deckdigest::Digest,
    artists: &std::collections::BTreeMap<String, String>,
) {
    for picture in digest.leaders.iter_mut().chain(digest.signature.as_mut()) {
        if picture.artist.trim().is_empty()
            && let Some(artist) = artists.get(&picture.scryfall_id)
        {
            picture.artist.clone_from(artist);
        }
    }
}

/// One of `AIProfile::NAMED`, or the default when the name is not one.
fn profile(name: &str) -> AIProfile {
    AIProfile::named(name).unwrap_or_default()
}

/// What each chair is called at the table, in seat order.
///
/// The names are what a seat's own bar and the roster show, so "You" has to
/// be the chair the player is in and the rest have to be told apart. An AI
/// chair is named for its difficulty and its seat number, which is the only
/// thing about it a player chose.
///
/// **Every chair is named in the player's language**, and that is why this
/// takes a [`Lang`] at all. These strings become
/// `GameStatic::seats[].display_name`, which is drawn wherever a seat is
/// named — the seat's own bar, the roster, the line over a stack entry — so
/// an English `"You"` here is an English word on a German table, in a client
/// where a phrase with no German is a compilation error.
///
/// **The AI's difficulty is translated too, and it used not to be.** The rule
/// the root contract states is that a value which is also an identifier keeps
/// its wire spelling and *the label* is translated; `"steady"` is what the
/// preset holds and what an HTTP route takes, and
/// [`baylee_client_core::i18n::ai_name`] is the label. This function had the
/// identifier and printed it, so a chair the player arranged in the lobby as
/// "Solide" — `lobby::ui::ai_name` has translated that list for as long as it
/// has existed — sat down at the table called `steady 1`. The old note here
/// said translating it "would make the name disagree with the chair it
/// describes", and the lobby is what shows that inverted: not translating it
/// is what made the two disagree.
///
/// The seat number stays a number. It is what tells two chairs of one
/// difficulty apart, it is the only other thing about an AI chair a player
/// chose, and it reads the same in every language.
///
/// A profile that is in no named tier keeps an untranslated `"AI"`, which is
/// unreachable today — [`AIProfile::NAMED`] covers every profile the preset
/// can hold — and is left visible rather than folded into the middle
/// difficulty, because a chair drawn confidently as the wrong strength is
/// worse than one drawn as none.
pub(crate) fn seat_names(preset: &GamePreset, lang: Lang) -> Vec<String> {
    names_at(preset, lang, 0)
}

pub(super) fn names_at(preset: &GamePreset, lang: Lang, keyboard: usize) -> Vec<String> {
    preset
        .seats
        .iter()
        .enumerate()
        .map(|(at, seat)| match &seat.controller {
            SeatController::Ai(profile) => ai_seat_name(*profile, lang, at, keyboard),
            _ => player_name(at, keyboard, lang),
        })
        .collect()
}

fn ai_seat_name(profile: AIProfile, lang: Lang, at: usize, keyboard: usize) -> String {
    let level = AIProfile::NAMED
        .iter()
        .find(|(_, known)| *known == profile)
        .and_then(|(name, _)| baylee_client_core::i18n::ai_name(lang, name))
        .unwrap_or("AI");
    let number = if at < keyboard { at + 1 } else { at };
    format!("{level} {number}")
}

fn player_name(at: usize, keyboard: usize, lang: Lang) -> String {
    if at == keyboard {
        Phrase::You.text(lang).to_owned()
    } else {
        Phrase::RoomMcpSeat.fill(lang, &[&(at + 1).to_string()])
    }
}

#[cfg(test)]
impl Offline {
    /// One request, answered in English.
    ///
    /// Every test here reads a shape rather than a word, and the one that
    /// reads a word says which language it wants. Spelling `Lang::En` at
    /// twenty call sites would say it twenty times and mean it once.
    fn ask(&mut self, request: LobbyRequest) -> LobbyEvent {
        self.perform(request, Lang::En)
    }

    /// An offline lobby with the built-in decks and no file behind it.
    ///
    /// Both halves matter. A test that *read* the store would answer
    /// differently on every machine, and one that wrote it would edit the
    /// decks of whoever ran it.
    pub(crate) fn without_a_file() -> Self {
        Self {
            decks: builtin_decks(),
            room: None,
            started: None,
            lan: None,
            keep: None,
        }
    }

    /// The same lobby on a disk that takes nothing.
    pub(crate) fn on_a_full_disk() -> Self {
        Self {
            keep: Some(|_, _| Err(Refused::Said("the disk is full".to_string()))),
            ..Self::without_a_file()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An offline lobby with the built-in decks and nothing written back.
    fn offline() -> Offline {
        Offline::without_a_file()
    }

    #[test]
    fn issue_190_house_copy_is_independent_and_keeps_both_zones() {
        use client_core::lobby::library::{Reply, Request};
        let mut offline = offline();
        let original = offline.decks[0].clone();
        let LobbyEvent::Library(Reply::House(house)) = offline.library(Request::House, Lang::En)
        else {
            panic!("house list");
        };
        assert!(house.iter().any(|d| d.id == original.id));
        let LobbyEvent::Library(Reply::Copied(id)) =
            offline.library(Request::Copy(original.id.clone()), Lang::En)
        else {
            panic!("copy");
        };
        assert_eq!(uuid::Uuid::parse_str(&id).unwrap().get_version_num(), 7);
        assert_ne!(id, original.id);
        let copied = offline.deck(&id).unwrap();
        assert_eq!(copied.cards, original.cards);
        assert_eq!(copied.sideboard, original.sideboard);
        assert_eq!(copied.commanders, original.commanders);
        assert!(matches!(
            offline.library(Request::History(id), Lang::En),
            LobbyEvent::Library(Reply::Failed(_))
        ));
    }

    #[test]
    fn duplicating_a_builtin_deck_keeps_the_original_and_gives_the_copy_a_distinct_name() {
        use client_core::lobby::library::{Reply, Request};
        let mut offline = offline();
        let LobbyEvent::Decks(before) = offline.ask(LobbyRequest::ListDecks) else {
            panic!("listing decks");
        };
        let original = offline.decks[0].clone();
        let LobbyEvent::Library(Reply::Copied(first_id)) =
            offline.library(Request::Copy(original.id.clone()), Lang::En)
        else {
            panic!("first copy");
        };
        let expected = Phrase::ListCopyName.fill(Lang::En, &[&original.name]);
        assert_eq!(offline.deck(&first_id).unwrap().name, expected);
        let LobbyEvent::Decks(after_first) = offline.ask(LobbyRequest::ListDecks) else {
            panic!("listing decks");
        };
        assert_eq!(after_first.len(), before.len() + 1);
        assert!(
            after_first.iter().any(|d| d.id == original.id),
            "the built-in deck stays listed"
        );
        assert!(after_first.iter().any(|d| d.id == first_id));

        // A second copy gets its own distinct name too.
        let LobbyEvent::Library(Reply::Copied(second_id)) =
            offline.library(Request::Copy(original.id.clone()), Lang::En)
        else {
            panic!("second copy");
        };
        assert_eq!(
            offline.deck(&second_id).unwrap().name,
            format!("{expected} (2)")
        );
        let LobbyEvent::Decks(after_second) = offline.ask(LobbyRequest::ListDecks) else {
            panic!("listing decks");
        };
        assert_eq!(after_second.len(), before.len() + 2);

        // German uses the localized copy phrase.
        let second_builtin = offline.decks[1].clone();
        let LobbyEvent::Library(Reply::Copied(de_id)) =
            offline.library(Request::Copy(second_builtin.id.clone()), Lang::De)
        else {
            panic!("german copy");
        };
        assert_eq!(
            offline.deck(&de_id).unwrap().name,
            Phrase::ListCopyName.fill(Lang::De, &[&second_builtin.name])
        );
    }

    /// One unreadable deck costs that deck and nothing else.
    ///
    /// The document a player authored is the only one in this client whose
    /// loss cannot be undone by setting something again, and the derived
    /// reader would have refused the whole list over one row. Written against
    /// the row decoder rather than through `Offline::load`, because `load`
    /// reads no file at all in a test (`settings::store_is_open`), and outside
    /// one it reads the player's real deck file.
    ///
    /// The bad row names a field the build has never seen **and** gives
    /// `cards` the wrong type, which is the case `#[serde(default)]` cannot
    /// reach: a default fills a field that is absent and says nothing about
    /// one that is present and wrong.
    #[test]
    fn an_unreadable_deck_row_does_not_take_the_others_with_it() {
        let text = r#"{
            "decks": [
                { "id": "a", "name": "Keeps", "cards": ["Forest"] },
                { "id": "b", "name": "Refused", "cards": "Forest", "tempo": 3 },
                { "id": "c", "name": "Also keeps", "cards": ["Island"] }
            ]
        }"#;
        let raw: serde_json::Value = serde_json::from_str(text).expect("the file is JSON");
        let rows = raw["decks"].as_array().expect("decks is a list");
        let kept: Vec<StoredDeck> = rows
            .iter()
            .filter_map(|row| serde_json::from_value::<StoredDeck>(row.clone()).ok())
            .collect();

        let names: Vec<&str> = kept.iter().map(|deck| deck.name.as_str()).collect();
        assert_eq!(
            names,
            ["Keeps", "Also keeps"],
            "one bad row took {} of 3 decks with it",
            3 - kept.len()
        );
    }

    /// And the counter-test: the whole-file reader really would have lost
    /// them, so the loop above is buying something rather than restating
    /// what serde already does.
    #[test]
    fn the_whole_file_reader_would_have_lost_all_three() {
        let text = r#"{
            "decks": [
                { "id": "a", "name": "Keeps", "cards": ["Forest"] },
                { "id": "b", "name": "Refused", "cards": "Forest", "tempo": 3 }
            ]
        }"#;
        assert!(
            serde_json::from_str::<DeckFile>(text).is_err(),
            "the derived reader accepted the bad row, so this file no longer \
             proves why the row-by-row reader exists"
        );
    }

    /// The one press that opens a table, so the room tests all start here.
    fn with_a_room(chairs: usize) -> Offline {
        let mut offline = offline();
        let deck = offline.decks[0].id.clone();
        offline.ask(LobbyRequest::CreateGame {
            deck_id: deck,
            mode: GameMode::Open,
            chairs,
            name: "Offline".to_string(),
            password: String::new(),
            clock: None,
            ai: None,
            spectators: true,
        });
        offline
    }

    #[test]
    fn offline_warnings_keep_the_saved_format_and_do_not_block_start() {
        let mut offline = with_a_room(2);
        let deck = &mut offline.decks[0];
        deck.format = Some("standard".into());
        deck.cards = vec!["54 Forest".into(), "5 Sol Ring".into()];
        deck.commanders.clear();
        deck.sideboard.clear();
        let game = listed(&offline);
        assert_eq!(game.seats[0].format, "standard");
        let warning = game.seats[0].deck_warning.as_ref().unwrap();
        assert!(warning.unchecked, "offline has no current catalog");
        assert!(warning.catalog_missing);
        assert!(
            warning
                .problems
                .contains(&baylee_cardtext::Problem::TooFew { have: 59, need: 60 })
        );
        assert!(
            warning
                .problems
                .contains(&baylee_cardtext::Problem::TooManyCopies {
                    card: baylee_cards::decks::by_name("Sol Ring").unwrap().get(),
                    have: 5,
                    limit: 4,
                })
        );
        assert!(matches!(offline.start(Lang::En), LobbyEvent::Moved));
    }

    #[test]
    fn offline_room_rules_select_the_loop_policy_and_default_to_off() {
        use baylee_core::preset::{LoopPolicy, RoomUpdate};
        for policy in [
            None,
            Some(LoopPolicy::Off),
            Some(LoopPolicy::RunOnceThenBreak),
            Some(LoopPolicy::CompRulesDraw),
        ] {
            let mut offline = with_a_room(2);
            let mut setup = listed(&offline).setup;
            setup.loop_policy = policy;
            assert_eq!(
                offline.ask(LobbyRequest::ConfigureRoom {
                    game_id: ROOM.to_string(),
                    update: RoomUpdate {
                        name: "Policy".into(),
                        chairs: 2,
                        password: None,
                        setup
                    },
                }),
                LobbyEvent::Moved
            );
            offline.ask(LobbyRequest::SetReady {
                game_id: ROOM.into(),
                ready: true,
            });
            assert_eq!(
                offline.ask(LobbyRequest::StartGame {
                    game_id: ROOM.into()
                }),
                LobbyEvent::Moved
            );
            let preset = offline.take_started().expect("the configured room starts");
            assert_eq!(
                preset.house_rules.loop_policy,
                policy.unwrap_or(LoopPolicy::Off)
            );
        }
    }

    /// The room as the lobby would read it back.
    fn listed(offline: &Offline) -> GameSummary {
        let LobbyEvent::Games(listing) =
            offline_ref(offline).ask(LobbyRequest::ListGames(GameQuery::default()))
        else {
            panic!("listing a game answers a listing")
        };
        listing.games.into_iter().next().expect("the offline room")
    }

    #[test]
    fn offline_agent_defaults_are_replaceable_until_the_host_assigns_even_the_same_deck() {
        let mut offline = with_a_room(3);
        let initial = listed(&offline);
        assert!(!initial.seats[1].deck.is_empty());
        assert!(!initial.seats[1].mcp_deck_locked);
        let room = offline.room.as_mut().unwrap();
        let original = room.chairs[1].deck.clone().unwrap();
        room.chairs[1].kind = SeatKind::Human;
        room.mcp_decks.insert(
            1,
            StoredDeck {
                name: "Agent deck".into(),
                ..StoredDeck::default()
            },
        );
        assert_eq!(listed(&offline).seats[1].deck, "Agent deck");
        assert!(matches!(
            offline.set_seat(1, None, None, Some(original.clone()), None),
            LobbyEvent::Moved
        ));
        let assigned = listed(&offline);
        assert_eq!(assigned.seats[1].deck, initial.seats[1].deck);
        assert!(assigned.seats[1].mcp_deck_locked);
        assert!(!assigned.seats[2].mcp_deck_locked);
        assert!(matches!(
            offline.set_seat(1, Some(SeatKind::Ai), None, None, None),
            LobbyEvent::Moved
        ));
        assert!(listed(&offline).seats[1].mcp_deck_locked);
        offline.forget_deck(&original);
        assert!(!listed(&offline).seats[1].mcp_deck_locked);
    }

    /// `ListGames` needs `&mut` and nothing about it changes anything, which
    /// is a shape of the protocol rather than of this module.
    fn offline_ref(offline: &Offline) -> Offline {
        Offline {
            decks: offline.decks.clone(),
            room: offline.room.clone(),
            started: None,
            lan: None,
            keep: None,
        }
    }

    /// A deck the disk refused is said to be unsaved and is not listed, and
    /// one it would not forget is still there: the list is what the next
    /// start will show.
    #[test]
    fn a_disk_that_refuses_a_deck_is_not_called_a_save() {
        let mut offline = Offline::on_a_full_disk();
        let save = LobbyRequest::SaveDeck {
            deck_id: None,
            name: "Mine".into(),
            cards: vec!["60 Forest".into()],
            sideboard: Vec::new(),
            commanders: Vec::new(),
            format: None,
        };
        let listed = |offline: &mut Offline| {
            let LobbyEvent::Decks(decks) = offline.perform(LobbyRequest::ListDecks, Lang::En)
            else {
                panic!("a list")
            };
            decks.into_iter().any(|d| d.name == "Mine")
        };
        let LobbyEvent::Failed(why) = offline.perform(save.clone(), Lang::En) else {
            panic!("the disk took nothing")
        };
        assert!(why.contains("the disk is full"), "{why}");
        assert!(!listed(&mut offline));

        // A browser says no more than that its store is full, so the client
        // finds the words, and in the player's language.
        offline.keep = Some(|_, _| Err(Refused::Full));
        let LobbyEvent::Failed(why) = offline.perform(save.clone(), Lang::De) else {
            panic!("the browser took nothing")
        };
        assert!(why.contains(Phrase::StoreFull.text(Lang::De)), "{why}");

        offline.keep = None;
        let LobbyEvent::DeckSaved { deck_id: Some(id) } = offline.perform(save, Lang::En) else {
            panic!("a new deck has an id")
        };
        offline.keep = Offline::on_a_full_disk().keep;
        assert!(matches!(
            offline.perform(LobbyRequest::DeleteDeck { deck_id: id }, Lang::En),
            LobbyEvent::Failed(_)
        ));
        assert!(listed(&mut offline));
    }

    /// The builder's pool offline is the registry, whole, and every other real
    /// card after it.
    ///
    /// The number is what matters: a mapping that dropped a card, or one that
    /// only offered the finished ones, would still produce a working screen —
    /// and a deck saved against a shorter pool is a deck with rows the player
    /// cannot get back.
    #[test]
    fn the_offline_pool_is_every_card_the_engine_knows() {
        let LobbyEvent::Pool {
            cards, has_text, ..
        } = offline().ask(LobbyRequest::LoadPool)
        else {
            panic!("asking for the pool answers a pool")
        };
        let compiled = baylee_cards::count();
        assert_eq!(cards.len(), compiled + baylee_cards::unbuilt::all().len());
        assert!(!has_text, "there is no catalog offline");
    }

    /// A deck saved offline comes back with the rows it was saved with.
    #[test]
    fn a_deck_saved_offline_loads_again() {
        let mut offline = offline();
        let LobbyEvent::DeckSaved { deck_id } = offline.ask(LobbyRequest::SaveDeck {
            deck_id: None,
            name: "Mine".to_string(),
            cards: vec!["4 Island".to_string()],
            sideboard: vec![],
            commanders: vec![],
            format: None,
        }) else {
            panic!("saving answers a save")
        };
        let id = deck_id.expect("a new deck is given an id");
        let LobbyEvent::DeckLoaded { name, cards, .. } =
            offline.ask(LobbyRequest::LoadDeck { deck_id: id })
        else {
            panic!("loading answers a deck")
        };
        assert_eq!(name, "Mine");
        assert_eq!(cards, vec!["4 Island".to_string()]);
    }

    /// The deck list offline says what a gateway's says (#254): cards
    /// counted in copies, the commander's colours, and the commander
    /// pictured by the printing its row names. The same reading as
    /// `GET /decks`, so a deck does not change when the gateway goes away.
    #[test]
    fn the_offline_deck_list_counts_copies_and_pictures_the_commander() {
        let leader = baylee_cards::pool::rows()
            .iter()
            .find(|c| c.commander && c.identity == "G")
            .expect("the pool has a green commander");
        let chosen = "11111111-2222-3333-4444-555555555555";
        let mut offline = offline();
        let LobbyEvent::DeckSaved { deck_id } = offline.ask(LobbyRequest::SaveDeck {
            deck_id: None,
            name: "Green".to_string(),
            cards: vec![
                format!("1 {} scryfall={chosen}", leader.english_name),
                "30 Forest".to_string(),
            ],
            sideboard: vec!["2 Forest".to_string()],
            commanders: vec![leader.english_name.clone()],
            format: None,
        }) else {
            panic!("saving answers a save")
        };
        let id = deck_id.expect("a new deck is given an id");
        let LobbyEvent::Decks(decks) = offline.ask(LobbyRequest::ListDecks) else {
            panic!("listing decks answers decks")
        };
        let listed = decks
            .iter()
            .find(|d| d.id == id)
            .expect("the saved deck is listed");
        assert_eq!((listed.cards, listed.sideboard), (2, 1), "lines");
        assert_eq!((listed.copies, listed.side_copies), (31, 2), "cards");
        assert_eq!(listed.format, "commander");
        assert_eq!(listed.identity, "G", "{listed:?}");
        let [pictured] = listed.leaders.as_slice() else {
            panic!("one commander, one picture: {listed:?}")
        };
        assert_eq!(pictured.name, leader.english_name);
        assert_eq!(pictured.scryfall_id, chosen, "the row's printing");
    }

    /// Editing a built-in makes a copy rather than overwriting it.
    ///
    /// The acceptance file is read on every launch, so a write over a
    /// built-in would last until the next start and then silently not be
    /// there — which is worse than plainly making a deck of your own.
    #[test]
    fn editing_a_builtin_deck_makes_one_of_your_own() {
        let mut offline = offline();
        let builtin = offline.decks[0].id.clone();
        let before = offline.decks.len();
        let LobbyEvent::DeckSaved { deck_id } = offline.ask(LobbyRequest::SaveDeck {
            deck_id: Some(builtin.clone()),
            name: "Allytifact, edited".to_string(),
            cards: vec!["4 Island".to_string()],
            sideboard: vec![],
            commanders: vec![],
            format: None,
        }) else {
            panic!("saving answers a save")
        };
        let id = deck_id.expect("an edit of a built-in is a new deck");
        assert_ne!(id, builtin);
        assert_eq!(offline.decks.len(), before + 1);
        assert!(
            offline
                .deck(&builtin)
                .is_some_and(|d| d.name != "Allytifact, edited"),
            "the built-in is still the deck the file describes"
        );
    }

    /// Opening a room seats the player in chair zero and the house in the
    /// rest, each with a deck already in it.
    ///
    /// The decks matter as much as the chairs: a room that opens with empty
    /// seats has a start button that is dead for a reason the player has to
    /// go and find.
    #[test]
    fn a_room_opens_with_you_in_chair_zero_and_the_house_in_the_rest() {
        let offline = with_a_room(4);
        let room = listed(&offline);
        assert_eq!(room.seats.len(), 4);
        assert!(room.seats[0].you && room.seats[0].host);
        assert_eq!(room.seats[0].kind, SeatKind::Human);
        for seat in &room.seats[1..] {
            assert_eq!(seat.kind, SeatKind::Ai, "every other chair is the house");
            assert!(!seat.deck.is_empty(), "and it brought a deck");
            assert!(seat.ready, "an AI chair is ready as soon as it is arranged");
        }
    }

    /// Chair zero stays the player's, whatever the seat control says.
    ///
    /// Offline is the mode where every *other* chair is the house, so a
    /// control that could hand your own seat over would leave a table with
    /// nobody at it — and the screen that draws that control is the room
    /// screen the online lobby uses, where the same press is legal.
    #[test]
    fn your_own_chair_cannot_be_handed_to_the_house() {
        let mut offline = with_a_room(2);
        offline.ask(LobbyRequest::SetSeat {
            game_id: ROOM.to_string(),
            seat: 0,
            kind: Some(SeatKind::Ai),
            ai: None,
            deck_id: None,
            team: None,
        });
        assert_eq!(listed(&offline).seats[0].kind, SeatKind::Human);
    }

    #[test]
    fn offline_team_names_follow_the_side_and_disappear_after_the_last_member_leaves() {
        let mut offline = with_a_room(4);
        let side = |team| LobbyRequest::SetSeat {
            game_id: ROOM.into(),
            seat: 1,
            kind: None,
            ai: None,
            deck_id: None,
            team: Some(team),
        };
        offline.ask(side(2));
        let before = listed(&offline);
        let command = baylee_protocol::seating::TeamNameCommand {
            team: 2,
            name: "Ravens".into(),
            revision: before.team_name_book().unwrap().revision,
        };
        assert_eq!(
            offline.ask(LobbyRequest::RenameTeam {
                game_id: ROOM.into(),
                command
            }),
            LobbyEvent::Moved
        );
        let after = listed(&offline);
        assert_eq!(after.team_name(2), Some("Ravens"));
        assert_eq!(after.seats, before.seats);
        assert_eq!(after.places, before.places);
        offline.ask(side(0));
        offline.ask(side(2));
        assert_eq!(listed(&offline).team_name(2), None);
    }

    #[test]
    fn same_deck_does_not_need_a_house_deck_or_a_draw() {
        let mut offline = with_a_room(4);
        let room = offline.room.as_mut().unwrap();
        room.setup.modes.same_deck = true;
        for chair in &mut room.chairs[1..] {
            chair.deck = None;
            chair.set.clear();
        }
        let game = listed(&offline);
        assert!(game.shared_deck.is_some());
        assert!(game.startable);
        assert_eq!(offline.start(Lang::En), LobbyEvent::Moved);
        let preset = offline.started.as_ref().unwrap();
        assert!(preset.house_rules.modes.same_deck);
        assert!(
            preset
                .seats
                .iter()
                .all(|seat| seat.deck == preset.seats[0].deck
                    && seat.commanders == preset.seats[0].commanders
                    && seat.sideboard == preset.seats[0].sideboard)
        );
    }

    #[test]
    fn offline_game_types_keep_individual_chairs_and_the_hosts_settings() {
        use baylee_core::preset::{RoomSetup, RoomUpdate, SpecialGameType};
        for kind in [
            SpecialGameType::Star,
            SpecialGameType::Archenemy(baylee_core::preset::ArchenemySettings::default()),
            SpecialGameType::Traitor(baylee_core::preset::TraitorSettings::default()),
            SpecialGameType::HiddenTeams(baylee_core::preset::HiddenTeamsSettings {
                sizes: vec![2, 3],
                top_cards: 7,
            }),
        ] {
            let chairs = if matches!(kind, SpecialGameType::Archenemy(_)) {
                4
            } else {
                5
            };
            let mut offline = with_a_room(chairs);
            let update = RoomUpdate {
                name: "Game".into(),
                password: None,
                chairs,
                setup: RoomSetup {
                    game_type: Some(kind.clone()),
                    ..RoomSetup::default()
                },
            };
            assert_eq!(offline.configure_room(update), LobbyEvent::Moved);
            assert_eq!(listed(&offline).setup.game_type, Some(kind));
            assert!(matches!(
                offline.set_seat(1, None, None, None, Some(2)),
                LobbyEvent::Failed(_)
            ));
            assert!(listed(&offline).seats.iter().all(|s| s.team.is_none()));
        }
    }

    #[test]
    fn offline_giant_pairs_survive_edits_and_cannot_start_unbalanced() {
        use baylee_core::preset::{RoomSetup, RoomUpdate};
        let mut offline = with_a_room(2);
        let update = |life| RoomUpdate {
            name: "Two-Headed Giant".into(),
            password: None,
            chairs: 4,
            setup: RoomSetup {
                two_headed_giant: true,
                starting_life: life,
                ..RoomSetup::default()
            },
        };
        assert!(matches!(
            offline.configure_room(update(40)),
            LobbyEvent::Failed(_)
        ));
        assert_eq!(listed(&offline).seats.len(), 2);
        assert_eq!(offline.configure_room(update(60)), LobbyEvent::Moved);
        assert_eq!(
            listed(&offline)
                .seats
                .iter()
                .map(|seat| seat.team)
                .collect::<Vec<_>>(),
            [Some(1), Some(1), Some(2), Some(2)]
        );
        offline.set_seat(1, None, None, None, Some(2));
        assert!(!listed(&offline).startable);
        assert!(matches!(offline.start(Lang::En), LobbyEvent::Failed(_)));
        assert!(offline.take_started().is_none());
        offline.set_seat(2, None, None, None, Some(1));
        assert_eq!(offline.configure_room(update(30)), LobbyEvent::Moved);
        assert!(listed(&offline).startable);
        assert_eq!(offline.start(Lang::En), LobbyEvent::Moved);
        let preset = offline.take_started().unwrap();
        assert!(preset.house_rules.two_headed_giant);
        assert_eq!(preset.default_starting_life(), 30);
        assert_eq!(preset.seats[1].team, Some(2));
        assert_eq!(preset.seats[2].team, Some(1));
    }

    /// The chairs' teams reach the preset the game is played from.
    ///
    /// A 2v2 arranged on the room screen and played as a free-for-all is the
    /// failure this is against, and it is invisible until somebody attacks a
    /// partner: `GamePreset::validate` accepts both, and every seat is still
    /// dealt a hand either way.
    #[test]
    fn the_teams_the_chairs_were_given_reach_the_preset() {
        let mut offline = with_a_room(4);
        for (seat, team) in [(0, 1), (1, 2), (2, 1), (3, 2)] {
            offline.ask(LobbyRequest::SetSeat {
                game_id: ROOM.to_string(),
                seat,
                kind: None,
                ai: None,
                deck_id: None,
                team: Some(team),
            });
        }
        offline.ask(LobbyRequest::SetReady {
            game_id: ROOM.to_string(),
            ready: true,
        });
        assert_eq!(
            offline.ask(LobbyRequest::StartGame {
                game_id: ROOM.to_string()
            }),
            LobbyEvent::Moved
        );
        let preset = offline.take_started().expect("the start button built one");
        assert_eq!(
            preset.seats.iter().map(|s| s.team).collect::<Vec<_>>(),
            vec![Some(1), Some(2), Some(1), Some(2)]
        );
        assert!(
            matches!(preset.seats[0].controller, SeatController::Open),
            "chair zero is the person at the keyboard"
        );
        assert!(
            preset.seats[1..]
                .iter()
                .all(|s| matches!(s.controller, SeatController::Ai(_))),
            "and the rest are the house"
        );
    }

    #[test]
    fn loading_roster_matches_the_host_before_its_first_frame() {
        let mut offline = with_a_room(4);
        assert!(offline.playing_summary(Lang::De).is_none());
        offline.ask(LobbyRequest::SetReady {
            game_id: ROOM.into(),
            ready: true,
        });
        assert_eq!(offline.start(Lang::De), LobbyEvent::Moved);
        let preset = offline.take_started().unwrap();
        let room = offline.playing_summary(Lang::De).unwrap();
        assert_eq!(room.seats.len(), 4);
        for (chair, name) in room.seats.iter().zip(seat_names(&preset, Lang::De)) {
            assert_eq!(chair.player.as_ref(), Some(&name));
            assert!(!chair.deck.is_empty());
        }
    }

    /// The named difficulty a chair was given is the profile it plays at.
    #[test]
    fn a_chairs_difficulty_reaches_the_preset() {
        let mut offline = with_a_room(2);
        let listing = offline.summary(offline.room.as_ref().unwrap(), Lang::En);
        assert!(listing.seats[0].taken);
        assert!(
            !listing.seats[1].taken,
            "a human-occupied chair hides the difficulty controls"
        );
        assert!(listing.seats[1].player.is_none());
        offline.ask(LobbyRequest::SetSeat {
            game_id: ROOM.to_string(),
            seat: 1,
            kind: None,
            ai: Some("sharp".to_string()),
            deck_id: None,
            team: None,
        });
        offline.ask(LobbyRequest::SetReady {
            game_id: ROOM.to_string(),
            ready: true,
        });
        offline.ask(LobbyRequest::StartGame {
            game_id: ROOM.to_string(),
        });
        let preset = offline.take_started().expect("started");
        assert_eq!(
            preset.seats[1].controller,
            SeatController::Ai(AIProfile::SHARP)
        );
    }

    /// The owner's report: a German table called the player "You".
    ///
    /// These names become `GameStatic::seats[].display_name`, which is what a
    /// seat's own bar, the roster and the line above a stack entry all write.
    /// `GameStatic` is sent once per game, so one English word here is an
    /// English word in every one of those places for the whole duel — in a
    /// client where a phrase with no German is a compilation error.
    ///
    /// **Every** chair, including the house's.
    ///
    /// This assertion used to read the other way — `De[1] == En[1]`, "an AI
    /// chair is named for the difficulty the preset holds" — and pinned the
    /// defect: the table printed the wire spelling, so a chair the lobby list
    /// shows as "Solide" sat down called `steady 1`. The preset still holds
    /// `"steady"`; what is drawn is the label, which
    /// `baylee_client_core::i18n::ai_name` has supplied to the lobby all
    /// along. The seat number is deliberately still a number.
    #[test]
    fn the_players_own_chair_is_named_in_the_players_language() {
        let mut offline = with_a_room(2);
        offline.ask(LobbyRequest::SetReady {
            game_id: ROOM.to_string(),
            ready: true,
        });
        offline.ask(LobbyRequest::StartGame {
            game_id: ROOM.to_string(),
        });
        let preset = offline.take_started().expect("started");
        assert_eq!(seat_names(&preset, Lang::De)[0], "Du");
        assert_eq!(seat_names(&preset, Lang::En)[0], "You");
        assert_eq!(seat_names(&preset, Lang::De)[1], "Solide 1");
        assert_eq!(seat_names(&preset, Lang::En)[1], "Steady 1");
        assert_ne!(
            seat_names(&preset, Lang::De)[1],
            seat_names(&preset, Lang::En)[1],
            "the difficulty is a label, and a label is translated"
        );
    }

    /// The table and the lobby list call one chair one thing.
    ///
    /// The whole defect was two readers of a single value, only one of which
    /// translated it. This is the join, and it is asserted rather than
    /// arranged: `lobby::ui::ai_name` and this function now ask the same
    /// lookup, so a difficulty added to `Phrase` in one place cannot reach
    /// only one of them.
    #[test]
    fn the_table_calls_a_chair_what_the_lobby_list_calls_it() {
        let mut offline = with_a_room(2);
        offline.ask(LobbyRequest::SetReady {
            game_id: ROOM.to_string(),
            ready: true,
        });
        offline.ask(LobbyRequest::StartGame {
            game_id: ROOM.to_string(),
        });
        let mut preset = offline.take_started().expect("started");
        for (wire, profile) in AIProfile::NAMED {
            preset.seats[1].controller = SeatController::Ai(profile);
            for lang in [Lang::En, Lang::De] {
                let listed = super::ai_name(lang, wire);
                assert_eq!(
                    seat_names(&preset, lang)[1],
                    format!("{listed} 1"),
                    "the table and the list disagree about {wire} in {lang:?}"
                );
            }
        }
    }

    /// And the same word on the screen the table is arranged on.
    #[test]
    fn the_offline_room_lists_the_players_chair_in_their_language() {
        let offline = with_a_room(2);
        let LobbyEvent::Games(listing) =
            offline_ref(&offline).perform(LobbyRequest::ListGames(GameQuery::default()), Lang::De)
        else {
            panic!("listing a game answers a listing")
        };
        let room = listing.games.first().expect("the offline room");
        assert_eq!(room.host.as_deref(), Some("Du"));
        assert_eq!(room.seats[0].player.as_deref(), Some("Du"));
    }

    /// A chair with no deck is a refusal, not a game that starts anyway.
    ///
    /// The counter-test to the two above: they would pass just as well
    /// against a start button that ignored the chairs entirely and dealt the
    /// acceptance duel, which is what the button used to do.
    #[test]
    fn a_chair_with_no_deck_refuses_to_start() {
        let mut offline = with_a_room(2);
        let deck = offline.decks[1].id.clone();
        offline.ask(LobbyRequest::DeleteDeck { deck_id: deck });
        let answer = offline.ask(LobbyRequest::StartGame {
            game_id: ROOM.to_string(),
        });
        assert!(
            matches!(answer, LobbyEvent::Failed(_)),
            "got {answer:?} instead of a refusal"
        );
        assert!(offline.take_started().is_none(), "and nothing to install");
    }

    #[test]
    fn the_house_plays_the_players_format_and_life() {
        let mut offline = offline();
        let deck = &mut offline.decks[0];
        deck.format = Some("standard".into());
        deck.cards = vec!["60 Forest".into()];
        deck.commanders.clear();
        deck.sideboard.clear();
        let deck_id = deck.id.clone();
        let answer = offline.ask(LobbyRequest::CreateGame {
            deck_id,
            mode: GameMode::Ai,
            chairs: 2,
            name: String::new(),
            password: String::new(),
            clock: None,
            ai: None,
            spectators: true,
        });
        assert!(matches!(answer, LobbyEvent::Seated(_)), "{answer:?}");
        let preset = offline.take_started().unwrap();
        for seat in &preset.seats {
            assert_eq!(
                seat.starting_life
                    .unwrap_or_else(|| preset.default_starting_life()),
                20
            );
            assert!(seat.commanders.is_empty());
        }
        assert_eq!(listed(&offline).seats[1].format, "standard");
    }

    /// The one-tap duel hands over a seat with a game behind it.
    ///
    /// `mode: "ai"` means the table is arranged and playing by the time the
    /// answer comes back — the lobby takes that handover straight to the
    /// table rather than waiting for anybody. A room with nothing started in
    /// it answers the same way and is a button that fails every press.
    #[test]
    fn playing_the_house_starts_the_duel_it_hands_over() {
        let mut offline = offline();
        let deck = offline.decks[0].id.clone();
        let answer = offline.ask(LobbyRequest::CreateGame {
            deck_id: deck,
            mode: GameMode::Ai,
            chairs: 2,
            name: String::new(),
            password: String::new(),
            clock: None,
            ai: None,
            spectators: true,
        });
        assert!(matches!(answer, LobbyEvent::Seated(_)), "got {answer:?}");
        let preset = offline.take_started().expect("the duel was built");
        assert_eq!(preset.seats.len(), 2);
        assert!(matches!(preset.seats[0].controller, SeatController::Open));
        assert!(matches!(preset.seats[1].controller, SeatController::Ai(_)));
    }

    /// A table that has been played is gone, and another one can be opened.
    ///
    /// Offline the table *is* the host in this process, so the duel ending
    /// ends the table — and nothing used to say so. The room went on being
    /// listed as `yours` and `"playing"`, which is the one shape
    /// `Lobby::reclaim_a_seat` exists to act on: it asked for the ticket to
    /// that chair, this module refused it in words, and coming back from a
    /// game against the house put a red line in the corner of the lobby
    /// beside a table still described as running.
    ///
    /// A round trip and not a snapshot, because a fix that closed the table
    /// by breaking the next one would pass every assertion but the last two.
    #[test]
    fn a_table_that_has_been_played_is_not_listed_any_more() {
        let mut offline = with_a_room(2);
        offline.ask(LobbyRequest::StartGame {
            game_id: ROOM.to_string(),
        });
        assert_eq!(listed(&offline).state, "playing");
        offline.take_started().expect("the shell installs a host");

        offline.close_table();
        let LobbyEvent::Games(listing) = offline.ask(LobbyRequest::ListGames(GameQuery::default()))
        else {
            panic!("listing games answers a listing")
        };
        assert!(listing.games.is_empty(), "the table it played at is gone");

        let deck = offline.decks[0].id.clone();
        let again = offline.ask(LobbyRequest::CreateGame {
            deck_id: deck,
            mode: GameMode::Ai,
            chairs: 2,
            name: String::new(),
            password: String::new(),
            clock: None,
            ai: None,
            spectators: true,
        });
        assert!(matches!(again, LobbyEvent::Seated(_)), "got {again:?}");
        assert!(offline.take_started().is_some(), "a second duel was built");
    }

    /// Closing a table takes the preset with it.
    ///
    /// The shell takes the preset and then comes back, so this order only
    /// happens when something went wrong on the way to the duel — and a
    /// preset for a table that no longer exists is a game nobody asked for,
    /// waiting to be installed by the next press of anything.
    #[test]
    fn a_table_closed_before_its_duel_started_leaves_no_preset_behind() {
        let mut offline = with_a_room(2);
        offline.ask(LobbyRequest::StartGame {
            game_id: ROOM.to_string(),
        });
        assert!(offline.started.is_some(), "the start button built one");
        offline.close_table();
        assert!(offline.take_started().is_none());
    }

    /// Opening a room does not start it, which is the counter-test.
    #[test]
    fn opening_a_room_leaves_the_start_button_to_the_player() {
        let offline = with_a_room(2);
        assert!(offline.started.is_none());
        assert_eq!(listed(&offline).state, "waiting");
    }

    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    #[test]
    fn repeated_unpaired_chairs_block_start_and_release_to_the_house() {
        let mut offline = with_a_room(4);
        assert!(offline.pair_mcp(0).is_err());
        assert!(offline.pair_mcp(4).is_err());
        for at in [1, 3, 1] {
            // Model the interval between selecting a chair and receiving its
            // private companion. No credential writes are needed in this test.
            offline.room.as_mut().unwrap().chairs[at].kind = SeatKind::Human;
            let listing = listed(&offline);
            assert!(!listing.startable && listing.seats[at].taken && !listing.seats[at].ready);
            assert_eq!(
                listing.seats[at].player.as_deref(),
                Some(
                    Phrase::RoomMcpSeat
                        .fill(Lang::En, &[&(at + 1).to_string()])
                        .as_str()
                )
            );
            assert!(matches!(
                offline.ask(LobbyRequest::StartGame {
                    game_id: ROOM.into()
                }),
                LobbyEvent::Failed(_)
            ));
            assert!(offline.take_started().is_none());
            assert_eq!(
                offline.set_seat(
                    u32::try_from(at).unwrap(),
                    Some(SeatKind::Ai),
                    None,
                    None,
                    None
                ),
                LobbyEvent::Moved
            );
            assert!(listed(&offline).startable);
            assert_eq!(listed(&offline).seats[at].kind, SeatKind::Ai);
        }
        assert_eq!(
            offline.ask(LobbyRequest::StartGame {
                game_id: ROOM.into()
            }),
            LobbyEvent::Moved
        );
        assert!(
            offline.take_started().unwrap().seats[1..]
                .iter()
                .all(|s| matches!(s.controller, SeatController::Ai(_)))
        );
    }

    /// A second person cannot be sat at an offline table.
    ///
    /// The mirror of [`your_own_chair_cannot_be_handed_to_the_house`], and
    /// the half with teeth: `SetReady` speaks for chair zero alone, so a
    /// chair turned human is one that can never be ready.
    #[test]
    fn a_second_person_cannot_be_sat_down_offline() {
        let mut offline = with_a_room(2);
        offline.ask(LobbyRequest::SetReady {
            game_id: ROOM.to_string(),
            ready: true,
        });
        let answer = offline.ask(LobbyRequest::SetSeat {
            game_id: ROOM.to_string(),
            seat: 1,
            kind: Some(SeatKind::Human),
            ai: None,
            deck_id: None,
            team: None,
        });
        assert!(matches!(answer, LobbyEvent::Failed(_)), "got {answer:?}");
        let room = listed(&offline);
        assert_eq!(room.seats[1].kind, SeatKind::Ai);
        assert!(room.startable, "and the start button is still live");
    }

    /// The requests that need somebody else are refused in words.
    #[test]
    fn the_requests_that_need_a_gateway_say_so() {
        let mut offline = offline();
        assert!(matches!(
            offline.ask(LobbyRequest::LogIn {
                username: "alice".to_string(),
                password: "x".to_string(),
            }),
            LobbyEvent::Failed(_)
        ));
    }
}
