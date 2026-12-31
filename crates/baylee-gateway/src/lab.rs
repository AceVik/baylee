//! Lab tables (`docs/protocol/chairs.md` §"Lab tables";
//! owner, 14.12.2026): an operator's account arranges a whole unrated
//! table in one request, to measure what plays a seat (the house at a
//! level, a trained net, a language model) against what plays another,
//! and the orchestrator (`baylee-lab`) plays them in batches.
//!
//! A lab table is a casual room with these differences, and no others:
//!
//! - **only accounts the operator names** open one (`BAYLEE_LAB_ACCOUNTS`,
//!   the gateway's account ids, comma-separated; unset, nobody);
//! - **its format is a ranked format's** (`standard`, `highlander`,
//!   `commander`): the engine format, starting life and deck legality are
//!   ranked's ([`crate::ranked::deck::mode`]), so a measured win rate means
//!   what it means live; the free mulligans (ranked's one when absent), a
//!   starting life and a decision clock may be given instead;
//! - **every chair is decided at once**: a house seat with its level and
//!   deck, or a chair with its deck for a seat bridge the host hands it to
//!   (`POST /lobby/games/{id}/chairs/{seat}/ticket`); the host holds no
//!   chair, so it may run as many tables at once as the lobby lets it host;
//! - **the seed is the gateway's**, drawn when the table is opened, or that
//!   of an earlier lab table of the same host (`mirror_of`) whose format and
//!   decks, seat by seat, are the same: the same deal with the pilots
//!   swapped. It is never sent to a client; the host reads it with the
//!   outcome only once that table and every mirror of it have ended;
//! - **nobody else sits down or watches**: it is not listed, its password
//!   is a secret nobody holds, and it takes no spectators.
//!
//! It is unrated by construction: a casual room reaches no rating.
//!
//! The book of lab tables is this process's memory (at most [`BOOK`]
//! tables): a gateway restart forgets the seeds and outcomes of the tables
//! it played, and an orchestrator plays a broken pair again.

use crate::ranked::deck::mode;
use crate::routes::{DeckBody, MAX_SEATS, loaded_deck, validate_deck};
use crate::{
    Deserialize, ErrorBody, HeaderMap, Json, Path, Serialize, Shared, State, StatusCode, auth, err,
    lobby, store,
};
use baylee_core::preset::{AIProfile, GamePreset, HouseRules, SeatController};
use central_api::ranked::Format;
use parking_lot::Mutex;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Most lab tables the book remembers; the oldest go first.
pub(crate) const BOOK: usize = 4096;
/// How long a lab chair whose pilot is gone is held before the house answers
/// for it: a pilot that starts slowly (a language model's agent) or redials
/// must not be replaced in the measurement as soon as ranked replaces one.
pub(crate) const RECONNECT_SECS: u32 = 300;
/// Longest tag a job may give its tables.
const TAG: usize = 64;

type Failure = (StatusCode, Json<ErrorBody>);

/// The accounts that may open lab tables, and the tables they opened.
#[derive(Default)]
pub(crate) struct Lab {
    hosts: BTreeSet<String>,
    book: Mutex<Book>,
}

impl Lab {
    /// From `BAYLEE_LAB_ACCOUNTS`: account ids, comma-separated.
    pub(crate) fn from_env() -> Self {
        Self::with_hosts(std::env::var("BAYLEE_LAB_ACCOUNTS").ok().as_deref())
    }

    fn with_hosts(list: Option<&str>) -> Self {
        Self {
            hosts: list
                .unwrap_or_default()
                .split(',')
                .map(str::trim)
                .filter(|id| !id.is_empty())
                .map(str::to_owned)
                .collect(),
            book: Mutex::default(),
        }
    }

    fn may_host(&self, account: &str) -> bool {
        self.hosts.contains(account)
    }

    /// The engine said lab table `game` ended so.
    pub(crate) fn ended(&self, game: &str, winners: &[u32], turn: u32, reason: &str) {
        if let Some(entry) = self.book.lock().games.get_mut(game) {
            entry.ended.get_or_insert_with(|| Ended {
                winners: winners.to_vec(),
                turn,
                reason: reason.to_owned(),
            });
        }
    }
}

/// What a lab room keeps beside a casual room's fields. Never in a view.
pub(crate) struct LabTable {
    format: Format,
    seed: u64,
    starting_life: Option<i32>,
}

