//! That the figures of the administration's pages are the ones that are there:
//! the machine's against what the machine itself says, the database's against its
//! own, and the time since somebody was last here against rows put into the store
//! (`docs/protocol/orders.md` §"More of the administration from the client").

use crate::e2e_administration::answer;
use crate::e2e_manage::{ADMIN, COLLEAGUE, House};
use baylee_client_core::manage::asks::Question;
use baylee_client_core::manage::database::Database;
use baylee_client_core::manage::log::FaultKind;
use baylee_client_core::manage::server::Server;
use baylee_client_core::manage::today::Today;
use time::format_description::well_known::Rfc3339;
use time::{Duration, OffsetDateTime};

fn unix(at: &str) -> i64 {
    let at = OffsetDateTime::parse(at, &Rfc3339).expect("RFC 3339");
    at.unix_timestamp()
}

/// The quarter of an hour `at` is in, in Unix seconds.
fn quarter(at: OffsetDateTime) -> i64 {
    at.unix_timestamp().div_euclid(900) * 900
}

fn measured(house: &House, rows: &[(&str, i64, f64)]) {
    for (what, at, value) in rows {
        house.gw.sql(&format!(
            "INSERT INTO machine_quarter (what, at, value) \
             VALUES ('{what}', to_timestamp({at}), {value})"
        ));
    }
}

fn close(is: Option<f64>, should: f64) {
    let is = is.expect("a figure");
    assert!(
        (is - should).abs() < 1e-6 * should.abs().max(1.0),
        "{is} {should}"
    );
}

