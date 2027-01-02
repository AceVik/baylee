//! What a table is built from: the decks at it, the preset the engine is
//! handed, and the developer's board.

use crate::{
    Deck, ErrorBody, Json, LobbyState, Shared, StatusCode, auth, db_down, engine, err, err_saying,
    expand, lobby, parse_deck_lines, store,
};

/// The most seats a room may have.
///
/// The most seats a room may have — the same eight `GamePreset::validate`
/// allows, so the gateway refuses exactly what the engine would.
pub(crate) const MAX_SEATS: usize = 8;

/// Builds a `LoadedDeck` from a stored deck, to be played. A deck with a card
/// this build cannot play is refused here with every such card named, and this
/// is the one way a deck gets to a table: whoever chose it, whenever it was
/// stored, and whatever client saved it.
pub(crate) fn loaded_deck(
    deck: &Deck,
) -> Result<baylee_cards::decks::LoadedDeck, (StatusCode, Json<ErrorBody>)> {
    let loaded = read_deck(deck)?;
    let missing = loaded.unplayable();
    if missing.is_empty() {
        Ok(loaded)
    } else {
        Err(crate::unplayable::refusal(&deck.name, &missing))
    }
}

/// [`loaded_deck`] for a deck that is only looked at: one with cards this
/// build cannot play reads like any other.
/// Uses the same parser as validation, so counts are already bounded.
pub(crate) fn read_deck(
    deck: &Deck,
) -> Result<baylee_cards::decks::LoadedDeck, (StatusCode, Json<ErrorBody>)> {
    #[cfg(test)]
    tests::READ.with(|read| read.set(read.get() + 1));
    let mut main = expand(&parse_deck_lines(&deck.cards)?);
    let side = expand(&parse_deck_lines(&deck.sideboard)?);
    // The commander is stored by name and resolved here, the same way the
    // rows are — and it is *moved* out of the list rather than copied.
    // `DeckBuilder::set_commander` seats the leader among the rows on
    // purpose (a commander outside the list is a deck nobody meant to
    // build), so what arrives here is a hundred rows with the commander
    // among them. Copying it would make a 101st card that sits in the
    // library and the command zone at once: drawable, and two of a legend.
    //
    // Moving it also keeps its printing. The player picked one for that
    // row, and the card that goes to the command zone is the piece of
    // cardboard they picked. A name that resolves to no row at all — a deck
    // posted straight to the API — still gets its commander, at the
    // registry's reference printing.
    //
    // Each leader in turn, so a deck led by two of them loses both from the
    // library and neither of them twice.
    let commanders = deck
        .commanders
        .iter()
        .filter_map(|name| baylee_cards::decks::known_by_name(name))
        .map(|index| match main.iter().position(|c| c.index == index) {
            Some(at) => main.remove(at),
            None => baylee_cards::decks::DeckCard::plain(index),
        })
        .collect();
    Ok(baylee_cards::decks::LoadedDeck {
        name: deck.name.clone(),
        main,
        sideboard: side,
        commanders,
    })
}

/// Every printing at a table, deduplicated, as the ids the art cache keys on.
///
/// The gateway is the only party that may hold this list whole: a *seat* is
/// entitled to its own deck's printings and earns the rest by seeing the cards,
/// which is why `GameStatic.prints` is a list of holes. Warming from here tells
/// no client anything — it only means the picture is already local by the time
/// the rules let that client ask for it. See `art.rs`.
pub(crate) fn table_prints(preset: &baylee_core::preset::GamePreset) -> Vec<String> {
    // Deduplicated because a deck plays four of a card and the four are one
    // picture — a hundred-card deck is about sixty distinct printings.
    let mut ids: Vec<String> = preset
        .prints
        .iter()
        .map(|p| p.scryfall_id.to_string())
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

/// The acceptance decks, embedded when the gateway is built.
///
/// Not read at run time: a path relative to the working directory made every
/// gateway started anywhere but the repository root (or a directory a deploy
/// had copied the file into) answer an AI seat without a deck with a 500. The
/// decks name cards by the pool compiled into this binary, so the file is part
/// of the build in any case; editing it rebuilds the gateway, as it already
/// rebuilds the client and the seat bridge.
const ACCEPTANCE_DECKS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../data/acceptance-decks.txt"
));

