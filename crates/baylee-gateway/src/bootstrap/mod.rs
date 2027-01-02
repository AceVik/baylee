//! Gateway startup; individual transports remain separate modules.
use super::{
    AppState, Arc, GUESTS_A_DAY_PER_ADDRESS, LARGE_BODIES_PER_ADDRESS, Lobby, Mutex, PathBuf,
    Router, Shared, account, account_routes, admin, admission, announce, archive_replay, art, auth,
    authmode, banlists, blocks, catalog_search, catalog_text, central, chair, challenges,
    connect_catalog, cors, cosmetics, create_game, deck_routes, departure, display_name, engine,
    factsexport, game_cosmetics, game_ws, get, hand_over, health, impressum_url, info, join_game,
    keep, launch, leave_game, list_games, list_replays, list_seats, listen, lobby_stats, lobby_ws,
    metrics, namebook, open_database, pool, poolfacts, post, presence, put, record, recordexport,
    registration, rematch, replay_tape, replays, report, room, routes, seathost, sessions,
    set_ready, set_seat, share_replay, social, source, source_url, spawn_cleanup,
    spawn_session_sweep, spawn_ticket_sweep, start_room, switched_on, take_seat, terms, texts,
    tower, trusted_proxies, validate_the_dev_board, watch_ws, whole_body, write_port_file,
    ws_ticket, wsticket,
};
use crate::connection::{PLAYER_SOCKETS_PER_ADDRESS, Places};
use tracing_subscriber::filter::{FilterExt as _, LevelFilter, filter_fn};
use tracing_subscriber::{Layer as _, layer::SubscriberExt as _, util::SubscriberInitExt as _};
mod router;