#[cfg(test)]
impl LabTable {
    /// A lab room's mark, for a test that needs one.
    pub(crate) const fn for_a_test() -> Self {
        Self {
            format: Format::Standard,
            seed: 1,
            starting_life: None,
        }
    }
}

#[derive(Default)]
struct Book {
    order: VecDeque<String>,
    games: BTreeMap<String, Entry>,
}

impl Book {
    fn insert(&mut self, id: String, entry: Entry) {
        while self.order.len() >= BOOK {
            if let Some(old) = self.order.pop_front() {
                self.games.remove(&old);
            }
        }
        self.order.push_back(id.clone());
        self.games.insert(id, entry);
    }

    /// Whether the first table `first` and every mirror it declared have
    /// ended: until then the seed stays unsaid, so no mirror is ever dealt
    /// from a seed its host already knows.
    fn settled(&self, first: &str) -> bool {
        let Some(entry) = self.games.get(first).filter(|e| e.ended.is_some()) else {
            return false;
        };
        let mirrors: Vec<&Entry> = self.mirrors_of(first).collect();
        mirrors.len() >= usize::from(entry.mirrors) && mirrors.iter().all(|e| e.ended.is_some())
    }

    /// The tables dealt from `first`'s seed.
    fn mirrors_of<'a>(&'a self, first: &'a str) -> impl Iterator<Item = &'a Entry> {
        self.games
            .values()
            .filter(move |e| e.mirror_of.as_deref() == Some(first))
    }
}

struct Entry {
    host: String,
    tag: String,
    format: Format,
    seed: u64,
    decks: Vec<[u8; 32]>,
    mirror_of: Option<String>,
    /// How many mirrors a first table declared.
    mirrors: u8,
    ended: Option<Ended>,
}

struct Ended {
    winners: Vec<u32>,
    turn: u32,
    reason: String,
}

fn format(key: &str) -> Option<Format> {
    match key {
        "standard" => Some(Format::Standard),
        "highlander" => Some(Format::Highlander),
        "commander" => Some(Format::Commander),
        _ => None,
    }
}

/// One chair of a lab table.
///
/// @description What plays the chair, and its deck.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LabSeat {
    /// @description `house` (the engine plays it at `level`) or `chair`
    /// (open for a seat bridge the host hands it to).
    pilot: String,
    /// @description The house's level by name for `pilot: house`; `seer`,
    /// which reads hidden cards, is refused.
    #[serde(default)]
    level: Option<String>,
    /// @description The deck the chair plays, as `POST /decks` takes one; it
    /// must be legal in the table's format as ranked admits it.
    deck: DeckBody,
}

/// A lab table, whole.
///
/// @description Format, chairs, house rules and where the seed comes from.
/// @openapi
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CreateLab {
    /// @description `standard`, `highlander` or `commander`.
    format: String,
    /// @description Two to eight chairs, in turn order.
    seats: Vec<LabSeat>,
    /// @description The job's tag, 64 printable characters at most; it
    /// names the table in the host's own lobby.
    #[serde(default)]
    tag: String,
    /// @description An earlier lab table of this host with the same format
    /// and the same deck in every chair: this one is dealt from its seed.
    #[serde(default)]
    mirror_of: Option<String>,
    /// @description How many tables will be dealt from this one's seed
    /// (`mirror_of`), 0 to 7: its seed is told only once they have all
    /// ended, and no more may be opened. Only on a first table.
    #[serde(default)]
    mirrors: u8,
    /// @description Opening redraws that cost no card, 0 to 7; ranked's one
    /// when absent.
    #[serde(default)]
    free_mulligans: Option<u8>,
    /// @description Every chair's starting life, 1 to 999; the format's when
    /// absent.
    #[serde(default)]
    starting_life: Option<i32>,
    /// @description Seconds a chair has for each decision, 10 to 3600;
    /// ranked's clock when absent.
    #[serde(default)]
    decision_timeout_secs: Option<u32>,
}

/// The lab table opened.
///
/// @openapi
#[derive(Serialize)]
pub(crate) struct LabOpened {
    /// @description The table's game id.
    game_id: String,
    /// @description The chairs for seat bridges, by index.
    chairs: Vec<usize>,
}