/// The deck an AI seat plays when the host did not give it one.
pub(crate) fn house_deck() -> Result<baylee_cards::decks::LoadedDeck, (StatusCode, Json<ErrorBody>)>
{
    baylee_cards::decks::load_acceptance(ACCEPTANCE_DECKS, "Victory")
        .map_err(|_e| err(StatusCode::INTERNAL_SERVER_ERROR, "house deck missing"))
}

/// The cards this gateway puts on every named seat's battlefield before turn
/// one, read from `BAYLEE_DEV_SEAT_BOARD`, and the hand it deals instead of
/// the opening one, from `BAYLEE_DEV_SEAT_HAND` ([`DEV_ZONES`]).
///
/// Same variable and same parser as the client's offline harness
/// (`baylee_cards::decks::deal_named`) — `0:Reflecting Pool; 1:Reflecting
/// Pool` seats one on each side of a duel — because a board dealt here and a
/// board dealt there have to be the same board or neither is evidence about
/// the other.
///
/// Behind the `dev-table` feature, and not merely behind the variable. A
/// gateway is somebody's server, and one that seats cards from its own
/// environment is a table whose operator can stack it silently; the feature
/// is what keeps those routes out of a build meant to be run for other
/// people. `validate_the_dev_board` refuses to start a gateway whose spec
/// does not resolve, so a failure here is a name that stopped resolving
/// mid-run rather than a typo.
#[cfg(feature = "dev-table")]
pub(crate) fn deal_the_dev_board(
    preset: &mut baylee_core::preset::GamePreset,
) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    for (variable, zone) in DEV_ZONES {
        let Ok(spec) = std::env::var(variable) else {
            continue;
        };
        baylee_cards::decks::deal_named(preset, &spec, zone).map_err(|why| {
            tracing::error!("{variable}: {why}");
            err(
                StatusCode::INTERNAL_SERVER_ERROR,
                "the dev board could not be dealt",
            )
        })?;
    }
    Ok(())
}

/// The variables a `dev-table` gateway deals from, and where to: the board
/// before turn one, and `BAYLEE_DEV_SEAT_HAND`, which **replaces** the
/// opening hand of the seats it names, as in the client's offline harness
/// (`baylee_client_table::host::deal_the_dev_board`). A hosted game with a
/// known hand is what plays the Mana-AI's fixture (#574) into position.
#[cfg(feature = "dev-table")]
const DEV_ZONES: [(&str, baylee_cards::decks::DevZone); 2] = [
    (
        "BAYLEE_DEV_SEAT_BOARD",
        baylee_cards::decks::DevZone::Battlefield,
    ),
    ("BAYLEE_DEV_SEAT_HAND", baylee_cards::decks::DevZone::Hand),
];

/// No board is dealt in a build without the `dev-table` feature.
#[cfg(not(feature = "dev-table"))]
#[expect(
    clippy::unnecessary_wraps,
    reason = "the shape is the feature-gated twin's"
)]
pub(crate) fn deal_the_dev_board(
    _preset: &mut baylee_core::preset::GamePreset,
) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    Ok(())
}

/// Refuses to start on a `BAYLEE_DEV_SEAT_BOARD` or `BAYLEE_DEV_SEAT_HAND`
/// that does not resolve.
///
/// The spec is dealt into a throwaway table of `MAX_SEATS` chairs, which is
/// every name and every seat index the real thing could be asked for — so a
/// typo is a gateway that does not come up, and not a room that refuses to
/// start with two people already sitting at it. `dev-reload` sets the
/// precedent: a development switch that quietly does nothing is worse than
/// one that is loud.
///
/// # Panics
///
/// On a name the registry does not answer to, deliberately.
#[cfg(feature = "dev-table")]
pub(crate) fn validate_the_dev_board() {
    // Eight chairs because `GamePreset::validate` bounds a table at eight,
    // and empty decks because only the names and the seat indices are being
    // resolved here — the real preset is built per room, from real decks.
    let empty = baylee_cards::decks::LoadedDeck {
        name: String::new(),
        main: vec![],
        sideboard: vec![],
        commanders: vec![],
    };
    let chairs = [&empty; 8];
    let mut probe = baylee_cards::decks::preset_for_all(0, &chairs);
    for (variable, zone) in DEV_ZONES {
        let Ok(spec) = std::env::var(variable) else {
            continue;
        };
        if let Err(why) = baylee_cards::decks::deal_named(&mut probe, &spec, zone) {
            panic!("{variable}: {why}");
        }
        tracing::info!("{variable} is set: every game starts with `{spec}` dealt");
    }
}