#[cfg(target_os = "linux")]
#[tokio::test(flavor = "multi_thread")]
async fn the_machine_s_figures_are_the_machine_s_own() {
    use baylee_client_core::manage::machine::{Machine, PlaceName};
    let art = tempfile::tempdir().expect("a directory");
    std::fs::create_dir_all(art.path().join("a/b")).expect("made");
    for (name, bytes) in [("one", 3), ("a/two", 40_000), ("a/b/three", 500)] {
        std::fs::write(art.path().join(name), vec![0; bytes]).expect("written");
    }
    let house = House::with(
        "administration_machine",
        &[("BAYLEE_ART_PATH", art.path().display().to_string())],
    );
    let admin = house.admin();
    let machine = crate::e2e_administration::soon("everything was read", || {
        let machine: Machine = answer(&house, &admin, &Question::Machine);
        let read = machine.counted_at.is_some()
            && machine.disks_at.is_some()
            && machine.sensors_at.is_some()
            && !machine.cores.is_empty();
        read.then_some(machine)
    })
    .await;
    let read = |file: &str| std::fs::read_to_string(file).expect(file);
    let cores = read("/proc/stat")
        .lines()
        .filter(|line| line.starts_with("cpu") && !line.starts_with("cpu "))
        .count();
    assert_eq!(machine.cores.len(), cores);
    assert!(
        machine
            .cores
            .iter()
            .all(|share| (0.0..=1.0).contains(share))
    );
    let info = read("/proc/meminfo");
    let kilobytes = |name: &str| -> u64 {
        let line = info.lines().find_map(|line| line.strip_prefix(name));
        let of = line.and_then(|line| line.split_whitespace().nth(1));
        of.and_then(|of| of.parse().ok()).expect(name)
    };
    let memory = machine.memory.expect("its memory");
    assert_eq!(memory.total, kilobytes("MemTotal") * 1024);
    assert_eq!(memory.swap_total, kilobytes("SwapTotal") * 1024);
    let used = (kilobytes("MemTotal") - kilobytes("MemAvailable")) * 1024;
    assert!(
        memory.used.abs_diff(used) < memory.total / 4,
        "{memory:?} {used}"
    );
    let up: u64 = read("/proc/uptime")
        .split('.')
        .next()
        .and_then(|secs| secs.parse().ok())
        .expect("how long it runs");
    let told = machine.uptime_secs.expect("how long it runs");
    assert!(told.abs_diff(up) < 120, "{told} {up}");

    // The disk the system lies on, as `df` says it.
    let df = std::process::Command::new("df")
        .args(["-B1", "--output=size,avail", "/"])
        .output()
        .expect("df");
    let df = String::from_utf8(df.stdout).expect("text");
    let df: Vec<u64> = df
        .lines()
        .nth(1)
        .expect("a line")
        .split_whitespace()
        .map(|of| of.parse().expect("a number"))
        .collect();
    let mut disks = machine.disks.iter();
    let system = disks.find(|disk| disk.places.contains(&PlaceName::System));
    let system = system.expect("the system's disk");
    assert_eq!(system.total, df[0]);
    let near = 32 << 30;
    assert!(
        system.used.abs_diff(df[0] - df[1]) < near,
        "{system:?} {df:?}"
    );

    let mut places = machine.places.iter();
    let kept = places.find(|of| of.place == PlaceName::Art);
    let kept = kept.expect("the pictures' place");
    assert_eq!((kept.bytes, kept.files, kept.whole), (40_503, 3, true));
    for read in [&machine.disks_at, &machine.sensors_at, &machine.counted_at] {
        let read = unix(read.as_deref().expect("a time"));
        assert!((0..120).contains(&(unix(&machine.at) - read)));
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_database_s_figures_are_its_own_and_read_once_a_minute() {
    let house = House::new("administration_database");
    let admin = house.admin();
    house.gw.sql(
        "ALTER TABLE log_line SET (autovacuum_enabled = off); \
         INSERT INTO log_line (at, level, part, said) \
         SELECT now(), 2, 'a', repeat(md5(n::text), 60) FROM generate_series(1, 5000) n",
    );
    let told: Database = answer(&house, &admin, &Question::Database);
    let number = |query: &str| u64::try_from(house.gw.scalar(query)).expect("a count");
    let size = "SELECT pg_total_relation_size('log_line')";
    let largest = &told.tables[0];
    assert_eq!(&*largest.table, "log_line");
    let was = largest.bytes;
    assert!(
        was > 1 << 20 && was.abs_diff(number(size)) < 1 << 16,
        "{was}"
    );
    let tables = "SELECT count(*) FROM pg_tables WHERE schemaname = current_schema()";
    assert_eq!(told.tables_in_all, number(tables));
    let most = "SELECT setting::bigint FROM pg_settings WHERE name = 'max_connections'";
    assert_eq!(told.connections_most, number(most));
    // Other tests write into other schemas of it meanwhile.
    let whole = number("SELECT pg_database_size(current_database())");
    assert!(
        told.size > whole / 2 && told.size < whole * 2,
        "{} {whole}",
        told.size
    );
    let version = number("SELECT current_setting('server_version_num')::bigint / 10000");
    assert!(told.version.starts_with(&version.to_string()), "{told:?}");

    // Whoever asks again within the minute is told the same, and since when.
    house.gw.sql(
        "INSERT INTO log_line (at, level, part, said) \
         SELECT now(), 2, 'a', repeat(md5(n::text), 60) FROM generate_series(1, 5000) n",
    );
    assert!(number(size) > was * 3 / 2);
    let again: Database = answer(&house, &admin, &Question::Database);
    assert_eq!(
        (again.tables[0].bytes, &again.told_at),
        (was, &told.told_at)
    );
    assert!(unix(&again.at) >= unix(told.told_at.as_deref().expect("a time")));
}

#[tokio::test(flavor = "multi_thread")]
async fn the_front_page_tells_what_the_store_has() {
    let house = House::new("administration_today");
    let admin = house.admin();
    let now = OffsetDateTime::now_utc();
    let day = quarter(now - Duration::DAY);
    let five = quarter(now - Duration::hours(5));
    measured(
        &house,
        &[
            // The same hour a day ago, by the quarter, and what is not of it.
            ("people", day, 10.0),
            ("people", day - 900, 20.0),
            ("people", day - 7_200, 900.0),
            ("games", day, 4.0),
            ("cpu", day, 0.25),
            ("answer_ms", day - 900, 80.0),
            ("errors", day, 2.0),
            ("people", five, 40.0),
            ("people", five - 900, 39.0),
            ("start 0.5.3", quarter(now - Duration::hours(3)), 1.0),
        ],
    );
    let (me, colleague) = (house.stub.account(ADMIN), house.stub.account(COLLEAGUE));
    house.gw.sql(&format!(
        "INSERT INTO audit (at, admin, door, action) VALUES \
             (now() - interval '3 hours', '{colleague}', 'client', 'maintenance.end'), \
             (now() - interval '2 hours', 'ops', 'console', 'maintenance.end'), \
             (now() - interval '1 hour', '{me}', 'client', 'maintenance.end'), \
             (now() - interval '3 days', '{colleague}', 'client', 'maintenance.end')"
    ));
    let known = "error baylee_gateway::keep known for long";
    let new = "POST /lobby/games 503 no engine is free";
    house.gw.sql(&format!(
        "INSERT INTO fault_day (day, what, build, times, hours, first_at, last_at) \
         SELECT at::date, what, build, times, array_fill(0, ARRAY[24]), at, at FROM (VALUES \
             (now() - interval '10 days', '{known}', 'a', 1), \
             (now() - interval '2 hours', '{known}', 'b', 5), \
             (now() - interval '2 hours', '{new}', 'a', 3), \
             (now() - interval '1 hour', '{new}', 'b', 4)) of (at, what, build, times)"
    ));

    let told: Today = answer(&house, &admin, &Question::Today { since: None });
    close(told.people.before, 15.0);
    close(told.games.before, 4.0);
    close(told.cpu.before, 0.25);
    close(told.answer_ms.before, 80.0);
    close(told.errors.before, 120.0);
    close(told.people.now, 0.0);
    close(told.games.now, 0.0);
    let peak = told.peak.as_ref().expect("a peak");
    assert_eq!(unix(&peak.at), five);
    close(Some(peak.people), 40.0);
    let orders = told.orders.as_ref().expect("others' orders");
    assert_eq!(orders.orders, 2, "neither their own nor what is older");
    assert!((unix(&orders.last_at) - (now - Duration::hours(2)).unix_timestamp()).abs() < 60);
    let starts: Vec<(&str, bool)> = told
        .starts
        .iter()
        .map(|of| (&*of.version, of.update))
        .collect();
    assert_eq!(starts.len(), 2, "{starts:?}");
    assert!(starts[0].1, "another version than before");
    assert_eq!(starts[1], ("0.5.3", false));
    let of = |errors: &[baylee_client_core::manage::today::NewError]| -> Vec<(String, u64)> {
        errors
            .iter()
            .filter(|of| of.kind == FaultKind::Request)
            .map(|of| (of.place.clone(), of.times))
            .collect()
    };
    assert_eq!(of(&told.new_errors), [("POST /lobby/games".to_owned(), 7)]);
    assert!(told.new_errors.iter().all(|of| !of.text.contains("known")));

    // It is held for a minute for whoever asks the same, and only for them.
    house.gw.sql(&format!(
        "INSERT INTO audit (admin, door, action) VALUES ('{colleague}', 'client', 'ai.enable')"
    ));
    measured(&house, &[("people", quarter(now), 41.0)]);
    let again: Today = answer(&house, &admin, &Question::Today { since: None });
    assert_eq!((&again.orders, &again.peak), (&told.orders, &told.peak));
    let since = Some((now - Duration::hours(4)).unix_timestamp());
    let other: Today = answer(&house, &admin, &Question::Today { since });
    assert_eq!(other.orders.expect("others' orders").orders, 3);
    close(other.peak.map(|of| of.people), 41.0);
    close(other.people.before, 15.0);
}

/// The long view is the mean of what was kept, and the table behind it is read
/// once a minute however many pages are open.
#[tokio::test(flavor = "multi_thread")]
async fn ninety_days_are_the_means_of_what_was_kept() {
    let house = House::new("administration_ninety_days");
    let admin = house.admin();
    let now = OffsetDateTime::now_utc();
    let step = |days: i64| {
        (now - Duration::days(days))
            .unix_timestamp()
            .div_euclid(21_600)
            * 21_600
    };
    measured(
        &house,
        &[
            ("cpu", step(10), 0.2),
            ("cpu", step(10) + 900, 0.4),
            ("cpu", step(40) + 21_599 - 899, 0.9),
        ],
    );
    let read = || -> Server { answer(&house, &admin, &Question::Server { hours: 2160 }) };
    let cpu = |server: &Server, at: i64| -> Option<f64> {
        let at = u64::try_from(at).expect("after 1970");
        let place = server.history.at.iter().position(|of| *of == at)?;
        server.history.cpu[place]
    };
    let told = read();
    assert_eq!(told.step_secs, 21_600);
    close(cpu(&told, step(10)), 0.3);
    close(cpu(&told, step(40)), 0.9);
    let first = told.kept_since.as_deref().map(unix);
    assert_eq!(first, Some(step(40) + 20_700));
    measured(&house, &[("cpu", step(60), 0.7)]);
    let again = read();
    assert_eq!(cpu(&again, step(60)), None);
    assert_eq!(again.kept_since, told.kept_since);
}
