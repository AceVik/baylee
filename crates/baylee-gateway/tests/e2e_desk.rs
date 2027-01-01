//! Every new administration read, through the public router and the client's
//! wire reader, against the same full store.
use std::time::{Duration, Instant};

use crate::{
    common,
    e2e_administration::{account_of, join, room, soon},
    e2e_manage::{ADMIN, COLLEAGUE, House, PLAYER, SPECTATOR},
};
use baylee_client_core::manage::detail::{GameTimeline, RecordPage, RunningGame};
use serde::de::DeserializeOwned;

use crate::e2e_administration_full::crowd;
use baylee_client_core::manage::search::{Kind, Results};

struct Desk {
    house: House,
    player: String,
    admin: String,
}

impl Desk {
    fn read<T: DeserializeOwned>(&self, path: &str) -> T {
        let bytes = self.get(path);
        serde_json::from_slice(&bytes).unwrap_or_else(|e| panic!("{path}: {e}"))
    }

    fn get(&self, path: &str) -> Vec<u8> {
        for bearer in [None, Some(self.player.as_str())] {
            assert_eq!(self.house.get(bearer, path).0, 401, "{path}");
        }
        let start = Instant::now();
        let (code, headers, bytes) =
            common::http_raw(self.house.port(), "GET", path, Some(&self.admin), "");
        let elapsed = start.elapsed();
        println!("{path} {code} {elapsed:?}");
        assert_eq!(code, 200, "{path}: {}", String::from_utf8_lossy(&bytes));
        assert!(headers.to_lowercase().contains("no-store"));
        assert!(elapsed < Duration::from_secs(1), "{path}: {elapsed:?}");
        bytes
    }

    fn bad(&self, path: &str) {
        assert_eq!(self.house.get(Some(&self.admin), path).0, 400, "{path}");
    }

    async fn game(&self) {
        let agent = common::attach_agent_seeded(&self.house.gw, 42).await;
        let (id, seat) = self.house.game(&self.player, "");
        let path = format!("/manage/games/{id}");
        let mut ws = self.house.at_table(&id, &seat).await;
        crate::e2e_manage::waits_for_the_player(&mut ws).await;
        let live: RunningGame = self.read(&format!("{path}/running"));
        assert_eq!(live.id, id);
        let found: baylee_client_core::manage::search::Results =
            self.read(&format!("/manage/search?q={id}"));
        assert!(
            found
                .hits
                .iter()
                .any(|h| h.id == id && h.kind == baylee_client_core::manage::search::Kind::Running)
        );
        assert!(live.engine && live.active.is_some());
        assert_eq!(live.sockets, [0]);
        assert!(!live.waiting.is_empty());
        for line in live.lines {
            serde_json::from_str::<baylee_view::LogEntry>(&line).unwrap();
        }
        for which in ["record", "tape", "timeline"] {
            assert_eq!(
                self.house
                    .get(Some(&self.admin), &format!("{path}/{which}"))
                    .0,
                409
            );
        }
        crate::e2e_replays::concede_and_wait(&self.house.gw, &id, &seat).await;
        self.bad(&format!("{path}/record?offset=200001"));
        let page: RecordPage = self.read(&format!("{path}/record"));
        assert_eq!(page.lines[0]["kind"], "header");
        assert_eq!(page.lines.last().unwrap()["kind"], "end");
        let timeline: GameTimeline = self.read(&format!("{path}/timeline"));
        assert_eq!(timeline.turns[0].seats.len(), 2);
        assert_eq!(timeline.stop, "end");
        assert_eq!(timeline.tape, format!("{path}/tape"));
        let tape = self.get(&timeline.tape);
        assert_eq!(
            crate::e2e_replays::read_tape(&tape).header.perspective,
            baylee_protocol::tape::Perspective::Public
        );
        let player = self.house.plays(ADMIN);
        let table = room(&self.house, &self.player);
        join(&self.house, &player, &table);
        let colleague = self
            .house
            .stub
            .sign_in_admin(self.house.port(), COLLEAGUE, 0);
        for which in ["record", "tape", "timeline"] {
            let url = format!("{path}/{which}");
            assert_eq!(self.house.get(Some(&self.admin), &url).0, 404, "{which}");
            assert_eq!(
                common::http_raw(self.house.port(), "GET", &url, Some(&colleague), "").0,
                200
            );
        }
        let leave = format!("/lobby/games/{table}/leave");
        assert_eq!(
            common::http(self.house.port(), "POST", &leave, Some(&player), "").0 / 100,
            2
        );
        assert_eq!(
            self.house
                .get(Some(&self.admin), &format!("{path}/record"))
                .0,
            200
        );
        // Even a warm cache must not open a game of the caller's or a ranked game.
        self.house.gw.sql(&format!(
            "UPDATE game_record SET kind = 'ranked' WHERE game_id = '{id}'"
        ));
        for which in ["record", "tape", "timeline"] {
            assert_eq!(
                self.house
                    .get(Some(&self.admin), &format!("{path}/{which}"))
                    .0,
                404
            );
        }
        self.own_game(&player, &colleague).await;
        agent.abort();
    }