/// Nothing to validate in a build without the `dev-table` feature.
#[cfg(not(feature = "dev-table"))]
pub(crate) fn validate_the_dev_board() {}

/// The house precon is a Commander deck. Other formats play a mirror
/// match so the house follows the same deck restrictions as its guest.
fn house_uses_precon(deck: &Deck) -> bool {
    deck.format == "commander" && !deck.commanders.is_empty()
}

/// Keep the listing in step with the preset. An unassigned AI chair
/// advertises the gateway's default Commander deck.
pub(super) fn house_seat(deck: &Deck, difficulty: &str) -> lobby::LobbySeat {
    let mut seat = lobby::LobbySeat::open(1);
    seat.kind = lobby::SeatKind::Ai;
    seat.ai = Some(difficulty.to_owned());
    if house_uses_precon(deck) {
        "Victory".clone_into(&mut seat.deck_name);
    } else {
        seat.give_deck(deck.name.clone(), deck.clone());
    }
    seat
}

/// Preset for a human-vs-AI game.
///
/// Neither deck may hold a card blocked on this gateway (`blocks.rs`).
pub(crate) fn ai_preset(
    blocks: &crate::blocks::Blocks,
    deck: &Deck,
    seed: u64,
) -> Result<baylee_core::preset::GamePreset, (StatusCode, Json<ErrorBody>)> {
    let now = time::OffsetDateTime::now_utc();
    let player = loaded_deck(deck)?;
    let precon = house_uses_precon(deck).then(house_deck).transpose()?;
    let house = precon.as_ref().unwrap_or(&player);
    blocks.check_loaded(&player, now)?;
    blocks.check_loaded(house, now)?;
    let mut preset = baylee_cards::decks::preset_for(seed, &player, house);
    deal_the_dev_board(&mut preset)?;
    Ok(preset)
}

/// Refuses a deck that is another account's.
pub(super) fn owned(deck: &Deck, account_id: &str) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    if deck.account_id == account_id {
        Ok(())
    } else {
        Err(err(StatusCode::FORBIDDEN, "not your deck"))
    }
}

/// Looks a deck up and checks it belongs to the account asking for it.
pub(crate) async fn own_deck(
    state: &Shared,
    account_id: &str,
    deck_id: &str,
) -> Result<(String, Deck), (StatusCode, Json<ErrorBody>)> {
    let deck = store::deck(&state.db, deck_id)
        .await
        .map_err(|e| db_down(&e))?
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "no such deck"))?;
    owned(&deck, account_id)?;
    // Told while choosing, not at the start, when everybody waits.
    loaded_deck(&deck)?;
    // A deck holding a blocked card is not chosen for a room here
    // (`blocks.rs`); the player is told which card and why.
    state
        .blocks
        .check_stored(&deck, time::OffsetDateTime::now_utc())?;
    Ok((deck.name.clone(), deck))
}

/// Builds the preset a room's seats add up to.
///
/// The controller is set per seat here and nowhere else: the deck helper
/// presets every chair as an AI, which is right for the print table and wrong
/// for everyone at the table who is a person.
pub(crate) fn room_preset(
    blocks: &crate::blocks::Blocks,
    seats: &[lobby::LobbySeat],
    seed: u64,
) -> Result<baylee_core::preset::GamePreset, (StatusCode, Json<ErrorBody>)> {
    preset_from_seats(blocks, seats, seed, None)
}

