//! Existing route/middleware order, extracted without behavior changes.
use super::{
    Router, Shared, account_routes, archive_replay, art, banlists, catalog_search, catalog_text,
    central, chair, challenges, cors, cosmetics, create_game, deck_routes, departure, engine,
    game_cosmetics, game_ws, get, hand_over, health, info, join_game, leave_game, list_games,
    list_replays, list_seats, lobby_stats, lobby_ws, metrics, pool, poolfacts, post, put, rematch,
    replay_tape, report, room, routes, seathost, set_ready, set_seat, share_replay, social, source,
    start_room, take_seat, tower, watch_ws, whole_body, ws_ticket,
};

fn discovery() -> Router<Shared> {
    Router::new()
        .route("/health", get(health))
        .route("/source", get(source))
        .route("/info", get(info))
}

fn lobby_tables() -> Router<Shared> {
    Router::new()
        .route("/lobby/games", get(list_games).post(create_game))
        .route(
            "/lobby/draft",
            get(routes::draft::list_drafts)
                .post(routes::draft::change_draft)
                .layer(axum::extract::DefaultBodyLimit::max(64 * 1024)),
        )
        .route("/lobby/draft/sets", get(routes::draft::list_sets))
        .route("/lobby/draft/{id}/standings", get(routes::draft::standings))
}

/// Replays (`docs/protocol/replays.md` §"Replays"): the games an account sat
/// at, and one of them played again as a tape.
fn replays() -> Router<Shared> {
    Router::new()
        .route("/replays", get(list_replays))
        .route(
            "/replays/{game}/links",
            post(routes::create_replay_link).layer(axum::extract::DefaultBodyLimit::max(32)),
        )
        .route("/replay-links", get(routes::list_replay_links))
        .route(
            "/replay-links/{id}",
            axum::routing::delete(routes::revoke_replay_link),
        )
        .route(
            "/replay-links/tape",
            post(routes::linked_tape).layer(axum::extract::DefaultBodyLimit::max(48)),
        )
        .route("/players/{handle}/replays", get(routes::player_replays))
        .route(
            "/players/{handle}/replays/{game}/tape",
            post(routes::player_replay_tape),
        )
        .route("/replays/{game}/tape", post(replay_tape))
        .route("/replays/{game}/share", put(share_replay))
        .route("/replays/{game}/archived", put(archive_replay))
}

/// A table that is made and waits for its players: who sits where, the start,
/// and the way out.
fn rooms() -> Router<Shared> {
    Router::new()
        .route("/lobby/games/{id}/join", post(join_game))
        .route("/lobby/games/{id}/configure", post(room::configure))
        .route(
            "/lobby/games/{id}/list",
            get(routes::room_list::read).post(routes::room_list::choose),
        )
        .route("/lobby/games/{id}/seat", post(take_seat))
        .route("/lobby/games/{id}/seats/{seat}", post(set_seat))
        .route("/lobby/games/{id}/seating", post(routes::seating::change))
        .route(
            "/lobby/games/{id}/team-name",
            post(routes::seating::rename_team),
        )
        .route("/lobby/games/{id}/ready", post(set_ready))
        .route("/lobby/games/{id}/start", post(start_room))
        .route("/lobby/games/{id}/host", post(hand_over))
        .route("/lobby/games/{id}/leave", post(leave_game))
        .route(
            "/lobby/games/{id}/remove",
            post(routes::remove_player::remove_player).layer(axum::extract::DefaultBodyLimit::max(
                routes::remove_player::MAX_BODY,
            )),
        )
        .route("/lobby/games/{id}/rematch", post(rematch))
}

/// Every socket a player opens but the Adventure's, which its own routes hold.
fn player_sockets(state: &Shared) -> Router<Shared> {
    use crate::connection::{LISTENER, SEAT, SOCIAL, players};
    let places = &state.player_sockets;
    let seat = Router::new().route("/games/{id}/ws", get(game_ws));
    let social = Router::new().route("/social/ws", get(social::socket::social_ws));
    let listeners = Router::new()
        .route("/lobby/ws", get(lobby_ws))
        .route("/games/{id}/watch", get(watch_ws));
    players(places, SEAT, seat)
        .merge(players(places, SOCIAL, social))
        .merge(players(places, LISTENER, listeners))
}

/// Everything the public port answers.
///
/// The administration stands beside the CORS layer, not under it: no page may
/// read an answer of it or be told that it could ask (`manage.rs`). The public
/// router is merged into it, not the other way round, because axum then keeps
/// the public router's answer to a path nobody has.
pub(super) fn build(state: &Shared) -> Router {
    manage_routes(state).merge(public(state))
}