    async fn own_game(&self, player: &str, colleague: &str) {
        let (own, seat) = self.house.game(player, "");
        let mut ws = self.house.at_table(&own, &seat).await;
        crate::e2e_manage::waits_for_the_player(&mut ws).await;
        let url = format!("/manage/games/{own}/running");
        soon("the colleague sees progress", || {
            self.house.read(colleague, &url)["active"].as_u64()
        })
        .await;
        withheld(&self.read(&url));
        crate::e2e_replays::concede_and_wait(&self.house.gw, &own, &seat).await;
        for which in ["record", "timeline", "tape"] {
            assert_eq!(
                self.house
                    .get(Some(&self.admin), &format!("/manage/games/{own}/{which}"))
                    .0,
                404
            );
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn full_store() {
    let house = House::everything("desk");
    let db = sea_orm::Database::connect(house.gw.database_url())
        .await
        .unwrap();
    let made = crowd::Crowd {
        games: 5_000,
        accounts: 125,
        days: 92,
        cards: 500,
    };
    crowd::fill(&db, time::OffsetDateTime::now_utc(), made)
        .await
        .unwrap();
    let desk = Desk {
        player: house.plays(PLAYER),
        admin: house.admin(),
        house,
    };
    desk.game().await;
    let config: baylee_client_core::manage::configuration::Configuration =
        desk.read("/manage/configuration");
    for row in &config.rows {
        assert!(
            config
                .toml
                .contains(&format!("{} = \"{}\"", row.name, row.value))
        );
        if row.masked {
            assert!(matches!(row.value.as_str(), "set" | "not set"));
        }
    }
    let pool = config
        .rows
        .iter()
        .find(|r| r.name == "BAYLEE_DB_POOL")
        .unwrap();
    assert_eq!(pool.source, "environment");
    assert_eq!(pool.value, "2");
    assert!(!config.toml.contains("postgresql://"));
    desk.house.gw.sql("INSERT INTO log_line (at, level, part, said) SELECT now() - n * interval '1 second', 2, 'desk', 'retry task=backup' FROM generate_series(1,5010) n");
    let query = "part=desk&level=warn&find=RETRY&after=0&from=1";
    let log: baylee_client_core::manage::log::Log = desk.read(&format!("/manage/log?{query}"));
    assert_eq!(log.lines.len(), 100);
    assert_eq!(log.lines[0].values["task"], "backup");
    assert_eq!(log.lines[0].message, "retry");
    assert!(log.lines[0].cursor < log.cursor.unwrap());
    let file = desk.get(&format!("/manage/log/download?{query}"));
    assert_eq!(std::str::from_utf8(&file).unwrap().lines().count(), 5000);
    let errors: baylee_client_core::manage::log::Errors =
        desk.read("/manage/errors?days=7&hourly=true");
    assert_eq!(errors.steps, 168);
    desk.bad("/manage/log/download?after=-1");
    desk.bad("/manage/log?from=2&until=1");
    desk.activity();
    let found: Results = desk.read("/manage/search?q=Crowd");
    for kind in [Kind::Player, Kind::Finished] {
        assert_eq!(found.hits.iter().filter(|h| h.kind == kind).count(), 8);
    }
    desk.bad("/manage/search?q=");
    desk.bad(&format!("/manage/search?q={}", "x".repeat(65)));
    let db: baylee_client_core::manage::database::Detail = desk.read("/manage/database/detail");
    assert!(db.bytes > 0 && db.tables.len() > 10);
    assert!(
        db.readings
            .iter()
            .any(|r| r.series == "migration" && r.amount > 0)
    );
    assert!(
        db.tables
            .iter()
            .any(|t| t.table == "game_record" && t.index_bytes > 0)
    );
    desk.ranges();
    desk.orders();
    let resources: baylee_client_core::manage::machine::Resources =
        desk.read("/manage/machine/resources?days=90");
    assert!(resources.current.first().is_some_and(|p| p.game.is_none()));
    desk.bad("/manage/machine/resources?days=91");
    desk.bad("/manage/machine/resources?game=");
}

/// Exercise the real sampler, quarter boundary and database writer.
/// The gateway checks for the end of the quarter once a minute.
#[test]
#[ignore = "waits for the next real quarter of an hour"]
fn the_gateway_writes_its_own_quarters() {
    let house = House::new("desk_quarter");
    let started = Instant::now();
    let written = "SELECT count(*) FROM machine_quarter
        WHERE what IN ('gateway.rss','gateway.open_files')
        AND value>0 AND extract(epoch FROM at)::bigint % 900=0";
    while house.gw.scalar(written) < 2 {
        assert!(started.elapsed() < Duration::from_mins(17));
        std::thread::sleep(Duration::from_secs(5));
    }
    let admin = house.admin();
    let result = house.read(&admin, "/manage/machine/resources?days=90");
    for what in ["gateway.rss", "gateway.open_files"] {
        assert!(
            result["daily"].as_array().unwrap().iter().any(|r| {
                r["what"] == what && r["mean"].as_f64().is_some_and(|mean| mean > 0.0)
            }),
            "{what}"
        );
    }
}

impl Desk {
    fn orders(&self) {
        use baylee_client_core::manage::ordered::Orders;
        self.house.gw.sql("INSERT INTO audit(admin,door,action,object,value,done,was,became) VALUES ('ops','console','limit.set','tables','40',true,'20','40')");
        let rows: Orders =
            self.read("/manage/orders?who=ops&what=limit.set&from=1&until=4102444800");
        assert_eq!(rows.orders.len(), 1);
        assert_eq!(rows.orders[0].was.as_deref(), Some("20"));
        assert_eq!(rows.orders[0].became.as_deref(), Some("40"));
        self.bad("/manage/orders?from=2&until=1");
    }
}

impl Desk {
    fn ranges(&self) {
        let day = time::OffsetDateTime::now_utc().date();
        let url = format!(
            "/manage/statistics/range?from={}&until={day}",
            day - time::Duration::days(39)
        );
        let data: baylee_client_core::manage::range::Counts = self.read(&url);
        assert_eq!(
            data.before_from,
            (day - time::Duration::days(79)).to_string()
        );
        for current in [true, false] {
            for name in [
                "all", "format", "hour", "weekday", "type", "kind", "card", "model", "house",
            ] {
                assert!(
                    data.rows
                        .iter()
                        .any(|r| r.current == current && r.series == name && r.n > 0),
                    "{name} {current}"
                );
            }
        }
        let csv = self.get(&format!("{url}&csv=true"));
        assert_eq!(
            std::str::from_utf8(&csv).unwrap().lines().count(),
            1 + data.rows.len()
        );
        self.bad("/manage/statistics/range?from=2025-01-01&until=2026-02-05");
        self.bad("/manage/statistics/range?from=2026-02-29&until=2026-03-01");
    }
}

impl Desk {
    fn activity(&self) {
        use baylee_client_core::manage::players::{Activity, PlayerPage};
        let players: PlayerPage = self.read("/manage/players?q=Crowd");
        let id = &players.players[0].id;
        let path = format!("/manage/players/{id}/activity");
        self.house.gw.sql(&format!("INSERT INTO account_ban(account_id,banned_by,reason,banned_at) SELECT '{id}', 'test','ended',now()-n*interval '1 day' FROM generate_series(1,21) n"));
        let row: Activity = self.read(&path);
        assert!(row.groups.iter().any(|g| g.by == "hour" && g.games > 0));
        assert_eq!(row.bans.len(), 20);
        let page: Activity = self.read(&format!("{path}?before={}", row.next.unwrap()));
        assert_eq!(page.bans.len(), 1);
        self.bad("/manage/games?result=lost");
    }
}

/// Two years of games and 2,000 distinct cards per day. Populate the
/// background sums before timing uncached requests over the public router.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "fills 300,000 games"]
async fn two_years_of_games() {
    use sea_orm::ConnectionTrait as _;
    let house = House::new("desk_ranges");
    let db = sea_orm::Database::connect(house.gw.database_url())
        .await
        .unwrap();
    let now = time::OffsetDateTime::now_utc();
    let crowd = crowd::Crowd {
        games: 300_000,
        accounts: 7_500,
        days: 730,
        cards: 2_000,
    };
    crowd::fill(&db, now, crowd).await.unwrap();
    while baylee_db::manage::range::step(&db).await.unwrap() {}
    db.execute_unprepared("ANALYZE game_record, range_day, first_play")
        .await
        .unwrap();
    let admin = house.admin();
    let until = now.date();
    for days in [1, 30, 365] {
        let from = until - time::Duration::days(days - 1);
        let path = format!("/manage/statistics/range?from={from}&until={until}");
        let start = Instant::now();
        let (status, _, bytes) = common::http_raw(house.port(), "GET", &path, Some(&admin), "");
        let elapsed = start.elapsed();
        assert_eq!(status, 200);
        let data: baylee_client_core::manage::range::Counts =
            serde_json::from_slice(&bytes).unwrap();
        println!(
            "{days} days, {} rows, {} bytes, {elapsed:?}",
            data.rows.len(),
            bytes.len()
        );
        assert!(!data.more && data.rows.iter().any(|r| r.series == "all" && r.n > 0));
        if days == 365 {
            assert!(data.rows.iter().any(|r| r.series == "return_30" && r.n > 0));
        }
        assert!(
            elapsed < Duration::from_millis(500),
            "{days} days took {elapsed:?}"
        );
    }
}

fn withheld(live: &RunningGame) {
    assert!(live.engine);
    assert_eq!((live.active, live.turn, live.actions), (None, None, None));
    assert!(live.first.is_none() && live.lines.is_empty() && live.life.is_none());
    assert!(live.waiting.is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn ranked_progress_is_private() {
    let house = House::everything("desk_ranked");
    let (_, game, (agent, mut seats)) = crate::e2e_manage::ranked(&house).await;
    let [first, second] = seats.as_mut_slice() else {
        panic!("a ranked duel has two players");
    };
    crate::e2e_ranked::ready_and_asked(first, second).await;
    let admin = house.admin();
    let path = format!("/manage/games/{game}/running");
    let result = house.read(&admin, &path);
    withheld(&serde_json::from_value(result).unwrap());
    agent.abort();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn every_route_with_each_watch_switch_off() {
    for (watch, everything) in [("off", "on"), ("on", "off"), ("off", "off")] {
        let house = House::with(
            "desk_switches",
            &[
                ("BAYLEE_ADMIN_WATCH", watch.into()),
                ("BAYLEE_ADMIN_WATCH_EVERYTHING", everything.into()),
            ],
        );
        let desk = Desk {
            player: house.plays(PLAYER),
            admin: house.admin(),
            house,
        };
        let agent = common::attach_agent_seeded(&desk.house.gw, 42).await;
        let (game, seat) = desk.house.game(&desk.player, "");
        let mut ws = desk.house.at_table(&game, &seat).await;
        crate::e2e_manage::waits_for_the_player(&mut ws).await;
        let path = format!("/manage/games/{game}");
        let live: RunningGame = desk.read(&format!("{path}/running"));
        if watch == "off" {
            withheld(&live);
        } else {
            assert!(live.active.is_some() && live.life.is_some());
            assert!(live.waiting.is_empty());
        }
        crate::e2e_replays::concede_and_wait(&desk.house.gw, &game, &seat).await;
        for which in ["record", "tape", "timeline"] {
            let url = format!("{path}/{which}");
            if watch == "off" || which == "record" {
                assert_eq!(desk.house.get(Some(&desk.admin), &url).0, 404, "{url}");
            } else {
                assert!(!desk.get(&url).is_empty());
            }
        }
        let id = account_of(&desk.house, &desk.player);
        for url in [
            "/manage/configuration",
            "/manage/search?q=card",
            "/manage/database/detail",
            "/manage/log?after=0",
            "/manage/log/download?after=0",
            "/manage/errors?hourly=true&days=7",
            "/manage/machine/resources?days=1",
            &format!("/manage/players/{id}/activity"),
            &format!("/manage/orders?player={id}"),
            &format!("/manage/games?player={id}&result=lost"),
        ] {
            desk.get(url);
        }
        let url = "/manage/statistics/range?from=2025-01-01&until=2025-01-02";
        let data: baylee_client_core::manage::range::Counts = desk.read(url);
        assert_eq!(data.listed_from, if everything == "on" { 1 } else { 5 });
        assert!(!desk.get(&format!("{url}&csv=true")).is_empty());
        agent.abort();
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn hidden_teams_never_discloses_the_deal_but_traitor_follows_the_switch() {
    use baylee_core::preset::{HiddenTeamsSettings, SpecialGameType, TraitorSettings};
    for everything in ["on", "off"] {
        let house = House::with(
            "desk_roles",
            &[("BAYLEE_ADMIN_WATCH_EVERYTHING", everything.into())],
        );
        let _player = house.plays(PLAYER);
        let admin = house.admin();
        let agent = common::attach_agent(&house.gw).await;
        for (seats, kind) in [
            (5, SpecialGameType::Traitor(TraitorSettings::default())),
            (
                6,
                SpecialGameType::HiddenTeams(HiddenTeamsSettings {
                    sizes: vec![2, 2, 2],
                    top_cards: 10,
                }),
            ),
        ] {
            let game = crate::e2e_replays::role_game(&house.gw, &house.stub, PLAYER, seats, kind);
            let id = Box::pin(game).await;
            let path = format!("/manage/games/{id}");
            let timeline = house.read(&admin, &format!("{path}/timeline"));
            assert_eq!(timeline["stop"], "end");
            let (code, body) = house.get(Some(&admin), &format!("{path}/record"));
            if seats == 5 && everything == "on" {
                assert_eq!(code, 200);
                let page: RecordPage = serde_json::from_str(&body).unwrap();
                assert_eq!(
                    page.lines[0]["preset"]["seats"].as_array().unwrap().len(),
                    seats
                );
                assert_eq!(page.lines.last().unwrap()["kind"], "end");
            } else {
                assert_eq!(code, 404);
                assert!(!body.contains("preset"));
            }
        }
        agent.abort();
    }
}

#[test]
fn filters_select_the_named_players_games_and_orders() {
    use baylee_client_core::manage::{games::GamePage, ordered::Orders};
    let house = House::new("desk_filters");
    let [a, b, c] = [PLAYER, SPECTATOR, COLLEAGUE].map(|key| account_of(&house, &house.plays(key)));
    let desk = Desk {
        player: house.plays(PLAYER),
        admin: house.admin(),
        house,
    };
    let ids = [(); 6].map(|()| uuid::Uuid::now_v7().to_string());
    for (i, (kind, first, second, winners, reason)) in [
        ("room", &a, &b, "'{0}'", "'Conceded'"),
        ("room", &a, &c, "'{1}'", "'Conceded'"),
        ("room", &b, &a, "'{}'", "'Draw'"),
        ("room", &b, &a, "NULL", "NULL"),
        ("room", &b, &c, "'{1}'", "'Conceded'"),
        ("ranked", &a, &b, "'{1}'", "'Conceded'"),
    ]
    .into_iter()
    .enumerate()
    {
        let id = &ids[i];
        let end = if reason == "NULL" { "NULL" } else { "now()" };
        desk.house.gw.sql(&format!(
            "WITH game AS (INSERT INTO game_record(game_id,kind,started_at,ended_at,winners,end_reason)
             VALUES ('{id}','{kind}',now()-interval '{i} hours',{end},{winners},{reason}) RETURNING game_id)
             INSERT INTO game_record_seat(game_id,seat,account_id,seated)
             SELECT game_id,0,'{first}'::uuid,'person' FROM game UNION ALL
             SELECT game_id,1,'{second}'::uuid,'person' FROM game"
        ));
    }
    let games = |query: &str| {
        let page: GamePage = desk.read(&format!("/manage/games?{query}"));
        page.games.into_iter().map(|g| g.id).collect::<Vec<_>>()
    };
    assert_eq!(games(&format!("player={a}")), ids[..4]);
    assert_eq!(
        games(&format!("player={a}&against={b}")),
        [ids[0].clone(), ids[2].clone(), ids[3].clone()]
    );
    for (i, result) in ["won", "lost", "drawn", "unfinished"]
        .into_iter()
        .enumerate()
    {
        assert_eq!(games(&format!("player={a}&result={result}")), ids[i..=i]);
    }
    assert!(games(&format!("player={a}&result=lost&against={b}")).is_empty());
    assert_eq!(
        games(&format!("player={b}&against={a}&result=lost")),
        ids[..1]
    );
    desk.house.gw.sql(&format!(
        "INSERT INTO audit(admin,door,action,object,value) VALUES
        ('ops','console','account.ban','{a}',NULL),('ops','console','account.ban','{b}',NULL),
        ('ops','console','table.remove','table','{a}'),('ops','console','limit.set','tables','40')"
    ));
    let orders: Orders = desk.read(&format!("/manage/orders?player={a}"));
    assert_eq!(orders.orders.len(), 2);
    assert!(
        orders
            .orders
            .iter()
            .all(|row| row.player.as_ref().is_some_and(|p| p.id == a))
    );
    assert!(orders.orders.iter().any(|row| row.action == "table.remove"));
    assert!(orders.orders.iter().any(|row| row.action == "account.ban"));
    desk.bad(&format!("/manage/games?player={a}&against={a}"));
}