fn preset_from_seats(
    blocks: &crate::blocks::Blocks,
    seats: &[lobby::LobbySeat],
    seed: u64,
    shared: Option<&lobby::LobbySeat>,
) -> Result<baylee_core::preset::GamePreset, (StatusCode, Json<ErrorBody>)> {
    let now = time::OffsetDateTime::now_utc();
    let shared = shared.map(lobby::LobbySeat::played).transpose()?;
    let mut loaded = Vec::with_capacity(seats.len());
    for seat in seats {
        let deck = match &shared {
            Some(deck) => std::sync::Arc::clone(deck),
            None => seat.played()?,
        };
        // Every deck at the table, the house's included, is asked again
        // here: a card blocked after a deck was chosen, or after everyone
        // said ready, still keeps the game from starting (`blocks.rs`).
        blocks.check_loaded(&deck, now)?;
        loaded.push(deck);
    }
    let refs: Vec<&baylee_cards::decks::LoadedDeck> = loaded.iter().map(AsRef::as_ref).collect();
    let mut preset = baylee_cards::decks::preset_for_all(seed, &refs);
    for (spec, seat) in preset.seats.iter_mut().zip(seats) {
        spec.controller = match seat.kind {
            // `Open` rather than `Human`: the gateway knows the account, the
            // engine knows only that a person answers for this chair.
            lobby::SeatKind::Human => baylee_core::preset::SeatController::Open,
            lobby::SeatKind::Ai => baylee_core::preset::SeatController::Ai(
                seat.ai
                    .as_deref()
                    .and_then(baylee_core::preset::AIProfile::named)
                    .unwrap_or_default(),
            ),
        };
        spec.team = seat.team;
    }
    deal_the_dev_board(&mut preset)?;
    // The engine refuses a table with only one side on it, and so does the
    // lobby — here rather than at the first state-based action, so the room
    // says why instead of starting a game that is already over.
    if preset.validate().is_err() {
        return Err(err(
            StatusCode::CONFLICT,
            "every seat is on the same team; a game needs at least two sides",
        ));
    }
    Ok(preset)
}

/// Resolves every unresolved physical printing against trusted catalog facts.
pub(crate) async fn hydrate_rules(
    state: &Shared,
    preset: &mut baylee_core::preset::GamePreset,
) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    baylee_cards::print_rules::hydrate_reference(preset)
        .map_err(|why| err_saying(StatusCode::BAD_REQUEST, why))?;
    let mut ids: Vec<String> = preset
        .seats
        .iter()
        .flat_map(|seat| {
            seat.deck
                .iter()
                .chain(&seat.sideboard)
                .chain(&seat.commanders)
                .chain(seat.starting_hand.iter().flatten())
                .chain(&seat.starting_battlefield)
        })
        .filter(|entry| entry.rule_print.is_none())
        .map(|entry| {
            preset.prints[usize::from(entry.print.get())]
                .scryfall_id
                .to_string()
        })
        .collect();
    ids.sort_unstable();
    ids.dedup();
    let facts = match &state.catalog {
        Some(catalog) => catalog.rules_of(&ids).await.map_err(|e| db_down(&e))?,
        None => Vec::new(),
    };
    let facts: std::collections::BTreeMap<_, _> = facts
        .into_iter()
        .map(|fact| (fact.scryfall_id.clone(), fact))
        .collect();
    for seat in &mut preset.seats {
        for entry in seat
            .deck
            .iter_mut()
            .chain(&mut seat.sideboard)
            .chain(&mut seat.commanders)
            .chain(seat.starting_hand.iter_mut().flatten())
            .chain(&mut seat.starting_battlefield)
        {
            baylee_cards::print_rules::validate_choices(entry.card, entry.choices)
                .map_err(|why| err_saying(StatusCode::BAD_REQUEST, why))?;
            if entry.rule_print.is_some() {
                continue;
            }
            let print = &preset.prints[usize::from(entry.print.get())];
            let Some(def) = baylee_cards::by_index(entry.card) else {
                return Err(err(StatusCode::BAD_REQUEST, "unknown rules card"));
            };
            let Some(fact) = facts.get(&print.scryfall_id.to_string()) else {
                return Err(err(
                    StatusCode::BAD_REQUEST,
                    "printing rules metadata is unavailable; refresh the catalog",
                ));
            };
            if fact.oracle_id != def.oracle_id {
                return Err(err(
                    StatusCode::BAD_REQUEST,
                    "printing belongs to another card",
                ));
            }
            let marks: Vec<Option<&str>> = fact.watermarks.iter().map(Option::as_deref).collect();
            entry.rule_print = Some(
                preset
                    .rules
                    .insert(entry.card, &marks, fact.is_un)
                    .map_err(|why| err_saying(StatusCode::BAD_REQUEST, why))?,
            );
        }
    }
    Ok(())
}

