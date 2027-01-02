//! Only parsed numbers and closed vocabularies can leave the environment.
//! Adding a variable never makes its value readable.

use axum::{Json, Router, extract::State, routing::get};
use serde::Serialize;
use std::fmt::Write as _;

use crate::{
    Shared,
    admin::{Refusal, db_failed},
    settings::{Limit, Switch},
};

pub(super) fn routes() -> Router<Shared> {
    Router::new().route("/manage/configuration", get(configuration))
}

const PUBLIC: &[(&str, &str, &str)] = &[
    ("PORT", "28766", "TCP port requested at startup."),
    ("BAYLEE_DB_POOL", "8", "Connections for gateway requests."),
    ("BAYLEE_REGISTRATION", "open", "Admission of new accounts."),
    (
        "BAYLEE_AUTH_MODE",
        "guests",
        "Identities accepted at sign-in.",
    ),
    (
        "BAYLEE_TOWER_DEVELOPMENT",
        "0",
        "Use the local Tower transport.",
    ),
    ("BAYLEE_REPLAY_JOBS", "4", "Concurrent replay workers."),
    ("BAYLEE_REPLAY_JOB_SECS", "60", "Time allowed for a replay."),
    (
        "BAYLEE_REPORTS_TO",
        "feedback",
        "Service receiving game reports.",
    ),
    (
        "BAYLEE_ADMIN_WATCH",
        "on",
        "Allow administrators to follow games.",
    ),
    (
        "BAYLEE_ADMIN_WATCH_EVERYTHING",
        "off",
        "Allow access to hidden cards.",
    ),
    (
        "BAYLEE_ADMIN_ORDERS",
        "play",
        "Scope of orders from the client.",
    ),
    (
        "BAYLEE_WS_TICKET_SECS",
        "45",
        "Lifetime of a socket ticket.",
    ),
    (
        "BAYLEE_CHAIR_TICKET_SECS",
        "120",
        "Lifetime of a bridge ticket.",
    ),
    ("BAYLEE_CHAIR_TICKETS", "on", "Allow seat bridges."),
    (
        "BAYLEE_WS_LEGACY_TOKENS",
        "off",
        "Legacy socket access is disabled.",
    ),
    (
        "BAYLEE_SOCIAL_KEEP_DAYS",
        "14",
        "Days to hold undelivered chat.",
    ),
    ("BAYLEE_COMPANIONS", "on", "Start companion programs."),
    ("BAYLEE_COMPANION_AGENT", "on", "Start a companion agent."),
    (
        "BAYLEE_RANKED_HOST",
        "on",
        "Offer this gateway for ranked matches.",
    ),
    ("BAYLEE_PACKAGES", "on", "Fetch signed server packages."),
    ("BAYLEE_UPDATES", "install", "How to handle a new release."),
    (
        "BAYLEE_CENTRAL_PULSE",
        "1",
        "Include activity counts in the heartbeat.",
    ),
];

const LIMITS: &[(Limit, &str, &str)] = &[
    (Limit::Guests, "BAYLEE_GUEST_CAP", "Guest accounts at once."),
    (
        Limit::ReportsAnHour,
        "BAYLEE_REPORTS_PER_HOUR",
        "Reports per account per hour.",
    ),
    (
        Limit::ReconnectSecs,
        "BAYLEE_RECONNECT_SECS",
        "Seconds to wait for a lost seat.",
    ),
    (
        Limit::RoomGraceSecs,
        "BAYLEE_ROOM_GRACE_SECS",
        "Seconds to hold a waiting chair.",
    ),
    (Limit::Tables, "tables", "Total tables."),
    (
        Limit::TablesAPlayer,
        "tables_a_player",
        "Rooms one player can hold.",
    ),
    (
        Limit::AiSeatsAPlayer,
        "ai_seats_a_player",
        "AI seats per host.",
    ),
    (
        Limit::RelayedCalls,
        "relayed_calls",
        "Relayed calls at once.",
    ),
];