/// How a lab table stands.
///
/// @openapi
#[derive(Serialize)]
pub(crate) struct LabStatus {
    /// @description `waiting`, `playing`, `over`, or `gone` (closed without
    /// an end the engine announced).
    state: &'static str,
    /// @description The job's tag.
    tag: String,
    /// @description The winning chairs once over; none for a draw.
    #[serde(skip_serializing_if = "Option::is_none")]
    winners: Option<Vec<u32>>,
    /// @description The turn it ended on.
    #[serde(skip_serializing_if = "Option::is_none")]
    turn: Option<u32>,
    /// @description Why it ended, in the engine's words.
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
    /// @description The table's seed as a decimal string, once it and every
    /// table dealt from the same seed have ended.
    #[serde(skip_serializing_if = "Option::is_none")]
    seed: Option<String>,
}

fn lab_host(state: &Shared, account: &str) -> Result<(), Failure> {
    if state.lab.may_host(account) {
        Ok(())
    } else {
        Err(err(
            StatusCode::FORBIDDEN,
            "lab tables are for the operator's lab accounts",
        ))
    }
}

fn the_tag(tag: &str) -> Result<String, Failure> {
    if tag.chars().count() > TAG
        || tag
            .chars()
            .any(|c| c.is_control() || crate::is_bidi_control(c))
    {
        return Err(err(
            StatusCode::BAD_REQUEST,
            "a tag is 64 printable characters at most",
        ));
    }
    Ok(tag.to_owned())
}

/// The rules a lab table plays by: ranked's, unrated, with the job's
/// free mulligans and clock.
fn rules(free_mulligans: u8, decision: Option<u32>) -> HouseRules {
    let ranked = HouseRules::ranked();
    HouseRules {
        ranked_duel: false,
        free_mulligans: Some(free_mulligans),
        decision_timeout_secs: decision.unwrap_or(ranked.decision_timeout_secs),
        reconnect_window_secs: RECONNECT_SECS,
        ..ranked
    }
}

/// The deck a lab chair plays, as the room keeps it: in memory, in the
/// host's name.
fn lab_deck(host: &str, format: Format, body: DeckBody) -> store::Deck {
    let commanders = body.commander_names();
    store::Deck {
        id: auth::new_id(),
        account_id: host.to_owned(),
        kind: baylee_db::entity::deck::KIND_ACCOUNT.to_owned(),
        name: body.name,
        format: format.as_str().to_owned(),
        description: None,
        origin: None,
        version: 1,
        cards: body.cards,
        sideboard: body.sideboard,
        commanders,
        sleeve: None,
        playmat: None,
        updated_at: auth::now_secs(),
        offered: true,
    }
}

/// The preset a lab room's chairs add up to: ranked's format and life
/// (or the job's life), each chair's controller, the room's rules.
pub(crate) fn preset(
    blocks: &crate::blocks::Blocks,
    game: &lobby::LobbyGame,
    lab: &LabTable,
) -> Result<GamePreset, Failure> {
    let now = time::OffsetDateTime::now_utc();
    let mut loaded = Vec::with_capacity(game.seats.len());
    for seat in &game.seats {
        let deck = seat
            .deck
            .as_ref()
            .ok_or_else(|| err(StatusCode::CONFLICT, "a lab chair has no deck"))?;
        let deck = loaded_deck(deck)?;
        blocks.check_loaded(&deck, now)?;
        loaded.push(deck);
    }
    let refs: Vec<&baylee_cards::decks::LoadedDeck> = loaded.iter().collect();
    let mut preset = baylee_cards::decks::preset_for_all(lab.seed, &refs);
    let (engine_format, life) = mode(lab.format);
    preset.format = engine_format;
    preset.house_rules = game.house_rules.clone();
    for (spec, seat) in preset.seats.iter_mut().zip(&game.seats) {
        spec.controller = match seat.kind {
            lobby::SeatKind::Human => SeatController::Open,
            lobby::SeatKind::Ai => SeatController::Ai(
                seat.ai
                    .as_deref()
                    .and_then(AIProfile::named)
                    .ok_or_else(|| err(StatusCode::CONFLICT, "a lab house seat has no level"))?,
            ),
        };
        spec.starting_life = Some(lab.starting_life.unwrap_or(life));
        spec.team = None;
    }
    preset
        .validate()
        .map_err(|_| err(StatusCode::CONFLICT, "invalid lab table"))?;
    Ok(preset)
}