/// The preset a room's chairs add up to, under its rules and setup; a lab
/// table's from its own format and seed (`lab.rs`).
fn table_preset(
    blocks: &crate::blocks::Blocks,
    game: &lobby::LobbyGame,
    seed: u64,
) -> Result<baylee_core::preset::GamePreset, (StatusCode, Json<ErrorBody>)> {
    baylee_core::preset::GameType::check_hosted(game.setup.game_type.as_ref())
        .map_err(|why| err(StatusCode::BAD_REQUEST, why))?;
    if let Some(lab) = &game.lab {
        if game.setup.game_type.is_some() || !game.setup.modes.is_none() {
            return Err(err(StatusCode::BAD_REQUEST, "a lab table has fixed rules"));
        }
        return crate::lab::preset(blocks, game, lab);
    }
    let mut preset = if game.setup.modes.same_deck {
        let host = game
            .shared_seat()
            .ok_or_else(|| err(StatusCode::CONFLICT, "the host must choose one deck"))?;
        preset_from_seats(blocks, &game.seats, seed, Some(host))?
    } else {
        room_preset(blocks, &game.seats, seed)?
    };
    preset.house_rules = game.house_rules.clone();
    baylee_cards::decks::apply_room_setup(&mut preset, &game.setup)
        .map_err(|why| err_saying(StatusCode::BAD_REQUEST, why))?;
    if game
        .setup
        .game_type
        .as_ref()
        .is_some_and(baylee_core::preset::SpecialGameType::limits_range)
    {
        // The unassigned house list is public. Do not name a player's
        // choice, including a deck chosen for a house seat.
        for (seat, spec) in game.seats.iter().zip(&preset.seats) {
            if seat.kind == lobby::SeatKind::Ai && !seat.assigned() {
                super::game_types::check_emperor_cards(
                    spec.deck
                        .iter()
                        .chain(&spec.commanders)
                        .chain(&spec.sideboard)
                        .map(|c| c.card),
                )?;
            }
        }
    }
    // This request comes from the host, who may not see other lists.
    if baylee_engine::emperor::unavailable_at_table(&preset, baylee_cards::by_index).is_some() {
        return Err(err(
            StatusCode::BAD_REQUEST,
            "A deck is unavailable with official range.",
        ));
    }
    if !game.setup.modes.is_none() {
        let cards = preset
            .house_rules
            .planar_deck
            .iter()
            .chain(preset.seats.iter().flat_map(|s| &s.starting_battlefield));
        if let Some(block) = blocks
            .among(
                cards.map(|entry| entry.card.get()),
                time::OffsetDateTime::now_utc(),
            )
            .first()
        {
            return Err(crate::blocks::refusal(block, "table setup"));
        }
    }
    preset
        .validate()
        .map_err(|why| err_saying(StatusCode::CONFLICT, why.to_string()))?;
    Ok(preset)
}

/// Check the whole pool so starting the table cannot reveal the draw.
fn hold_emperor_decks(
    preset: &baylee_core::preset::GamePreset,
    decks: &lobby::lineup::Decks,
) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    if preset
        .house_rules
        .game_type
        .as_ref()
        .is_some_and(baylee_core::preset::SpecialGameType::limits_range)
    {
        let cards = decks.iter().flatten().flat_map(|d| {
            d.main
                .iter()
                .chain(&d.sideboard)
                .chain(&d.commanders)
                .map(|c| c.index)
        });
        if baylee_engine::emperor::unavailable(cards, baylee_cards::by_index).is_some() {
            return Err(err(
                StatusCode::BAD_REQUEST,
                "A deck is unavailable with official range.",
            ));
        }
    }
    Ok(())
}