// Even where several processes share an environment, the gateway can
// attest only to presence here. Never open a named file or parse a URL.
const PRIVATE: &[(&str, &str)] = &[
    ("Directories searched for programs.", "PATH"),
    ("Collector report limit.", "REPORTS_PER_HOUR"),
    (
        "Adventure dialogue provider.",
        "BAYLEE_ADVENTURE_DEEPSEEK_KEY",
    ),
    (
        "Database connection and legacy import.",
        "DATABASE_URL STORE_PATH",
    ),
    (
        "Network binding and trusted proxies.",
        "BAYLEE_BIND BAYLEE_TRUSTED_PROXIES BAYLEE_UNIX_SOCKET BAYLEE_PORT_FILE",
    ),
    (
        "Addresses for relayed calls.",
        "BAYLEE_CALL_RELAY_UDP BAYLEE_CALL_RELAY_UDP_PUBLIC",
    ),
    (
        "Gateway identity and legal notices.",
        "BAYLEE_GATEWAY_NAME BAYLEE_PUBLIC_URL BAYLEE_SOURCE_URL BAYLEE_IMPRESSUM_URL BAYLEE_TERMS_PATH",
    ),
    (
        "Pictures and card data.",
        "BAYLEE_ART_PATH BAYLEE_DECK_IMAGE_PATH BAYLEE_CATALOG_SOURCE",
    ),
    (
        "Link to the Tower authority.",
        "BAYLEE_TOWER_ORIGIN BAYLEE_TOWER_HOST_TOKEN",
    ),
    (
        "Agent and game hosting.",
        "BAYLEE_AGENT_TOKEN BAYLEE_ENGINE_URL BAYLEE_ADMISSION_HOLD BAYLEE_LAB_ACCOUNTS",
    ),
    (
        "Link to Central.",
        "BAYLEE_CENTRAL_CONFIG_FILE BAYLEE_CENTRAL_TOKEN_FILE BAYLEE_CENTRAL_ENDPOINT",
    ),
    (
        "Reporting and training.",
        "BAYLEE_FEEDBACK_URL BAYLEE_FEEDBACK_TOKEN BAYLEE_FEEDBACK_KEY BAYLEE_DIRECT_REPORT_KEY BAYLEE_TRAINING_KEY",
    ),
    (
        "Console and operator access.",
        "BAYLEE_ADMIN_TOKEN BAYLEE_ADMIN_BIND BAYLEE_ADMIN_PORT_FILE BAYLEE_MCP_OPERATOR_SHA256 BAYLEE_MCP_OPERATOR_EXPIRES_UNIX",
    ),
    (
        "Hosted seats.",
        "BAYLEE_SEATHOST_TOKEN BAYLEE_SEATHOST_BRIDGE_URL BAYLEE_MCP_SEAT_HOST",
    ),
    (
        "Backup and host service.",
        "BAYLEE_HOST_ORDERS BAYLEE_BACKUP_STAMP",
    ),
    (
        "Logging and supervision.",
        "RUST_LOG BAYLEE_STATE_DIR STATE_DIRECTORY XDG_STATE_HOME BAYLEE_SUPERVISED BAYLEE_SUPERVISED_STATE BAYLEE_LATER_SCHEMA BAYLEE_LAUNCHED BAYLEE_LAUNCHER_KEYS BAYLEE_LOG_MARK",
    ),
    (
        "Development and test fixtures.",
        "BAYLEE_TEST_PACE BAYLEE_TEST_PACKAGES BAYLEE_DEV_SEAT_BOARD BAYLEE_DEV_SEAT_HAND",
    ),
    (
        "Adventure hosting.",
        "BAYLEE_REALM_TOKEN BAYLEE_WORLD_TOKEN",
    ),
    ("Retired mail settings.", "BAYLEE_MAIL_FROM BAYLEE_SMTP_URL"),
    (
        "Seat agent and bridge settings.",
        "BAYLEE_SEATHOST_NAME BAYLEE_SEATHOST_STATE BAYLEE_SEATHOST_CAPACITY BAYLEE_SEATHOST_BRIDGE_GATEWAY BAYLEE_SEAT_BIN BAYLEE_KEY_STORE BAYLEE_SEAT_CONFIG BAYLEE_SEAT_TOKEN BAYLEE_SEAT",
    ),
    (
        "Agent and engine settings.",
        "BAYLEE_AGENT_CAPACITY BAYLEE_AGENT_NAME BAYLEE_ATTACH_URL BAYLEE_ENGINE_BIN BAYLEE_ENGINE_BINS BAYLEE_ENGINE_BUILD BAYLEE_ENGINE_PUMP_STEPS BAYLEE_ENGINE_TOKEN BAYLEE_TOWER_V2_ENGINE BAYLEE_CHALLENGE_BINARY BAYLEE_CHALLENGE_BRIDGE_TOKEN BAYLEE_FORESIGHT BAYLEE_FORESIGHT_SEARCHES BAYLEE_FORESIGHT_SLOTS BAYLEE_FORESIGHT_WALL_MS BAYLEE_FORESIGHT_WORK",
    ),
    (
        "Feedback service settings.",
        "FEEDBACK_ADMIN_TOKEN FEEDBACK_BIND FEEDBACK_CONTACT_ORIGINS FEEDBACK_DATABASE_URL FEEDBACK_DIRECT_KEY FEEDBACK_GATEWAY_ADMIN_TOKEN FEEDBACK_GATEWAY_ADMIN_URL FEEDBACK_GATEWAY_TOKENS FEEDBACK_IMPRESSUM_BLOB FEEDBACK_IMPRESSUM_KEY FEEDBACK_INTAKE_MIB_PER_HOUR FEEDBACK_INTAKE_PER_HOUR FEEDBACK_POOL FEEDBACK_READ_TOKEN FEEDBACK_TRUSTED_PROXIES FEEDBACK_WEB_DIR BAYLEE_FEEDBACK_ADMIN_PASSWORD BAYLEE_FEEDBACK_PUBLIC_URL BAYLEE_REPORT_PUBLIC_URL",
    ),
    (
        "Client and local worker settings.",
        "BAYLEE_ACCOUNT_LOCAL BAYLEE_ACCOUNT_PAGE BAYLEE_GAME BAYLEE_GATEWAY BAYLEE_CENTRAL_WEB_ORIGIN BAYLEE_CENTRAL_DEV_ENDPOINT BAYLEE_DEV_CLOCK BAYLEE_DEV_DECKS BAYLEE_DEV_GAME_TYPE BAYLEE_DEV_GPU BAYLEE_DEV_LOOKS BAYLEE_DEV_NOW BAYLEE_DEV_PLANE BAYLEE_DEV_PLANE_GAME BAYLEE_DEV_PLANE_PORT BAYLEE_DEV_PLANE_SEATS BAYLEE_DEV_RENDER_THREADS BAYLEE_DEV_SEAT_LIFE BAYLEE_DEV_SEED BAYLEE_DEV_SOUND BAYLEE_DEV_WORLDS BAYLEE_DEV_WORLD_GATEWAY BAYLEE_PLANE_ART BAYLEE_PLANE_PACK BAYLEE_PLANE_SHOTS BAYLEE_PREVIEW_DICE",
    ),
    (
        "Adventure worker settings.",
        "BAYLEE_ADVENTURE_ENV_FILE BAYLEE_ADVENTURE_KEYCHAIN BAYLEE_REALM_LOG BAYLEE_REALM_STORY_MODEL BAYLEE_REALM_STORY_REMOTE_LIMIT BAYLEE_WORLD_CAPACITY BAYLEE_WORLD_CONTENT BAYLEE_WORLD_GATEWAY BAYLEE_WORLD_LOG BAYLEE_TEST_LIVE_DIALOGUE",
    ),
    (
        "Integration and training settings.",
        "BAYLEE_CENTRAL_DEMO BAYLEE_CENTRAL_DEMO_PASSWORD BAYLEE_CENTRAL_TOWER_EVIDENCE BAYLEE_COLLECTOR_ADMIN_TOKEN BAYLEE_EP BAYLEE_REFERENCE_RERECORD BAYLEE_TEST_RULES_REVISION BAYLEE_TRAIN_OPS BAYLEE_WORK_REPORT",
    ),
    (
        "Client test settings.",
        "BAYLEE_E2E_CHALLENGES_LATENCY_MS BAYLEE_E2E_COSMETICS BAYLEE_E2E_DICE_SOUND BAYLEE_E2E_POSTERS_ONLY BAYLEE_E2E_RANKED_FIXTURE BAYLEE_E2E_RANKED_RESULT BAYLEE_E2E_SIZES BAYLEE_E2E_UHD BAYLEE_E2E_VIDEO BAYLEE_E2E_VISTA_FETCH",
    ),
    (
        "Build and release settings.",
        "BAYLEE_BUILD_STAMP BAYLEE_BROWSER BAYLEE_DEPLOY_KEEP_GAMES BAYLEE_DEPLOY_TOWER_ENGINE BAYLEE_FIXTURE_POSTGRES BAYLEE_GATE_ALL BAYLEE_MEDIA_SIGNING_KEY BAYLEE_PG_BIN BAYLEE_SCCACHE CREDENTIALS_DIRECTORY RUNTIME_DIRECTORY XDG_RUNTIME_DIR LD_LIBRARY_PATH",
    ),
];

