use super::answers::{Metrics, Sample};
use super::*;
use crate::i18n::Lang;

fn live() -> Live {
    serde_json::from_value(serde_json::json!({
        "at": "2026-12-22T12:00:00Z",
        "players": [
            {"id": "a", "handle": "Zoe#0001", "guest": false, "in_lobby": true,
             "playing": "g1", "waiting": null, "watching": [], "since": "2026-12-22T11:00:00Z"},
            {"id": "b", "handle": "ann#0002", "guest": true, "in_lobby": true,
             "playing": null, "waiting": null, "watching": ["g1"], "since": "2026-12-22T11:59:30Z"},
            {"id": "c", "handle": null, "guest": null, "in_lobby": false,
             "playing": null, "waiting": "g3", "watching": [], "since": null},
            {"id": "d", "handle": "Bo#0003", "guest": false, "in_lobby": true,
             "playing": null, "waiting": null, "watching": [], "since": "2026-12-20T12:00:00Z"}
        ],
        "tables": [
            {"id": "g3", "name": "Waiting room", "state": "waiting", "kind": "room"},
            {"id": "g1", "name": "Forest night", "state": "playing", "kind": "room",
             "started_at": "2026-12-22T11:10:00Z", "spectators": 1,
             "seats": [{"kind": "human", "player": "Zoe#0001", "account_id": "a"},
                       {"kind": "ai", "ai": "sharp"}]},
            {"id": "g2", "name": "Duel", "state": "playing", "kind": "ranked",
             "started_at": "2026-12-22T11:50:00Z",
             "seats": [{"kind": "human", "account_id": "ranked/x"}], "a field of tomorrow": 1}
        ],
        "agents": [],
        "acts": [
            {"id": "g1", "watch": null, "close": null},
            {"id": "g2", "watch": "before_update", "close": "something new"}
        ]
    }))
    .expect("the gateway's answer")
}

fn sample() -> Sample {
    serde_json::from_value(serde_json::json!({
        "cpu": 0.5, "requests": 1.0, "frames": 2.0,
        "games": [{"game_id": "g2", "pid": 1, "cpu": 0.8, "rss": 100},
                  {"game_id": "g1", "pid": 2, "cpu": null, "rss": 300}],
        "relay": [{"game_id": "g1", "frames": 1.0, "bytes": 2.0, "answer_ms": 9.0}]
    }))
    .expect("a sample")
}

fn names(rows: &[PlayerRow]) -> Vec<&str> {
    rows.iter().map(|row| row.name.as_str()).collect()
}

fn ids(rows: &[GameRow]) -> Vec<&str> {
    rows.iter().map(|row| row.id.as_str()).collect()
}

#[test]
fn players_are_found_by_name_and_table_and_sorted_three_ways() {
    let live = live();
    let all = player_rows(&live, "", PlayerSort::Name);
    assert_eq!(names(&all), ["", "ann#0002", "Bo#0003", "Zoe#0001"]);
    assert_eq!(all[3].place, Place::Playing("Forest night".into()));
    assert_eq!(all[1].place, Place::Watching("Forest night".into()));
    assert_eq!(all[0].place, Place::Waiting("Waiting room".into()));
    assert_eq!(all[3].here, Some(3600));
    assert_eq!(all[0].here, None, "only seated: no beginning is known");
    let longest = player_rows(&live, "", PlayerSort::Longest);
    assert_eq!(names(&longest), ["Bo#0003", "Zoe#0001", "ann#0002", ""]);
    let place = player_rows(&live, "", PlayerSort::Place);
    assert_eq!(names(&place), ["Zoe#0001", "ann#0002", "", "Bo#0003"]);
    // Each word has to be found, whatever its case.
    assert_eq!(
        names(&player_rows(&live, "FOREST zoe", PlayerSort::Name)),
        ["Zoe#0001"]
    );
    assert!(player_rows(&live, "nobody", PlayerSort::Name).is_empty());
}