/// Holds every deck of a set up to this gateway's blocks, as [`room_preset`]
/// holds the drawn one, so that a table starts or does not whatever is drawn.
fn hold_the_sets(
    blocks: &crate::blocks::Blocks,
    decks: &lobby::lineup::Decks,
) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    let now = time::OffsetDateTime::now_utc();
    decks
        .iter()
        .filter(|set| set.len() > 1)
        .flatten()
        .try_for_each(|deck| blocks.check_loaded(deck, now))
}

/// Resolves the printings of every deck of a set, for the same reason: one
/// edited since it was chosen may name a printing nobody knows.
async fn know_the_sets(
    state: &Shared,
    decks: &lobby::lineup::Decks,
) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    for set in decks.iter().filter(|set| set.len() > 1) {
        let refs: Vec<_> = set.iter().map(AsRef::as_ref).collect();
        let mut preview = baylee_cards::decks::preset_for_all(0, &refs);
        hydrate_rules(state, &mut preview).await?;
    }
    Ok(())
}

/// A table as its start found it, which is what the start then checks and
/// what the game is built from.
struct Plan {
    lineup: lobby::lineup::Lineup,
    draw: lobby::pool::Draw,
    seed: u64,
    preset: baylee_core::preset::GamePreset,
}

impl Plan {
    /// Draws a deck for every chair with a set and builds what the table then
    /// comes to.
    fn of(
        blocks: &crate::blocks::Blocks,
        game: &mut lobby::LobbyGame,
        seed: u64,
    ) -> Result<Self, (StatusCode, Json<ErrorBody>)> {
        let draw = game.draw_decks(auth::even_index);
        Ok(Self {
            lineup: lobby::lineup::Lineup::of(game),
            preset: game.dealt(&draw, |game| table_preset(blocks, game, seed))?,
            draw,
            seed,
        })
    }

    /// Whether the table is still the one that was planned: every deck a
    /// chair may play is the one that was checked, a chair has a set only if
    /// one was drawn for it, and rules, sides and setup add up to the same.
    fn stands(
        &self,
        blocks: &crate::blocks::Blocks,
        game: &mut lobby::LobbyGame,
    ) -> Result<bool, (StatusCode, Json<ErrorBody>)> {
        if !self.lineup.stands(game) {
            return Ok(false);
        }
        let now = game.dealt(&self.draw, |game| table_preset(blocks, game, self.seed))?;
        Ok(now == self.preset)
    }
}