pub(super) fn names() -> impl Iterator<Item = &'static str> {
    PUBLIC
        .iter()
        .map(|r| r.0)
        .chain(LIMITS.iter().map(|r| r.1))
        .chain(Switch::ALL.map(Switch::variable))
        .chain(PRIVATE.iter().flat_map(|r| r.1.split_whitespace()))
}

/// @openapi
#[derive(Serialize)]
struct Configuration {
    rows: Vec<EffectiveSetting>,
    toml: String,
}

/// @openapi
#[derive(Serialize)]
struct EffectiveSetting {
    name: &'static str,
    value: String,
    source: &'static str,
    default: String,
    description: &'static str,
    masked: bool,
}

fn source(locked: bool, saved: bool) -> &'static str {
    if locked {
        "environment"
    } else if saved {
        "database"
    } else {
        "default"
    }
}

fn word(value: bool) -> &'static str {
    if value { "on" } else { "off" }
}

fn plain(text: &str) -> Option<String> {
    let text = text.trim();
    match text {
        "on" | "off" | "open" | "feedback" | "central" | "play" | "all" | "install" | "tell" => {
            Some(text.to_owned())
        }
        _ => text.parse::<u64>().ok().map(|n| n.to_string()),
    }
}

/// What the environment's `text` comes to where `usual` is the default. What is
/// on by default goes off by three words and by nothing else, as the readers of
/// those switches have it.
fn meant(usual: &str, text: &str) -> Option<String> {
    if matches!(usual, "on" | "open") {
        return matches!(text.trim(), "off" | "0" | "false").then(|| "off".to_owned());
    }
    plain(text)
}

