//! The lobby listing, as one account sees it.

use super::LobbyStats;
use crate::announce::{Announcement, TableLine};
use crate::closing::ClosedTable;
use crate::{
    ErrorBody, HeaderMap, Json, Query, Serialize, Shared, State, StatusCode, authed, lobby,
};

/// The whole listing as one account sees it.
///
/// @description Every table the lobby lists, as the caller sees it.
/// @openapi
#[derive(Serialize)]
pub(crate) struct LobbyListing {
    // In key order: the bytes the `json!` it replaced wrote (serde_json sorts keys).
    /// @description What this gateway's administration tells everybody now, the
    /// newest first; absent for nothing. A client shows each id once, and
    /// counts down to a maintenance.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    announcements: Vec<Announcement>,
    /// @description Whether any engine agent is connected, so whether a
    /// game can start at all: without one the lobby still lists rooms, and
    /// opening or starting a game answers `503`.
    agents_available: bool,
    /// @description The waiting rooms and drafts an administrator closed
    /// within the last two minutes while the caller sat there, with the reason;
    /// absent for none. A client says each once and holds that chair no more.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    closed: Vec<ClosedTable>,
    /// @description The tables: rooms waiting for players and games being
    /// played. A finished game is in no listing.
    games: Vec<lobby::LobbyTable>,
    /// @description What the administration said to the tables the caller sat
    /// at within the last two minutes, the oldest first; absent for nothing. A
    /// client shows each id once.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    lines: Vec<TableLine>,
}

/// One page of the listing, searched and counted.
///
/// @description One page of the lobby, as the caller sees it: rooms still
/// waiting first, then the newest, the id breaking a tie, so paging never
/// hands a table out twice. `GET /lobby/ws` pushes the same object on every
/// change.
/// @openapi
#[derive(Serialize)]
pub(crate) struct LobbyPage {
    // In key order: the bytes the `json!` it replaced wrote (serde_json sorts keys).
    #[serde(flatten)]
    listing: LobbyListing,
    /// @description How many tables a page holds (1 to 100).
    limit: usize,
    /// @description How many matching tables were skipped before this page.
    offset: usize,
    /// @description The newest release this gateway knows of, when that is
    /// newer than its own; absent otherwise. A client looks for its update.
    #[serde(skip_serializing_if = "Option::is_none")]
    release: Option<String>,
    /// @description Three exact numbers for the lobby's header (`players_online`,
    /// `tables_waiting`, `games_running`), pushed with every page so a client
    /// watching `GET /lobby/ws` never needs to poll `GET /lobby/stats`.
    stats: LobbyStats,
    /// @description How many tables the search matched, over every page.
    total: usize,
    /// @description The release this gateway runs, e.g. `0.5.4`. A client older
    /// than that looks for its update.
    version: &'static str,
}

/// The lobby listing as one account sees it, whole.
///
/// What the mutating routes answer with: a player who just arranged a chair
/// is looking at one room, not at a page of the lobby, and handing them back
/// a page would make the room they are in vanish from their own screen if it
/// happened to fall off the end of it.
pub(crate) async fn listing(state: &Shared, account_id: &str) -> LobbyListing {
    let names = seated_names(state).await;
    let agents_available = state.agents.lock().any_connected();
    let lobby = state.lobby.lock();
    LobbyListing {
        announcements: state.board.announced(),
        agents_available,
        closed: state.closings.of(account_id),
        games: lobby.tables(account_id, &names),
        lines: state.board.lines(account_id),
    }
}

/// The newest release this gateway knows of, when it is newer than its own.
///
/// What its supervisor found; none where nobody looks after its updates. A
/// change of it moves the lobby (`supervised::start`), which pushes it to
/// every client, at a table too.
fn known_release(state: &Shared) -> Option<String> {
    if state.central.endpoint() == &baylee_account::Endpoint::staging() {
        return state.staging_client.lock().clone();
    }
    crate::parts::update(state)?.available
}

/// A hint only. The client fetches the signed index itself and neither
/// asks this gateway for a URL nor trusts a signature supplied by it.
pub(crate) fn watch_staging_client(state: &Shared) {
    if state.central.endpoint() != &baylee_account::Endpoint::staging() {
        return;
    }
    let weak = std::sync::Arc::downgrade(state);
    tokio::spawn(async move {
        use tokio::io::AsyncReadExt as _;
        while let Some(state) = weak.upgrade() {
            let mut bytes = Vec::new();
            if let Ok(file) =
                tokio::fs::File::open("/var/lib/baylee-staging/desktop/index.json").await
                && file.take(16 * 1024).read_to_end(&mut bytes).await.is_ok()
                && let Some(version) = staging_hint(&bytes)
            {
                let mut last = state.staging_client.lock();
                if last.as_ref() != Some(&version) {
                    *last = Some(version);
                    drop(last);
                    state.lobby_moved();
                }
            }
            drop(state);
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
        }
    });
}