/// Starts a room whose seats are all settled, for the player at `account`.
///
/// A room used to start itself the moment the last chair became ready, which
/// read well until "ready" stopped meaning "has a deck": a player who picked
/// a deck to look at it was already in a game. Now every chair says it is
/// ready and the host says go, which is two different statements by two
/// different people and needs both.
///
/// Returns whether the game was started. The engine is ordered *outside* the
/// lobby lock, and a failure to order one puts the room back the way it was
/// rather than leaving a table nobody can play at.
///
/// A chair with a set is dealt its deck here (`lobby/pool.rs`): drawn once,
/// before anything is built, and written only with the change to `Playing`.
/// Until then, and again when no engine could be ordered, the room has its
/// sets and no draw, so nobody can read one off a table that is waiting.
///
/// The table is looked at twice under the lock and checked in between: up to
/// 96 decks are held to the list and the blocks then, and no other room waits
/// for it. What changed meanwhile was not checked, so it does not start
/// ([`Plan::stands`]). A start that is refused costs all of this and changes
/// nothing, so an account has [`crate::chair::LIMIT_TRIES`] of them a minute;
/// a lab's tables are opened by accounts the operator names and are not
/// counted.
pub(crate) async fn try_start(
    state: &Shared,
    id: &str,
    account: &str,
) -> Result<bool, (StatusCode, Json<ErrorBody>)> {
    let counted = match state.lobby.lock().games.get(id) {
        Some(game) if game.state == LobbyState::Waiting => game.lab.is_none(),
        _ => return Ok(false),
    };
    if counted && !state.chair_limiter.allow(&format!("start:{account}")) {
        return Err(err(StatusCode::TOO_MANY_REQUESTS, "too many attempts"));
    }
    let seed = auth::new_game_seed();
    let guard = super::room_list::guard(state, id).await?;
    let (lineup, plan) = {
        let mut lobby = state.lobby.lock();
        let Some(game) = lobby.games.get(id) else {
            return Ok(false);
        };
        if game.state != LobbyState::Waiting {
            return Ok(false);
        }
        super::room_list::same_rules(game, guard.as_ref())?;
        if game.all_ready() {
            super::participation::room(&lobby, id)?;
        }
        let Some(game) = lobby.games.get_mut(id) else {
            return Ok(false);
        };
        let ready = game.all_ready();
        let plan = ready
            .then(|| Plan::of(&state.blocks, game, seed))
            .transpose()?;
        (lobby::lineup::Lineup::of(game), plan)
    };
    if plan.is_none() && guard.is_none() {
        return Ok(false);
    }
    let decks = lineup.read()?;
    if let Some(guard) = &guard {
        super::room_list::hold_the_table(guard, &lineup, &decks, |failing| {
            let mut lobby = state.lobby.lock();
            if let Some(game) = lobby.games.get_mut(id)
                && lineup.stands(game)
            {
                game.unready(failing);
            }
            drop(lobby);
            state.lobby_moved();
        })?;
    }
    let Some(plan) = plan else {
        return Ok(false);
    };
    hold_the_sets(&state.blocks, &decks)?;
    hold_emperor_decks(&plan.preset, &decks)?;
    know_the_sets(state, &decks).await?;
    let mut preset = plan.preset.clone();
    hydrate_rules(state, &mut preset).await?;
    let prints = table_prints(&preset);
    {
        let mut lobby = state.lobby.lock();
        // A different waiting room can start during hydration. Recheck every
        // account immediately before the same locked transition to Playing.
        super::participation::room(&lobby, id)?;
        let Some(game) = lobby.games.get_mut(id) else {
            return Ok(false);
        };
        if game.state != LobbyState::Waiting || !game.all_ready() {
            return Ok(false);
        }
        super::room_list::same_rules(game, guard.as_ref())?;
        // Deck rows, per-copy choices, seats and setup must still match the
        // table that was checked outside this lock.
        if !plan.stands(&state.blocks, game)? {
            return Ok(false);
        }
        game.deal(&plan.draw);
        game.preset = Some(preset);
        game.state = LobbyState::Playing;
        game.started_at = Some(auth::now_secs());
        // The versions the decks passed, whatever an edit wrote meanwhile:
        // they stand for this game from here on, and nothing reads them again.
        if let Some(guard) = guard {
            game.rules = guard.frozen();
        }
    }
    // Outside the lobby lock: it spawns a task rather than doing the work, but
    // a mutex held across anything that touches the network is how a lobby
    // route starts waiting on Scryfall.
    state.art.warm(prints);
    if let Err(reason) = engine::start_engine(state, id) {
        if !back_to_waiting(&mut state.lobby.lock(), id) {
            return Err(err(StatusCode::CONFLICT, "this table was closed"));
        }
        tracing::error!(game_id = id, reason, "could not start a game");
        return Err(err(StatusCode::SERVICE_UNAVAILABLE, unavailable(reason)));
    }
    let tell = state.social.invites.lock().close_started(id);
    state.social.tell(tell);
    Ok(true)
}

/// Puts the game `id`, for which no engine was ordered, back among the waiting
/// rooms, and says whether it did: one an administrator closed in between is
/// over and stays so.
fn back_to_waiting(lobby: &mut lobby::Lobby, id: &str) -> bool {
    let game = lobby.games.get_mut(id);
    let Some(game) = game.filter(|game| game.state == LobbyState::Playing) else {
        return false;
    };
    game.state = LobbyState::Waiting;
    game.undeal();
    game.preset = None;
    game.started_at = None;
    true
}

/// What a player is told when no engine was ordered: a deploy's hold, a
/// maintenance and a release that waits say so in their own words, everything
/// else is "no engine available".
pub(crate) fn unavailable(reason: &'static str) -> &'static str {
    if crate::admission::code(reason).is_some() {
        reason
    } else {
        "no engine available"
    }
}

#[cfg(test)]
mod tests;