fn public(
    state: &Shared,
    &(name, usual, description): &(&'static str, &'static str, &'static str),
) -> EffectiveSetting {
    let supplied = std::env::var(name).ok().filter(|s| !s.trim().is_empty());
    let mut row = EffectiveSetting {
        name,
        description,
        masked: false,
        default: usual.into(),
        value: supplied
            .as_deref()
            .and_then(|text| meant(usual, text))
            .unwrap_or_else(|| usual.into()),
        source: source(supplied.is_some(), false),
    };
    match name {
        "BAYLEE_AUTH_MODE" => {
            if state.central.meant() {
                row.default = "central".into();
            }
            row.value = state.auth_mode().as_str().into();
            row.source = match state.auth_mode.source().as_str() {
                "console" => "database",
                s => s,
            };
        }
        "BAYLEE_ADMIN_ORDERS" => {
            if crate::parts::update(state).is_some() {
                row.default = "all".into();
            }
            row.value = match state.manage.orders {
                super::Cap::Off => "off",
                super::Cap::Play => "play",
                super::Cap::All => "all",
            }
            .into();
        }
        "BAYLEE_UPDATES" => {
            if let Some(update) = crate::parts::update(state) {
                row.value = super::updates::mode_word(update.mode).into();
                if !update.locked && row.value != row.default {
                    row.source = "file";
                }
            }
        }
        "BAYLEE_CENTRAL_PULSE" => row.value = u8::from(state.central.pulse_enabled()).to_string(),
        "BAYLEE_REPLAY_JOBS" => row.value = state.replay_jobs.max.to_string(),
        "BAYLEE_REPLAY_JOB_SECS" => row.value = state.replay_jobs.timeout.as_secs().to_string(),
        _ => {}
    }
    row
}

fn hidden(name: &'static str, description: &'static str) -> EffectiveSetting {
    let set = std::env::var_os(name).is_some_and(|s| !s.is_empty());
    EffectiveSetting {
        name,
        description,
        masked: true,
        source: source(set, false),
        value: if set { "set" } else { "not set" }.into(),
        default: "not set".into(),
    }
}

/// @route GET /manage/configuration
/// @scope public
/// @operation-id `manage_configuration`
/// @summary Effective gateway configuration and redacted TOML
/// @tag Administration
/// @security bearer
/// @insert `ManageRefusals`
async fn configuration(State(state): State<Shared>) -> Result<Json<Configuration>, Refusal> {
    let read = baylee_db::manage::players::searching(&state.db)
        .await
        .map_err(|e| db_failed(&e))?;
    let saved = baylee_db::manage::settings::all(&read)
        .await
        .map_err(|e| db_failed(&e))?;
    read.commit().await.map_err(|e| db_failed(&e))?;
    let stored = |key: String| saved.iter().any(|r| r.key == key);
    let mut rows: Vec<_> = PUBLIC.iter().map(|item| public(&state, item)).collect();
    for &(limit, name, description) in LIMITS {
        let now = state.settings.limit(limit);
        rows.push(EffectiveSetting {
            name,
            description,
            masked: false,
            value: now.is.unwrap_or_default().to_string(),
            default: limit.range().usual.to_string(),
            source: source(now.locked, stored(limit.row())),
        });
    }
    for switch in Switch::ALL {
        let now = state.settings.switch(switch);
        let description = match switch {
            Switch::Chat => "Enable friends and chat.",
            Switch::CardTable => "Refresh the card catalog.",
            Switch::BanLists => "Refresh format bans.",
            Switch::CallRelay => "Relay calls without a direct way.",
        };
        rows.push(EffectiveSetting {
            name: switch.variable(),
            description,
            masked: false,
            value: word(now.is).into(),
            default: "on".into(),
            source: source(now.locked, stored(switch.row())),
        });
    }
    for &(description, names) in PRIVATE {
        rows.extend(
            names
                .split_whitespace()
                .map(|name| hidden(name, description)),
        );
    }
    for row in &mut rows {
        match row.name {
            "BAYLEE_CENTRAL_CONFIG_FILE" if state.central.fixed_by_file() => row.source = "file",
            "BAYLEE_TERMS_PATH" => {
                if let Some(terms) = state.terms.current() {
                    row.source = match terms.source {
                        crate::terms::Source::Published => "database",
                        crate::terms::Source::File => "file",
                        crate::terms::Source::Default => "default",
                    };
                }
            }
            _ => {}
        }
    }
    rows.sort_by_key(|row| row.name);
    debug_assert_eq!(rows.len(), names().count());
    let mut toml = String::new();
    for row in &rows {
        // Keys are identifiers, values are closed words or decimal numbers.
        let _ = writeln!(
            toml,
            "# {} ({}; default {})\n{} = \"{}\"",
            row.description, row.source, row.default, row.name, row.value
        );
    }
    Ok(Json(Configuration { rows, toml }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_gateway_setting_has_one_disclosure_rule() {
        let doc = include_str!("../../../../docs/dev/environment.md");
        let all: std::collections::BTreeSet<_> = names().collect();
        assert_eq!(names().count(), all.len());
        for key in doc.split('`').skip(1).step_by(2) {
            if key.len() >= 3
                && key
                    .bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
                && key.starts_with(|c: char| c.is_ascii_uppercase())
            {
                assert!(all.contains(key), "classify {key}");
            }
        }
        for key in doc.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
            if (key.starts_with("BAYLEE_") || key.starts_with("FEEDBACK_")) && !key.ends_with('_')
                || matches!(key, "PORT" | "DATABASE_URL" | "STORE_PATH" | "RUST_LOG")
            {
                assert!(all.contains(key), "classify {key}");
            }
        }
        for text in [
            "https://user:pw@example.invalid",
            "/private/file",
            "abc",
            "1\nkey",
        ] {
            assert!(plain(text).is_none());
        }
    }

    /// A gateway closed with `false` is not shown as an open one.
    #[test]
    fn a_switch_is_shown_as_its_own_reader_takes_it() {
        for usual in ["on", "open"] {
            for off in ["off", "0", "false"] {
                assert_eq!(meant(usual, off).as_deref(), Some("off"), "{usual} {off}");
                assert!(baylee_companions::parts::off(Some(off)), "{off}");
                assert_eq!(
                    crate::registration::Registration::from_env(Some(off)),
                    Ok(crate::registration::Registration::Off)
                );
            }
            for stays in ["on", "1", "true", "https://user:pw@example.invalid"] {
                assert_eq!(meant(usual, stays), None, "{usual} {stays}");
            }
        }
        assert_eq!(meant("8", " 12 ").as_deref(), Some("12"));
        assert_eq!(meant("feedback", "central").as_deref(), Some("central"));
        assert_eq!(meant("8", "false"), None);
    }
}