/// Every chair of a lab table with its deck, legal in `format` as ranked
/// admits it, and each deck's ranked digest.
async fn chairs(
    state: &Shared,
    host: &str,
    format: Format,
    wanted: Vec<LabSeat>,
) -> Result<(Vec<lobby::LobbySeat>, Vec<[u8; 32]>), Failure> {
    let mut seats = Vec::with_capacity(wanted.len());
    let mut decks = Vec::with_capacity(wanted.len());
    for (index, seat) in wanted.into_iter().enumerate() {
        validate_deck(&seat.deck)?;
        let commanders = seat.deck.commander_names();
        let (_, digest, _) = crate::ranked::deck::validate(
            state,
            format,
            &seat.deck.cards,
            &seat.deck.sideboard,
            &commanders,
        )
        .await?;
        let mut chair = lobby::LobbySeat::open(index);
        match (seat.pilot.as_str(), seat.level.as_deref()) {
            ("house", Some(level)) if level != "seer" && AIProfile::named(level).is_some() => {
                chair.kind = lobby::SeatKind::Ai;
                chair.ai = Some(level.to_owned());
            }
            ("chair", None) => {}
            _ => {
                return Err(err(
                    StatusCode::BAD_REQUEST,
                    "a lab chair is `house` with a level other than `seer`, or `chair`",
                ));
            }
        }
        chair.deck_name.clone_from(&seat.deck.name);
        chair.deck = Some(lab_deck(host, format, seat.deck));
        decks.push(digest);
        seats.push(chair);
    }
    Ok((seats, decks))
}

/// The seed of `first`, an earlier lab table of `host` with the same format
/// and decks, which is no mirror itself.
fn mirrored(
    state: &Shared,
    host: &str,
    first: &str,
    format: Format,
    decks: &[[u8; 32]],
) -> Result<u64, Failure> {
    let book = state.lab.book.lock();
    let entry = book
        .games
        .get(first)
        .filter(|e| e.host == host)
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such lab table"))?;
    if entry.format != format || entry.decks != decks || entry.mirror_of.is_some() {
        return Err(err(
            StatusCode::CONFLICT,
            "a mirror keeps the format and every chair's deck of a first table",
        ));
    }
    if book.mirrors_of(first).count() >= usize::from(entry.mirrors) {
        return Err(err(
            StatusCode::CONFLICT,
            "the first table's declared mirrors are all opened",
        ));
    }
    Ok(entry.seed)
}

