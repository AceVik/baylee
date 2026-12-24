//! A made-up gateway for the harness's pictures and measurements (`/seed
//! {"manage":40}`): its answers go in by the door the gateway's do, and
//! nothing is asked of anybody.

use super::{Page, Said, Tab, Trouble, take};
use serde_json::json;

/// What `/seed` asks for here.
#[cfg(feature = "dev-control")]
#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct Asked {
    /// So many players at a made-up gateway.
    manage: usize,
    /// What [`page`] takes as `spec`: `"games"`.
    manage_tab: String,
}

/// Stands the page as `/seed`'s `body` asks, if it does.
#[cfg(feature = "dev-control")]
pub(crate) fn administer(body: &str, standing: Option<&mut Page>) {
    if let (Ok(asked), Some(standing)) = (serde_json::from_str::<Asked>(body), standing)
        && asked.manage > 0
    {
        page(standing, asked.manage.min(5_000), &asked.manage_tab);
    }
}

const NAMES: [&str; 12] = [
    "Ada", "Bram", "Cleo", "Dov", "Edda", "Finn", "Gwen", "Hale", "Iris", "Jory", "Kaia", "Levi",
];
const TABLES: [&str; 6] = [
    "Forest night",
    "Quick one",
    "Commander evening",
    "New deck",
    "Best of three",
    "Learning the ropes",
];