#[test]
fn running_games_carry_what_they_use_and_what_may_be_done() {
    let (live, sample) = (live(), sample());
    let rows = |asked, sort| game_rows(&live, Some(&sample), asked, sort);
    let newest = rows("", GameSort::Newest);
    assert_eq!(ids(&newest), ["g2", "g1"], "a room that waits is no game");
    assert_eq!((newest[1].cpu, newest[1].rss), (None, Some(300)));
    assert_eq!(newest[1].answer_ms, Some(9.0));
    assert_eq!((newest[1].watch, newest[1].close), (None, None));
    assert_eq!(newest[0].watch, Some(Barred::BeforeUpdate));
    // A reason this client does not know still bars.
    assert_eq!(newest[0].close, Some(Barred::OwnRules));
    assert_eq!(ids(&rows("", GameSort::Cpu)), ["g2", "g1"]);
    assert_eq!(ids(&rows("", GameSort::Memory)), ["g1", "g2"]);
    assert_eq!(ids(&rows("", GameSort::Slowest)), ["g1", "g2"]);
    assert_eq!(ids(&rows("zoe", GameSort::Newest)), ["g1"]);
    // A game the gateway said nothing about is offered nothing.
    let mut quiet = live.clone();
    quiet.acts.clear();
    let row = &game_rows(&quiet, None, "", GameSort::Newest)[0];
    assert!(row.watch.is_some() && row.close.is_some() && row.cpu.is_none());
}

fn samples(from: u64, values: &[Option<f64>]) -> Metrics {
    let at: Vec<u64> = (0..values.len() as u64).map(|n| from + n * 5).collect();
    serde_json::from_value(serde_json::json!({
        "keep": 6, "history": {"at": at, "cpu": values, "mem_used": [1, 2]}
    }))
    .expect("metrics")
}

#[test]
fn the_history_takes_only_what_is_new_and_keeps_an_hour() {
    let mut history = History::default();
    assert_eq!(history.since(), None);
    history.take(&samples(100, &[Some(0.1), None, Some(0.3)]));
    assert_eq!(history.since(), Some(110));
    history.take(&samples(105, &[Some(9.0), Some(9.0), Some(0.4)]));
    assert_eq!(history.since(), Some(115));
    assert!(
        (history.most(Column::Cpu) - 0.4).abs() < 1e-9,
        "nothing twice"
    );
    // A bar holds the same samples while newer ones come.
    history.take(&samples(120, &[Some(0.5), Some(0.6), Some(0.7)]));
    let bars = history.bars(Column::Cpu, 3, 6, 1.0);
    assert_eq!(bars.len(), 3);
    assert!(bars[2].is_some_and(|last| (0.6..=0.7).contains(&last)));
    assert!(
        history
            .bars(Column::Database, 3, 6, 1.0)
            .iter()
            .all(Option::is_none)
    );
    assert!(
        history
            .bars(Column::Cpu, 3, 6, 0.0)
            .iter()
            .all(Option::is_none)
    );
}

#[test]
fn numbers_and_reasons_are_said_in_the_readers_language() {
    assert_eq!(say::percent(Lang::En, 0.004), "0.4%");
    assert_eq!(say::percent(Lang::De, 0.004), "0,4\u{a0}%");
    assert_eq!(say::percent(Lang::En, 0.07), "7%");
    assert_eq!(say::percent(Lang::En, 1.234), "123%", "more than one core");
    assert_eq!(say::millis(Lang::De, 3.44), "3,4 ms");
    assert_eq!(say::millis(Lang::En, 120.4), "120 ms");
    assert_eq!(say::bytes(Lang::En, 1_230_000_000), "1.2 GB");
    assert_eq!(
        say::or_unknown(Lang::En, None::<f64>, say::millis),
        "Not measured"
    );
    let live = live();
    assert_eq!(say::sitter(Lang::En, &live.tables[1].seats[0]), "Zoe#0001");
    assert_eq!(
        say::sitter(Lang::En, &live.tables[2].seats[0]),
        "Ranked player"
    );
    for lang in Lang::ALL {
        for why in [
            Barred::SwitchedOff,
            Barred::NotPlaying,
            Barred::Starting,
            Barred::BeforeUpdate,
            Barred::Seated,
            Barred::TwoHosts,
            Barred::OwnRules,
        ] {
            assert!(!say::barred(lang, why).is_empty());
        }
    }
}

#[test]
fn a_server_that_runs_for_weeks_is_said_in_days() {
    let said = |secs| say::duration(Lang::En, secs);
    assert_eq!(said(47 * 3600), "47 h 0 min");
    assert_eq!(said(75 * 3600 + 50 * 60), "3 d 3 h");
    assert_eq!(say::duration(Lang::De, 56 * 86_400), "56 T. 0 Std.");
}