#[allow(clippy::too_many_lines)] // one statement per setting and route, read top to bottom
pub(super) async fn run() {
    // The command line first, before a setting is read, the database opened
    // or a port bound: it serves only when it says nothing (`launch.rs`).
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|arg| {
            arg.into_string()
                .unwrap_or_else(|_| launch::refuse("an argument is not UTF-8"))
        })
        .collect();
    match launch::command(&args).unwrap_or_else(|why| launch::refuse(&why)) {
        launch::Command::Serve => crate::supervised::bring_along().await,
        launch::Command::Help => {
            println!("{}", launch::USAGE);
            return;
        }
        // The closed beta's key command (#317) is gone with its keys. Asked
        // for anyway (a wrapper an older deploy installed, a habit), it says
        // so and stops: it never starts a gateway in its place, which would
        // migrate the database the shell names.
        launch::Command::Invite => {
            eprintln!("{}", registration::INVITE_COMMAND_GONE);
            std::process::exit(2);
        }
        // The anonymised export of game records for training and balancing,
        // the operator's and the database's alone.
        launch::Command::Records(rest) => std::process::exit(recordexport::cli(rest).await),
        // The legality facts an AI runner checks its decks against, written
        // on the host for a host that lets no guest read them.
        launch::Command::PoolFacts(rest) => std::process::exit(factsexport::cli(rest).await),
        launch::Command::Schema => {
            crate::schema::print();
            return;
        }
    }
    // Transport diagnostics can reproduce malformed MCP requests and entire
    // WebSocket frames, including private table credentials. Use the
    // gateway's own fixed-cardinality diagnostics for these paths.
    let told = filter_fn(|metadata| {
        !matches!(
            metadata.target().split("::").next(),
            Some("rmcp" | "tungstenite" | "tokio_tungstenite")
        )
    });
    // `RUST_LOG` is for the process' own log, and an administrator may have a part
    // of it say more for a while. What the administrators read has a filter of its
    // own, and is there whatever the operator set.
    let kept = filter_fn(crate::logring::taken).with_max_level_hint(LevelFilter::INFO);
    let (filter, log) = crate::logdetail::LogDetail::new(std::env::var("RUST_LOG").ok());
    let told = filter.and(told.with_max_level_hint(LevelFilter::TRACE));
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::fmt::layer()
                // As the supervisor's: a closed terminal takes no line.
                .log_internal_errors(false)
                .with_filter(told),
        )
        .with(crate::logring::Keeps.with_filter(kept))
        .init();
    // From here on, so that a supervisor that goes while this one starts is
    // noticed.
    let supervised = crate::supervised::Supervised::from_env();
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(launch::DEFAULT_PORT);
    let bind = launch::bind_address(std::env::var("BAYLEE_BIND").ok().as_deref())
        .unwrap_or_else(|why| panic!("{why}"));
    validate_the_dev_board();
    let display_name = display_name(std::env::var("BAYLEE_GATEWAY_NAME").ok().as_deref())
        .unwrap_or_else(|why| panic!("BAYLEE_GATEWAY_NAME: {why}"));
    let source_url = source_url(std::env::var("BAYLEE_SOURCE_URL").ok().as_deref())
        .unwrap_or_else(|why| panic!("BAYLEE_SOURCE_URL: {why}"));
    let impressum_url = impressum_url(std::env::var("BAYLEE_IMPRESSUM_URL").ok().as_deref())
        .unwrap_or_else(|why| panic!("BAYLEE_IMPRESSUM_URL: {why}"));
    let settings = crate::settings::Given::from_env(|name| std::env::var(name).ok())
        .map_or_else(|why| panic!("{why}"), crate::settings::Settings::new);
    let registration =
        registration::Registration::from_env(std::env::var("BAYLEE_REGISTRATION").ok().as_deref())
            .unwrap_or_else(|why| panic!("BAYLEE_REGISTRATION: {why}"));
    let auth_mode = authmode::Setting::from_env(std::env::var("BAYLEE_AUTH_MODE").ok().as_deref())
        .unwrap_or_else(|why| panic!("BAYLEE_AUTH_MODE: {why}"));
    // Where reports go and each account's budget for them, refused as early
    // as the other settings: before the database, a typo stops the start.
    let feedback = report::Feedback::from_env()
        .unwrap_or_else(|why| panic!("reports configuration rejected: {why}"));
    if std::env::var_os("BAYLEE_GUESTS").is_some() {
        tracing::warn!(
            "BAYLEE_GUESTS is read no more: the console or BAYLEE_AUTH_MODE decides who comes in \
             (guests, central or mixed; unset is guests until the gateway is linked to Baylee \
             Central, then central)"
        );
    }
    let ticket_ttl = wsticket::ttl_from_env(std::env::var("BAYLEE_WS_TICKET_SECS").ok().as_deref())
        .unwrap_or_else(|why| panic!("BAYLEE_WS_TICKET_SECS: {why}"));
    let chair_ticket_ttl = wsticket::lifetime_from_env(
        std::env::var("BAYLEE_CHAIR_TICKET_SECS").ok().as_deref(),
        chair::DEFAULT_SECS,
    )
    .unwrap_or_else(|why| panic!("BAYLEE_CHAIR_TICKET_SECS: {why}"));
    let legacy_until =
        wsticket::legacy_from_env(std::env::var("BAYLEE_WS_LEGACY_TOKENS").ok().as_deref())
            .unwrap_or_else(|why| panic!("BAYLEE_WS_LEGACY_TOKENS: {why}"));
    // Live, staging or this machine: a word that is none of them stops the start, before
    // anything is sent anywhere.
    let central = central::Link::from_env()
        .unwrap_or_else(|()| panic!("central bridge configuration rejected"));
    let terms = terms::from_env(std::env::var_os("BAYLEE_TERMS_PATH").as_deref())
        .unwrap_or_else(|why| panic!("BAYLEE_TERMS_PATH: {why}"));
    let admission =
        admission::Hold::from_env(std::env::var("BAYLEE_ADMISSION_HOLD").ok().as_deref())
            .unwrap_or_else(|why| panic!("BAYLEE_ADMISSION_HOLD: {why}"));
    let var = |name: &str| std::env::var(name).ok();
    let console = admin::Settings::from_env(
        var("BAYLEE_ADMIN_TOKEN").as_deref(),
        var("BAYLEE_ADMIN_BIND").as_deref(),
        &[
            var("BAYLEE_AGENT_TOKEN").as_deref(),
            var("BAYLEE_FEEDBACK_TOKEN").as_deref(),
            var("BAYLEE_FEEDBACK_KEY").as_deref(),
        ],
    )
    .unwrap_or_else(|why| panic!("{why}"));
    let mcp_operator = crate::mcp::OperatorSettings::read(
        var("BAYLEE_MCP_OPERATOR_SHA256").as_deref(),
        var("BAYLEE_MCP_OPERATOR_EXPIRES_UNIX").as_deref(),
        console.is_some(),
        &[
            var("BAYLEE_ADMIN_TOKEN").as_deref(),
            var("BAYLEE_AGENT_TOKEN").as_deref(),
            var("BAYLEE_FEEDBACK_TOKEN").as_deref(),
            var("BAYLEE_FEEDBACK_KEY").as_deref(),
            var("BAYLEE_SEATHOST_TOKEN").as_deref(),
            var("BAYLEE_REALM_TOKEN").as_deref(),
            var("BAYLEE_WORLD_TOKEN").as_deref(),
        ],
    )
    .unwrap_or_else(|why| panic!("{why}"));
    let replay_jobs = replays::jobs_from_env(var("BAYLEE_REPLAY_JOBS").as_deref())
        .unwrap_or_else(|why| panic!("BAYLEE_REPLAY_JOBS: {why}"));
    let replay_timeout = replays::timeout_from_env(var("BAYLEE_REPLAY_JOB_SECS").as_deref())
        .unwrap_or_else(|why| panic!("BAYLEE_REPLAY_JOB_SECS: {why}"));
    let social = social::Social::from_env(var("BAYLEE_SOCIAL_KEEP_DAYS").as_deref())
        .unwrap_or_else(|why| panic!("{why}"));
    let hands =
        crate::manage::machine::orders::Hands::from_env(var("BAYLEE_HOST_ORDERS").as_deref())
            .unwrap_or_else(|why| panic!("{why}"));
    let manage = crate::manage::Limits::from_env(
        var("BAYLEE_ADMIN_WATCH").as_deref(),
        var("BAYLEE_ADMIN_WATCH_EVERYTHING").as_deref(),
        var("BAYLEE_ADMIN_ORDERS").as_deref(),
        std::env::var_os(baylee_companions::wire::SUPERVISED_VAR).is_some(),
        hands,
        crate::store_pool(),
    )
    .unwrap_or_else(|why| panic!("{why}"));
    let seathost_token = seathost::token_from_env(
        var("BAYLEE_SEATHOST_TOKEN").as_deref(),
        &[
            var("BAYLEE_AGENT_TOKEN").as_deref(),
            var("BAYLEE_FEEDBACK_TOKEN").as_deref(),
            var("BAYLEE_FEEDBACK_KEY").as_deref(),
            var("BAYLEE_ADMIN_TOKEN").as_deref(),
        ],
    )
    .unwrap_or_else(|why| panic!("{why}"));
    let training = routes::mana::Training::from_env(
        var("BAYLEE_TRAINING_KEY").as_deref(),
        &[
            var("BAYLEE_AGENT_TOKEN").as_deref(),
            var("BAYLEE_FEEDBACK_TOKEN").as_deref(),
            var("BAYLEE_FEEDBACK_KEY").as_deref(),
            var("BAYLEE_ADMIN_TOKEN").as_deref(),
            var("BAYLEE_SEATHOST_TOKEN").as_deref(),
        ],
    )
    .unwrap_or_else(|why| panic!("{why}"));
    let calls = central::Calls::from_env(var).unwrap_or_else(|why| panic!("{why}"));
    let (world, encounters) = crate::world::Hub::from_env().unwrap_or_else(|why| panic!("{why}"));
    let store_path = std::env::var("STORE_PATH")
        .map_or_else(|_| PathBuf::from("gateway-store.json"), PathBuf::from);
    let (db, hold) = open_database(&store_path, supervised.is_some()).await;
    // A version an admin published wins over the file and the default.
    let terms = match baylee_db::terms::current(&db).await {
        Ok(Some(published)) => Some(
            terms::Terms::from_published(published)
                .unwrap_or_else(|why| panic!("published terms of use: {why}")),
        ),
        Ok(None) => terms,
        Err(e) => panic!("published terms of use: {e}"),
    };
    let catalog = connect_catalog(db.clone()).await;
    // Bound after the database and the catalog, and before anything that has
    // to know the port: with `PORT=0` the kernel chooses it (#279), and the
    // address an engine is told to dial back on below must be that one.
    let (listener, address) = listen(bind, port).await;
    let port = address.port();
    let hosted_mcp = crate::hosted_mcp::Hosted::configured(
        std::env::var_os("BAYLEE_MCP_SEAT_HOST"),
        var("BAYLEE_PUBLIC_URL").as_deref(),
        address,
    )
    .unwrap_or_else(|why| panic!("Hosted MCP configuration rejected: {why}"));
    // The admin console's own listener (`admin.rs`), loopback only and
    // bound beside the public one, so a taken port stops the start.
    let console_listener = match &console {
        Some(settings) => Some(admin::bind(settings).await),
        None => None,
    };
    let agent_token = std::env::var("BAYLEE_AGENT_TOKEN")
        .ok()
        .filter(|t| !t.is_empty());
    if agent_token.is_none() {
        tracing::warn!("BAYLEE_AGENT_TOKEN is not set: no agent can connect, so no game can start");
    }
    let trusted = trusted_proxies(&std::env::var("BAYLEE_TRUSTED_PROXIES").unwrap_or_default());
    let (lobby_changed, _) = tokio::sync::broadcast::channel(16);
    let state = Arc::new(AppState {
        hosted_mcp,
        world,
        tower: tower::Tower::from_env(central.endpoint())
            .unwrap_or_else(|()| panic!("Tower host configuration rejected")),
        central,
        central_barrier: tokio::sync::RwLock::new(()),
        db,
        hellos: auth::Gauge::new(engine::HELLOS_PER_ADDRESS),
        sockets: auth::Gauge::new(presence::SOCKETS_PER_HOLDER),
        player_sockets: Places::new(PLAYER_SOCKETS_PER_ADDRESS, &trusted),
        bodies: auth::Gauge::new(LARGE_BODIES_PER_ADDRESS),
        manage,
        watch_tickets: auth::RateLimiter::new(std::time::Duration::from_mins(1), 30),
        deck_shelves: auth::Gauge::new(2),
        shelf_turns: tokio::sync::Semaphore::new(4),
        shelf_verdicts: crate::routes::ShelfVerdicts::default(),
        deck_states: auth::RateLimiter::new(std::time::Duration::from_hours(1), 600),
        search_limiter: auth::RateLimiter::new(std::time::Duration::from_mins(1), 240),
        search_turns: tokio::sync::Semaphore::new(3),
        game_limiter: auth::RateLimiter::new(std::time::Duration::from_hours(1), 120),
        drafts: routes::draft::Host::default(),
        closings: crate::closing::Closings::default(),
        limiter: auth::RateLimiter::new(std::time::Duration::from_secs(300), 10),
        guest_limiter: auth::RateLimiter::new(
            std::time::Duration::from_hours(24),
            GUESTS_A_DAY_PER_ADDRESS,
        ),
        door: crate::door::Tries::default(),
        lobby: Arc::new(Mutex::new(Lobby::default())),
        ranked: crate::ranked::Host::default(),
        challenge_starts: tokio::sync::Mutex::new(()),
        challenge_owner: std::sync::atomic::AtomicBool::new(false),
        // Small: a receiver that falls this far behind is one whose socket is
        // not draining, and the lag is handled by sending it the current
        // listing rather than by replaying what it missed.
        lobby_changed: lobby_changed.clone(),
        departed: tokio::sync::broadcast::channel(16).0,
        sessions: sessions::Book::default(),
        invalidate_limiter: auth::RateLimiter::new(std::time::Duration::from_secs(60), 600),
        token_limiter: auth::RateLimiter::new(std::time::Duration::from_secs(60), 60),
        calls,
        code_door: crate::central::CodeDoor::default(),
        next_cookie: crate::central::NextKey::new().expect("the system gives randomness"),
        agents: Mutex::new(engine::Agents::default()),
        metrics: metrics::Metrics::default(),
        agent_token,
        engine_url: std::env::var("BAYLEE_ENGINE_URL")
            .unwrap_or_else(|_| launch::engine_url(bind, port)),
        registration,
        auth_mode,
        display_name,
        source_url,
        impressum_url,
        trusted_proxies: trusted,
        catalog,
        texts: texts::TextCache::default(),
        pool_facts: poolfacts::PoolFactsCache::default(),
        official_lists: banlists::OfficialLists::default(),
        bans: crate::bans::route::Cache::default(),
        art: Arc::new(art::ArtCache::from_env()),
        deck_images: Arc::new(cosmetics::Store::from_env()),
        feedback,
        record_flushes: record::Flushes::default(),
        training,
        keeper: keep::Keeper::default(),
        tickets: wsticket::Tickets::new(ticket_ttl),
        legacy_until,
        chair_tickets: wsticket::Tickets::new(chair_ticket_ttl),
        chair_limiter: auth::RateLimiter::new(chair::LIMIT_WINDOW, chair::LIMIT_TRIES),
        chair_tickets_enabled: switched_on(std::env::var("BAYLEE_CHAIR_TICKETS").ok().as_deref()),
        lab: crate::lab::Lab::from_env(),
        names: namebook::NameBook::default(),
        presence: presence::Presence::with_notifier(lobby_changed),
        settings,
        started_at: auth::now_secs(),
        terms: terms::Book::new(terms),
        seathosts: Mutex::new(seathost::Registry::default()),
        seathost_token,
        seathost_bridge_url: std::env::var("BAYLEE_SEATHOST_BRIDGE_URL")
            .ok()
            .filter(|url| !url.trim().is_empty())
            .unwrap_or_else(|| format!("http://127.0.0.1:{port}")),
        admission,
        maintenance: crate::maintenance::Maintenance::default(),
        upkeep: crate::manage::upkeep::Upkeep::default(),
        log,
        board: crate::announce::Board::default(),
        blocks: blocks::Blocks::default(),
        replay_jobs: replays::Jobs::new(replay_jobs, replay_timeout),
        social,
        supervised,
        staging_client: Mutex::default(),
        hold,
    });
    crate::engine::execution::follow_release(&state);
    // Before serving: a deck holding a blocked card must not slip into the
    // first game after a restart.
    state
        .blocks
        .reload(&state.db)
        .await
        .unwrap_or_else(|e| panic!("card blocks: {e}"));
    blocks::spawn_refresh(state.clone());
    // Before serving, and before what they switch is started.
    state
        .settings
        .restore(&state.db)
        .await
        .unwrap_or_else(|e| panic!("settings: {e}"));
    state
        .social
        .turn(state.settings.on(crate::settings::Switch::Chat));
    crate::maintenance::start(&state)
        .await
        .unwrap_or_else(|e| panic!("maintenance: {e}"));
    // Before serving: every check of a Highlander deck reads this list.
    crate::bans::update::start(&state).await;
    crate::cardtable::start(&state);
    // Before serving, so it is done by the time anybody can upload (#301).
    account::sweep_pictures(&state).await;
    // The running games kept before a restart, back in the lobby and waiting
    // for their engines, before the writer that keeps them starts.
    // Before anybody is answered: a player who came back to a kept ranked game
    // first would be told that it is gone, and Central would end the match.
    keep::restore(&state).await;
    keep::spawn(state.clone());
    spawn_cleanup(state.clone());
    // A stop stores the running games' records first (`record::flush_on_stop`).
    record::flush_on_stop(state.clone());
    spawn_ticket_sweep(state.clone());
    spawn_session_sweep(state.clone());
    central::spawn_local_check(state.clone());
    metrics::spawn(state.clone());
    crate::logring::spawn(state.clone());
    crate::alerts::spawn(state.clone());
    presence::spawn(state.clone());
    presence::spawn_days(state.clone());
    crate::fill::spawn(state.clone());
    crate::tallies::spawn(state.clone());
    crate::metrics::spawn_answer_times(state.clone());
    if let Err(e) = state.board.reload(&state.db).await {
        tracing::warn!("announcements: could not read them: {e}");
    }
    crate::announce::spawn_refresh(state.clone());
    // A pasted token's link first: whether Central's sign-in reaches this
    // gateway depends on it.
    central::restore(&state).await;
    central::spawn_token_file(state.clone());
    central::spawn_sync(state.clone());
    central::spawn_calls(state.clone(), bind, port);
    central::spawn_web_play_look(state.clone());
    state
        .auth_mode
        .restore(&state.db)
        .await
        .unwrap_or_else(|e| panic!("auth mode: {e}"));
    let mode = state.auth_mode();
    if mode.central() && !state.connected() {
        tracing::warn!(
            mode = mode.as_str(),
            "this gateway takes Baylee Central's accounts and is not connected to Central \
             (a token pasted into the console or in BAYLEE_CENTRAL_TOKEN_FILE, or \
             BAYLEE_CENTRAL_CONFIG_FILE): no Central sign-in reaches it yet, so it lets in {}; \
             allow guests in the console or with BAYLEE_AUTH_MODE, or connect it",
            if mode.guests() {
                "guests only"
            } else {
                "nobody"
            }
        );
    }
    let _central_heartbeat = central::Heartbeat::start(state.clone());
    let _tower_heartbeat = tower::Heartbeat::start(state.clone());
    let _ranked_host = crate::ranked::worker(state.clone());
    encounters.start(&state);
    let _challenge_delivery = challenges::start_delivery(state.clone());
    central::spawn_terms_publisher(state.clone());
    social::sweep::sweep(&state).await;
    social::presence::spawn(state.clone());
    if let (Some(settings), Some((listener, admin_port))) = (&console, console_listener) {
        admin::serve(listener, state.clone(), settings, mcp_operator);
        // Before `BAYLEE_PORT_FILE`, which says the gateway is up: whoever
        // waits for that finds this one written too.
        if let Some(path) = std::env::var_os("BAYLEE_ADMIN_PORT_FILE") {
            write_port_file(std::path::Path::new(&path), admin_port)
                .unwrap_or_else(|e| panic!("BAYLEE_ADMIN_PORT_FILE {}: {e}", path.display()));
        }
    }

    let app = router::build(&state);

    #[cfg(unix)]
    if let Some(path) = unix_socket() {
        crate::serve_unix(&path, app.clone());
    }
    state.central.bound(port);
    announce(address);
    crate::supervised::start(&state, port);
    crate::routes::watch_staging_client(&state);
    crate::parts::start(state.clone());
    axum::serve(
        crate::connection::Accepting(listener),
        crate::connection::serving(app),
    )
    .await
    .expect("gateway serves");
}

/// Where the gateway listens on a unix socket: where the operator says, else,
/// for a gateway that has a supervisor, in the directory both share.
#[cfg(unix)]
fn unix_socket() -> Option<PathBuf> {
    let named = |name| std::env::var_os(name).filter(|value| !value.is_empty());
    named("BAYLEE_UNIX_SOCKET").map(PathBuf::from).or_else(|| {
        named(baylee_companions::wire::SUPERVISED_VAR)
            .map(|run| baylee_companions::wire::socket(std::path::Path::new(&run)))
    })
}