/// Stands the page with `players` people at half as many games. `spec` may
/// name a tab, `gateway` for the smaller role, `unwatched` for a gateway where
/// no game is followed unseen, and `ended` for a right that is over.
#[allow(clippy::cast_precision_loss)] // made-up measurements
#[allow(clippy::too_many_lines)] // one made-up answer after another
pub(super) fn page(page: &mut Page, players: usize, spec: &str) {
    let handle = |n: usize| format!("{}#{:04}", NAMES[n % NAMES.len()], 1000 + n);
    let games = players / 3;
    let people: Vec<_> = (0..players)
        .map(|n| {
            let at = (n < games * 2).then(|| format!("game-{}", n / 2));
            json!({
                "id": format!("player-{n}"), "handle": handle(n), "guest": n % 7 == 3,
                "in_lobby": at.is_none(), "playing": at, "waiting": null,
                "watching": if at.is_none() && n % 4 == 0 { json!(["game-0"]) } else { json!([]) },
                "since": format!("2026-12-22T{:02}:{:02}:00Z", 9 + n % 9, n * 7 % 60),
            })
        })
        .collect();
    let kinds = ["room", "ranked", "room", "adventure", "room", "tower"];
    let tables: Vec<_> = (0..games)
        .map(|n| {
            let kind = kinds[n % kinds.len()];
            let seat = |s: usize| {
                if kind == "ranked" {
                    json!({"kind": "human", "account_id": format!("ranked/{n}/{s}")})
                } else {
                    json!({"kind": "human", "player": handle(n * 2 + s)})
                }
            };
            json!({
                "id": format!("game-{n}"), "name": TABLES[n % TABLES.len()], "state": "playing",
                "kind": kind, "created_at": "", "spectators": u32::from(n == 0),
                "started_at": format!("2026-12-22T{:02}:{:02}:00Z", 15 + n % 3, n * 11 % 60),
                "seats": [seat(0), seat(1)],
            })
        })
        .collect();
    // What waits: a room with a free chair, a rematch and a draft.
    let mut tables = tables;
    let seated = |s: usize| json!({"kind": "human", "player": handle(s), "format": "modern"});
    let free = json!({"kind": "human"});
    let house = json!({"kind": "ai", "ai": "steady"});
    let model = json!({"kind": "human", "bridge": "LLM-Merlin"});
    for (id, name, kind, state, seats) in [
        (
            "room",
            "Kitchen table",
            "room",
            "waiting",
            json!([seated(0), model, house, free]),
        ),
        (
            "rematch",
            "",
            "room",
            "waiting",
            json!([seated(1), {"kind": "human", "player": "Wanderer-of-the-Long-Road#4821"}]),
        ),
        (
            "draft",
            "A Friday draft whose name is as long as a table may have it",
            "draft",
            "drafting",
            json!([seated(3), {"kind": "ai"}]),
        ),
        ("lab", "Lab table", "lab", "waiting", json!([house, free])),
    ] {
        tables.push(json!({
            "id": id, "name": name, "state": state, "kind": kind,
            "host": seats[0]["player"].clone(), "seats": seats,
            "locked": id == "room", "rematch": id == "rematch",
            "opens": (id == "draft").then_some("Dominaria United"),
            "formats": if id == "room" { json!(["commander"]) } else { json!([]) },
            "created_at": "2026-12-22T17:48:00Z",
        }));
    }
    let off = spec.split_whitespace().any(|word| word == "unwatched");
    let bars: Vec<_> = (0..games)
        .map(|n| {
            let watch = match n % 6 {
                _ if off => json!("switched_off"),
                2 => json!("before_update"),
                3 | 5 => json!("own_rules"),
                _ => json!(null),
            };
            let close = match n {
                4 => json!("seated"),
                _ if matches!(n % 6, 3 | 5) => json!("own_rules"),
                _ => json!(null),
            };
            json!({"id": format!("game-{n}"), "watch": watch, "close": close})
        })
        .collect();
    let bars: Vec<_> = bars
        .into_iter()
        .chain(["room", "rematch", "draft", "lab"].map(|id| {
            let close = (id == "lab").then_some("not_playing");
            json!({"id": id, "watch": "not_playing", "close": close})
        }))
        .collect();
    let live = json!({
        "at": "2026-12-22T18:00:00Z", "players": people, "tables": tables, "acts": bars,
        "agents": [{"name": "engine-1", "local": true, "capacity": 64, "games": games,
                    "cores": 8, "cpu": 0.31, "mem_total": 33_554_432_000_u64,
                    "mem_used": 9_800_000_000_u64}],
    });
    let overview = json!({
        "role": if spec.split_whitespace().any(|word| word == "gateway") { "gateway" } else { "central" },
        "stats": {
            "gateway": {"name": "Baylee Test Gateway",
                        "build": {"version": "0.4.3", "commit": ""}, "uptime_secs": 273_000},
            "accounts": {"registered": 1284, "created": {"today_utc": 7, "last_7d": 61}},
            "guests": {"live": 19},
            "online": {"players": players, "in_lobby": players - games * 2, "seated": games * 2},
            "games": {"running": games, "waiting": 3,
                      "started": {"today_utc": 96, "last_7d": 702},
                      "finished_since": {"today_utc": 88, "last_7d": 660}},
            "agents": {"connected": 1, "capacity": 64, "games": games},
        },
    });
    let wave = |at: usize, low: f64, high: f64| {
        let slow = (at as f64 / 90.0).sin() * 0.5 + 0.5;
        let fast = (at as f64 / 11.0).sin() * 0.5 + 0.5;
        low + (high - low) * (slow * 0.7 + fast * 0.3)
    };
    let column =
        |low: f64, high: f64| -> Vec<f64> { (0..720).map(|at| wave(at, low, high)).collect() };
    let used: Vec<_> = (0..games)
        .map(|n| {
            json!({"game_id": format!("game-{n}"), "pid": n, "cpu": wave(n * 50, 0.01, 0.4),
                   "rss": 90_000_000 + n * 7_300_000})
        })
        .collect();
    let passed: Vec<_> = (0..games)
        .map(|n| {
            json!({"game_id": format!("game-{n}"), "frames": 2.0, "bytes": 900.0,
                   "answer_ms": wave(n * 70, 2.0, 60.0)})
        })
        .collect();
    let metrics = json!({
        "keep": 720, "cores": 8,
        "host": {"mem_total": 33_554_432_000_u64, "disk_total": 512_000_000_000_u64,
                 "db_size": 1_430_000_000_u64},
        "now": {
            "cpu": 0.34, "mem_used": 12_400_000_000_u64, "disk_used": 148_000_000_000_u64,
            "net_in": 214_000.0, "net_out": 1_630_000.0, "sockets": players * 3,
            "requests": 6.4, "frames": 38.0, "gateway_cpu": 0.07,
            "gateway_rss": 184_000_000_u64, "db_ms": 0.8, "db_busy": 1, "answer_ms": 11.0,
            "games": used, "relay": passed,
        },
        "history": {
            "at": (0..720_u64).map(|n| 1_790_000_000 + n * 5).collect::<Vec<_>>(),
            "cpu": column(0.12, 0.62), "mem_used": column(9.0e9, 14.0e9),
            "gateway_cpu": column(0.02, 0.11), "gateway_rss": column(1.5e8, 1.9e8),
            "db_ms": column(0.4, 1.6), "answer_ms": column(4.0, 31.0),
        },
    });
    page.open();
    page.tab = match spec.split_whitespace().next() {
        Some("players") => Tab::Players,
        Some("games") => Tab::Games,
        Some("server") => Tab::Server,
        Some("gateways") => Tab::Gateways,
        _ => Tab::Overview,
    };
    let gateways = ["Baylee Test Gateway", "Northern Lights", "Quiet Corner"]
        .iter()
        .enumerate()
        .map(|(n, name)| baylee_account::ListedGateway {
            name: (*name).to_owned(),
            origin: format!("https://gateway-{n}.example"),
            version: "0.4.3".into(),
            online: n != 2,
            activity: (n == 0).then(|| baylee_account::gateway::GatewayActivity {
                players: u32::try_from(players).unwrap_or(0),
                playing: u32::try_from(games * 2).unwrap_or(0),
                tables: 3,
                games: u32::try_from(games).unwrap_or(0),
            }),
        })
        .collect();
    let mut hear = |said: Said| take(page, None, 0.0, said);
    if let (Ok(overview), Ok(live), Ok(metrics)) = (
        serde_json::from_value(overview),
        serde_json::from_value(live),
        serde_json::from_value(metrics),
    ) {
        hear(Said::Overview(Box::new(overview)));
        hear(Said::Live(Box::new(live)));
        hear(Said::Metrics(Box::new(metrics)));
        hear(Said::Gateways(gateways));
    }
    if spec.contains("ended") {
        hear(Said::Failed(super::What::Live, Trouble::RightEnded));
    }
}