fn public(state: &Shared) -> Router {
    discovery()
        .merge(account_routes())
        .merge(deck_routes())
        .merge(banlists::routes())
        .merge(report::routes())
        .merge(report::direct::routes())
        .merge(routes::mana::routes())
        .merge(social::routes::routes())
        .merge(player_sockets(state))
        .merge(lobby_tables())
        .route("/lab/tables", post(crate::lab::create))
        .route("/lab/tables/{id}", get(crate::lab::status))
        .route("/challenges/{attempt}/play", post(challenges::play))
        .route(
            "/v1/advent/complete",
            post(routes::advent::complete).layer(axum::extract::DefaultBodyLimit::max(64 * 1024)),
        )
        .route(
            "/ranked/{match_id}/play",
            post(crate::ranked::play).layer(axum::extract::DefaultBodyLimit::max(64 * 1024)),
        )
        .route(
            "/ranked/check",
            post(crate::ranked::check::check)
                .layer(axum::extract::DefaultBodyLimit::max(64 * 1024)),
        )
        .route("/tower", get(tower::routes::available))
        .route("/tower/{run}/play", post(tower::routes::play))
        .merge(crate::world::routes(state))
        .route("/lobby/seats", get(list_seats))
        .route("/lobby/stats", get(lobby_stats))
        .merge(replays())
        .route("/lobby/depart", post(departure::depart))
        .merge(rooms())
        .merge(chair_routes())
        .route(
            "/lobby/games/{id}/chairs/{seat}/hosted",
            post(seathost::order).delete(seathost::cancel),
        )
        .route("/lobby/llm-profiles", get(seathost::profiles))
        .route("/seathost/ws", get(seathost::socket))
        .route("/ws-ticket", post(ws_ticket))
        .route("/games/{id}/cosmetics", get(game_cosmetics))
        .route(
            "/games/{id}/event-look",
            post(routes::event_looks::present).layer(axum::extract::DefaultBodyLimit::max(1024)),
        )
        .route(
            "/games/{id}/event-art",
            post(routes::event_looks::art).layer(axum::extract::DefaultBodyLimit::max(1024)),
        )
        // The control and engine planes. Neither carries a player's traffic
        // and neither accepts a player's token; see `engine.rs`.
        .route("/agent/ws", get(engine::agent_ws))
        .route("/engine/ws", get(engine::engine_ws))
        .route("/pool", get(pool::pool))
        .route("/pool/facts", get(poolfacts::pool_facts))
        .route("/printings", get(pool::printings))
        .route("/catalog/text", get(catalog_text))
        .route("/catalog/search", get(catalog_search))
        // Card art, mirrored from Scryfall by printing id for this gateway's
        // own players: a session is required, and it is an id cache rather
        // than a proxy — see `art.rs`.
        .route("/art/{size}/{face}/{a}/{b}/{file}", get(art::art))
        // Axum caps a body at 2 MB by default, which is under a phone
        // photograph. The cap that matters is the one in `cosmetics`,
        // checked again before anything is decoded.
        // The kind rides in the query rather than the path, and not by
        // preference: axum registers a route by its path before it looks at
        // the method, so `/images/{kind}` and `/images/{file}` are the same
        // route wearing two different parameter names, and building the
        // router panics. It panicked at startup, which meant the gateway
        // never served and every end-to-end test in the crate failed
        // with "connection refused" — a message that says nothing about
        // routing. `/images` is the collection and `/images/{file}` is one
        // member of it, which is the shape that had no conflict to resolve.
        .route(
            "/images",
            post(cosmetics::upload).layer(axum::extract::DefaultBodyLimit::max(
                cosmetics::MAX_UPLOAD_BYTES,
            )),
        )
        .route("/images/{id}", get(cosmetics::serve))
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            central::barrier,
        ))
        .merge(central::router())
        .merge(central::call_routes(state))
        // A managed worker calls the public chair endpoints back. It acquires
        // the Central barrier on those requests, never on a proxy request.
        .merge(crate::hosted_mcp::routes())
        // Outside the barrier: a body still on its way holds nothing.
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            whole_body,
        ))
        // Inside the CORS layer, so a preflight is not a request served.
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            metrics::count,
        ))
        .layer(axum::middleware::from_fn(cors))
        .with_state(state.clone())
}

/// The administration's door, with the two layers above that are no
/// browser's business: a body is read whole, a request is counted. Layers of
/// its routes alone: an unknown path is the public router's to answer.
fn manage_routes(state: &Shared) -> Router {
    crate::manage::routes(state)
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            whole_body,
        ))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            metrics::count,
        ))
}

fn chair_routes() -> Router<Shared> {
    Router::new()
        .route("/lobby/games/{id}/chairs/{seat}/ticket", post(chair::mint))
        .route(
            "/lobby/games/{id}/chairs/{seat}/mcp",
            post(chair::reserve_mcp).layer(axum::extract::DefaultBodyLimit::max(512)),
        )
        .route(
            "/lobby/games/{id}/chairs/{seat}/mcp-offer",
            post(chair::offer_mcp).layer(axum::extract::DefaultBodyLimit::max(512)),
        )
        .route(
            "/lobby/games/{id}/chairs/{seat}/redeem",
            post(chair::redeem),
        )
        .route(
            "/lobby/games/{id}/chairs/{seat}/decks",
            post(routes::set_chair_decks).layer(axum::extract::DefaultBodyLimit::max(
                routes::MAX_CHAIR_DECKS_BODY,
            )),
        )
        .route("/lobby/games/{id}/decks", get(routes::read_chair_decks))
        .route("/lobby/games/{id}/chair", get(chair::status))
        .route("/lobby/games/{id}/chair/leave", post(chair::leave))
        .route("/lobby/games/{id}/chair/ready", post(chair::ready))
        .route(
            "/lobby/games/{id}/chair/mcp-deck",
            put(chair::mcp_deck).layer(axum::extract::DefaultBodyLimit::max(256 * 1024)),
        )
        .route(
            "/lobby/games/{id}/chair/mcp-profile",
            put(chair::mcp_profile).layer(axum::extract::DefaultBodyLimit::max(512)),
        )
}