fn staging_hint(bytes: &[u8]) -> Option<String> {
    let value: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    let version = value.get("index")?.get("version")?.as_str()?;
    let rest = version.strip_prefix("0.0.0-staging.")?;
    rest.strip_suffix(".dev-control")
        .unwrap_or(rest)
        .parse::<u64>()
        .ok()?;
    (version.len() <= 48).then(|| version.to_owned())
}

#[test]
fn only_a_staging_build_is_a_desktop_hint() {
    for version in [
        "0.0.0-staging.12",
        "0.0.0-staging.13.dev-control",
        "1.0.0",
        "elsewhere",
    ] {
        let body = serde_json::json!({"index": {"version": version}}).to_string();
        assert_eq!(
            staging_hint(body.as_bytes()).is_some(),
            version.contains("staging")
        );
    }
    assert_eq!(staging_hint(b"{"), None);
}

/// One page of the listing, searched and counted.
pub(crate) async fn lobby_page(
    state: &Shared,
    account_id: &str,
    query: &lobby::LobbyQuery,
) -> LobbyPage {
    let names = seated_names(state).await;
    // Whether a game could start at all: with no agent connected the lobby
    // still lists rooms, and creating or starting one answers 503. Said here
    // so a client can say so first, and pushed again whenever it changes.
    let agents_available = state.agents.lock().any_connected();
    let lobby = state.lobby.lock();
    let (games, total) = lobby.page(account_id, &names, query);
    let closed = state.closings.of(account_id);
    drop(lobby);
    LobbyPage {
        listing: LobbyListing {
            announcements: state.board.announced(),
            agents_available,
            closed,
            games,
            lines: state.board.lines(account_id),
        },
        limit: query.page(),
        offset: query.offset,
        release: known_release(state),
        stats: super::current_stats(state),
        total,
        version: baylee_build::VERSION,
    }
}

/// [`lobby_page`] as JSON, for the lobby feed (`GET /lobby/ws`), which
/// sends it as text. Nothing in it can fail to serialise (every key is a
/// string), so `null` is never sent.
pub(crate) async fn listing_page(
    state: &Shared,
    account_id: &str,
    query: &lobby::LobbyQuery,
) -> serde_json::Value {
    serde_json::to_value(lobby_page(state, account_id, query).await).unwrap_or_default()
}

/// Display names for every account sitting at a visible table.
///
/// The lobby guard is taken, read and dropped before the database is asked
/// anything, and that order is now load-bearing rather than tidy: a
/// `parking_lot` guard held across an `.await` makes the whole future
/// `!Send`, which axum refuses to accept as a handler. The ordering was
/// already right — it is the reason this conversion was small.
///
/// Read through the name book (`namebook.rs`): one query for the accounts that
/// sat down since the last render, and none at all when nobody did.
pub(crate) async fn seated_names(state: &Shared) -> std::sync::Arc<crate::namebook::Names> {
    let wanted = state.lobby.lock().seated_accounts();
    state.names.names(&state.db, wanted).await
}

/// The lobby, searched and paged.
///
/// @route GET /lobby/games
/// @scope public
/// @summary The lobby, searched and paged
/// @description One page of the tables this gateway lists: rooms waiting
/// for players and games being played, each described completely (its
/// chairs, who sits in them, what they brought, the pace). A client with no
/// lobby socket polls this; `GET /lobby/ws` pushes the same page on every
/// change.
/// @tag Lobby
/// @security bearer
/// @insert `SessionRefusals`
/// @query-params `$LobbyQuery`
pub(crate) async fn list_games(
    State(state): State<Shared>,
    headers: HeaderMap,
    Query(query): Query<lobby::LobbyQuery>,
) -> Result<Json<LobbyPage>, (StatusCode, Json<ErrorBody>)> {
    let account_id = authed(&state, &headers).await?;
    Ok(Json(lobby_page(&state, &account_id, &query).await))
}

/// The authenticated account's resumable chairs. No public query, names,
/// decks, account IDs or credentials are accepted or returned.
///
/// @route GET /lobby/seats
/// @scope public
/// @summary Your chairs you may take back
/// @description The chairs the caller holds at running games and waiting
/// rooms, at most 32, running games first, then the newest. Each is taken
/// back with `POST /lobby/games/{id}/seat`. A rematch chair not yet claimed
/// is not one.
/// @tag Lobby
/// @security bearer
/// @insert `SessionRefusals`
pub(crate) async fn list_seats(
    State(state): State<Shared>,
    headers: HeaderMap,
) -> Result<Json<ResumableSeats>, (StatusCode, Json<ErrorBody>)> {
    let account_id = authed(&state, &headers).await?;
    Ok(Json(ResumableSeats {
        seats: state.lobby.lock().resumable(&account_id),
    }))
}

/// `GET /lobby/seats`.
/// @openapi
#[derive(Serialize)]
pub(crate) struct ResumableSeats {
    /// @description The caller's chairs, running games first, then the
    /// newest.
    seats: Vec<lobby::ResumableSeat>,
}