/// @route POST /lab/tables
/// @scope public
/// @summary Open a lab table
/// @description For the operator's lab accounts only: an unrated table
/// decided whole, its seed the gateway's (or a mirrored table's), not
/// listed and closed to everyone else. Start it with
/// `POST /lobby/games/{id}/start` once every chair's bridge is ready.
/// @tag Lab
/// @security bearer
/// @insert `SessionRefusals`
/// @return 400: `$ErrorBody` "An unknown format or level, `seer`, no chair for a bridge, a chair count outside 2 to 8, a deck that does not load or is not legal in the format, a tag, life, mulligan count or clock out of bounds"
/// @return 403: `$ErrorBody` "The account is not one of the operator's lab accounts"
/// @return 404: `$ErrorBody` "No lab table `mirror_of` of this host"
/// @return 409: `$ErrorBody` "The mirrored table's format or decks differ, or the deck holds a card blocked here"
/// @return 429: `$ErrorBody` "The caller already hosts 8 waiting rooms, or made 120 tables this hour"
/// @return 503: `$ErrorBody` "The account store or the legality catalog is unavailable"
pub(crate) async fn create(
    State(state): State<Shared>,
    headers: HeaderMap,
    Json(body): Json<CreateLab>,
) -> Result<Json<LabOpened>, Failure> {
    let host = crate::authed(&state, &headers).await?;
    lab_host(&state, &host)?;
    let format = format(&body.format)
        .ok_or_else(|| err(StatusCode::BAD_REQUEST, "an unknown lab format"))?;
    if !(2..=MAX_SEATS).contains(&body.seats.len()) {
        return Err(err(
            StatusCode::BAD_REQUEST,
            "a table seats between two and eight",
        ));
    }
    let tag = the_tag(&body.tag)?;
    if body.mirrors > 7 || (body.mirrors > 0 && body.mirror_of.is_some()) {
        return Err(err(
            StatusCode::BAD_REQUEST,
            "a first table declares 0 to 7 mirrors, a mirror none",
        ));
    }
    let free_mulligans = body.free_mulligans.unwrap_or(1);
    if free_mulligans > 7
        || body
            .starting_life
            .is_some_and(|life| !(1..=999).contains(&life))
        || body
            .decision_timeout_secs
            .is_some_and(|secs| !(10..=3600).contains(&secs))
    {
        return Err(err(
            StatusCode::BAD_REQUEST,
            "free mulligans, starting life or the clock out of bounds",
        ));
    }
    if !state.game_limiter.allow(&host) {
        return Err(err(StatusCode::TOO_MANY_REQUESTS, "too many games"));
    }
    let (seats, decks) = chairs(&state, &host, format, body.seats).await?;
    // The engine plays the house only once a seat that answers over a
    // socket has drawn its table (`startup.rs`, the curtain): a table of
    // house seats alone would never begin. The house against itself is
    // measured offline (`eval4`).
    if seats.iter().all(|s| s.kind == lobby::SeatKind::Ai) {
        return Err(err(
            StatusCode::BAD_REQUEST,
            "a lab table needs at least one chair for a seat bridge",
        ));
    }
    let seed = match &body.mirror_of {
        None => auth::new_game_seed(),
        Some(first) => mirrored(&state, &host, first, format, &decks)?,
    };
    let game_id = auth::new_id();
    let house = seats.iter().filter(|s| s.kind == lobby::SeatKind::Ai);
    let house = house.count();
    let chairs = seats
        .iter()
        .filter(|s| s.kind == lobby::SeatKind::Human)
        .map(|s| s.seat)
        .collect();
    {
        let mut lobby = state.lobby.lock();
        crate::routes::room_for_a_room(&state.settings, &lobby, &host)?;
        crate::routes::ai_players(&state.settings, &lobby, &host, house)?;
        crate::routes::place_here(&state.settings, &lobby)?;
        let mut game = lobby::LobbyGame::blank(game_id.clone(), auth::now_secs());
        game.state = lobby::LobbyState::Waiting;
        game.host = Some(host.clone());
        game.name = if tag.is_empty() {
            "Lab".to_owned()
        } else {
            tag.clone()
        };
        game.seats = seats;
        game.house_rules = rules(free_mulligans, body.decision_timeout_secs);
        game.allow_spectators = false;
        game.spectators_said = Some(false);
        // A password nobody holds: the room is joined only through its
        // chairs' tickets.
        game.password_hash = Some(auth::token_hash(&auth::new_token()));
        game.lab = Some(Box::new(LabTable {
            format,
            seed,
            starting_life: body.starting_life,
        }));
        lobby.games.insert(game_id.clone(), game);
    }
    state.lab.book.lock().insert(
        game_id.clone(),
        Entry {
            host,
            tag,
            format,
            seed,
            decks,
            mirror_of: body.mirror_of,
            mirrors: body.mirrors,
            ended: None,
        },
    );
    state.lobby_moved();
    Ok(Json(LabOpened { game_id, chairs }))
}

/// @route GET /lab/tables/{id}
/// @scope public
/// @summary How a lab table stands
/// @description For its host only. The seed comes once the table and every
/// table dealt from the same seed have ended.
/// @tag Lab
/// @security bearer
/// @insert `SessionRefusals`
/// @path-param id: String "The lab table's game id"
/// @return 403: `$ErrorBody` "The account is not one of the operator's lab accounts"
/// @return 404: `$ErrorBody` "No lab table of this host by that id (or the gateway forgot it)"
pub(crate) async fn status(
    State(state): State<Shared>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<LabStatus>, Failure> {
    let host = crate::authed(&state, &headers).await?;
    lab_host(&state, &host)?;
    let running = state.lobby.lock().games.get(&id).map(|g| g.state);
    let book = state.lab.book.lock();
    let entry = book
        .games
        .get(&id)
        .filter(|e| e.host == host)
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such lab table"))?;
    let state = match (&entry.ended, running) {
        (Some(_), _) => "over",
        (None, Some(lobby::LobbyState::Waiting)) => "waiting",
        (None, Some(lobby::LobbyState::Playing)) => "playing",
        (None, Some(lobby::LobbyState::Over) | None) => "gone",
    };
    let first = entry.mirror_of.as_deref().unwrap_or(&id);
    Ok(Json(LabStatus {
        state,
        tag: entry.tag.clone(),
        winners: entry.ended.as_ref().map(|e| e.winners.clone()),
        turn: entry.ended.as_ref().map(|e| e.turn),
        reason: entry.ended.as_ref().map(|e| e.reason.clone()),
        seed: book.settled(first).then(|| entry.seed.to_string()),
    }))
}

#[cfg(test)]
mod tests;
