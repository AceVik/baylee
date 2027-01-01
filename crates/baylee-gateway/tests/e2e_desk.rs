//! Every new administration read, through the public router and the client's
//! wire reader, against the same full store.
use std::time::{Duration, Instant};

use crate::{
    common,
    e2e_manage::{House, PLAYER},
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
        let player = self.house.plays(crate::e2e_manage::ADMIN);
        let (own, seat) = self.house.game(&player, "");
        crate::e2e_replays::concede_and_wait(&self.house.gw, &own, &seat).await;
        assert_eq!(
            self.house
                .get(Some(&self.admin), &format!("/manage/games/{own}/record"))
                .0,
            404
        );
        agent.abort();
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
    desk.house.gw.sql("INSERT INTO machine_quarter (what,at,value) VALUES ('gateway.anonymous',now()-interval '1 hour',1024)");
    let resources: baylee_client_core::manage::machine::Resources =
        desk.read("/manage/machine/resources?days=90");
    assert!(
        resources
            .daily
            .iter()
            .any(|r| r.what == "gateway.anonymous")
    );
    assert!(resources.current.first().is_some_and(|p| p.game.is_none()));
    desk.bad("/manage/machine/resources?days=91");
    desk.bad("/manage/machine/resources?game=");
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
        use baylee_client_core::manage::{
            games::GamePage,
            ordered::Orders,
            players::{Activity, PlayerPage},
        };
        let players: PlayerPage = self.read("/manage/players?q=Crowd");
        let id = &players.players[0].id;
        let path = format!("/manage/players/{id}/activity");
        self.house.gw.sql(&format!("INSERT INTO account_ban(account_id,banned_by,reason,banned_at) SELECT '{id}', 'test','ended',now()-n*interval '1 day' FROM generate_series(1,21) n"));
        let row: Activity = self.read(&path);
        assert!(row.groups.iter().any(|g| g.by == "hour" && g.games > 0));
        assert_eq!(row.bans.len(), 20);
        let page: Activity = self.read(&format!("{path}?before={}", row.next.unwrap()));
        assert_eq!(page.bans.len(), 1);
        let _: GamePage = self.read(&format!(
            "/manage/games?player={id}&result=lost&kind=room&against={}",
            players.players[1].id
        ));
        let _: Orders = self.read(&format!("/manage/orders?player={id}"));
        self.bad("/manage/games?result=lost");
    }
}
