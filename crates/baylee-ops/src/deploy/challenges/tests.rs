use super::*;

const BUILD: &str = "0.2.3-beta.o1+build.7 (12a98cea80)";
const OLD: &str = "0.2.2-beta.o1+build.5 (aafddcdaa1)";

fn metadata(protocol: u64, build: &str, ai: &str) -> String {
    serde_json::json!({
        "schema": 1,
        "protocol": protocol,
        "variant": "standard-loops",
        "build": build,
        "features": "f".repeat(64),
        "rules": "standard-2",
        "cards": "registry@0123456789",
        "ai": ai,
    })
    .to_string()
}

/// A published slot as the publisher stages it, private package and all.
fn slot(kind: &str, start: i64, executor: &str) -> (String, String) {
    let seconds = if kind == "daily" { 86_400 } else { 604_800 };
    (
        format!("{kind}-{start}.json"),
        serde_json::json!({
            "description": {
                "executor": executor,
                "period": {"kind": kind, "starts_at": start, "ends_at": start + seconds},
            },
            "package": "PRIVATE-PACKAGE",
        })
        .to_string(),
    )
}

#[test]
fn an_engine_is_read_from_its_metadata_and_compared_as_the_gateway_does() {
    let native = Engine::read(&metadata(48, BUILD, "standard-house-3")).unwrap();
    let same = Engine::read(&metadata(48, OLD, "standard-house-3")).unwrap();
    assert_eq!(same.build, OLD);
    assert!(same.differs_from(&native).is_empty(), "another build alone");
    let older = Engine::read(&metadata(47, OLD, "standard-house-3")).unwrap();
    assert_eq!(
        older.differs_from(&native),
        ["protocol 47 (the release speaks 48)"]
    );
    // What a protocol-only gate would let through: a new AI generation.
    let earlier_ai = Engine::read(&metadata(48, OLD, "standard-house-2")).unwrap();
    assert_eq!(
        earlier_ai.differs_from(&native),
        ["AI standard-house-2 (the release has standard-house-3)"]
    );
    assert_eq!(Engine::read("not json"), None);
    assert_eq!(Engine::read(r#"{"protocol":48}"#), None);
}

#[test]
fn a_build_names_its_revision_in_its_stamp() {
    assert_eq!(rev10_of(BUILD), Some("12a98cea80"));
    assert_eq!(rev10_of("0.2.3-beta.o1"), None);
    assert_eq!(rev10_of("x (../../etc)"), None);
    assert_eq!(rev10_of("x (12A98CEA80)"), None);
}

#[test]
fn a_time_is_said_in_utc() {
    assert_eq!(utc(0), "1970-01-01 00:00 UTC");
    // Monday 30.11.2026 00:00 UTC, when the Weekly of 23.11. ends.
    assert_eq!(utc(1_795_996_800), "2026-11-30 00:00 UTC");
    assert_eq!(utc(1_709_210_096), "2024-02-29 12:34 UTC");
}

/// Today's server (28.11.2026): e476745f73 published the Weekly from 23.11.
/// and the Dailies of 27. and 28.11., aafddcdaa1 the Daily of 29.11.
#[test]
fn the_builds_needed_are_those_of_slots_not_yet_over() {
    let now = 1_795_829_600; // 28.11.2026 01:33 UTC
    let day = 86_400;
    let monday = 1_795_392_000; // 23.11.2026
    let files = vec![
        slot("weekly", monday, "0.2.0-beta.o1+build.2 (e476745f73)"),
        slot(
            "daily",
            monday + 4 * day,
            "0.2.0-beta.o1+build.2 (e476745f73)",
        ),
        slot(
            "daily",
            monday + 5 * day,
            "0.2.0-beta.o1+build.2 (e476745f73)",
        ),
        slot("daily", monday + 6 * day, OLD),
        // Over for longer than the grace: needed no more.
        slot(
            "daily",
            monday - 3 * day,
            "0.1.1-beta.9b+build.1 (e484df7b80)",
        ),
        ("lock".to_owned(), "x".to_owned()),
        ("publication.json".to_owned(), "x".to_owned()),
    ];
    let needed = needed(&files, now).unwrap();
    assert_eq!(
        needed,
        BTreeMap::from([
            (
                "0.2.0-beta.o1+build.2 (e476745f73)".to_owned(),
                monday + 7 * day
            ),
            (OLD.to_owned(), monday + 7 * day),
        ])
    );
    // Within the grace after its end, a slot still counts.
    let ended = vec![slot("daily", now - day - 10, OLD)];
    assert!(needed_has(&ended, now, OLD));
    let long_over = vec![slot("daily", now - 3 * day, OLD)];
    assert!(!needed_has(&long_over, now, OLD));
}

fn needed_has(files: &[(String, String)], now: i64, build: &str) -> bool {
    needed(files, now).unwrap().contains_key(build)
}

#[test]
fn a_slot_that_cannot_be_read_stops_everything_and_its_contents_stay_unsaid() {
    let now = 1_795_829_600;
    let unreadable = vec![("daily-1795824000.json".to_owned(), "PRIVATE {".to_owned())];
    let why = needed(&unreadable, now).unwrap_err();
    assert_eq!(why, "the slot file daily-1795824000.json cannot be read");
    let (name, body) = slot("daily", 1_795_824_000, OLD);
    let elsewhere = vec![(name.replace("daily", "weekly"), body)];
    let why = needed(&elsewhere, now).unwrap_err();
    assert!(why.contains("does not hold its own period"), "{why}");
    assert!(!why.contains("PRIVATE"));
    let nameless = vec![(
        "weekly-1795392000.json".to_owned(),
        r#"{"description":{"period":{"kind":"weekly","starts_at":1795392000,"ends_at":1795996800}},"package":"PRIVATE"}"#.to_owned(),
    )];
    let why = needed(&nameless, now).unwrap_err();
    assert_eq!(
        why,
        "the slot file weekly-1795392000.json names no executor"
    );
    // A Tower activity still running: this deploy keeps no Tower engine for it.
    let tower = vec![("tower-1795392000.json".to_owned(), "PRIVATE".to_owned())];
    let why = needed(&tower, now).unwrap_err();
    assert!(why.contains("runs until 2026-11-30 00:00 UTC"), "{why}");
    let old_tower = vec![("tower-1790000000.json".to_owned(), "PRIVATE".to_owned())];
    assert!(needed(&old_tower, now).unwrap().is_empty());
}

/// The drop-in as the release thread wrote it on 28.11.2026.
const DROP_IN_TEXT: &str = "[Service]
EnvironmentFile=/etc/baylee/challenges.env
Environment=HOME=/var/lib/baylee-challenges
ExecStart=
ExecStart=/opt/baylee/challenges/current/challenge stock --live --activities calendar --source-dir /opt/baylee/challenges/current/source --state-dir /var/lib/baylee-challenges/12a98cea80 --days 1 --candidates 32
";

#[test]
fn only_the_publishers_state_dir_changes_in_its_drop_in() {
    assert_eq!(
        state_dir(DROP_IN_TEXT).as_deref(),
        Some("/var/lib/baylee-challenges/12a98cea80")
    );
    let switched = with_state_dir(DROP_IN_TEXT, "/var/lib/baylee-challenges/0123456789").unwrap();
    assert_eq!(
        switched,
        DROP_IN_TEXT.replace("12a98cea80 --days", "0123456789 --days")
    );
    assert_eq!(
        state_dir(&switched).as_deref(),
        Some("/var/lib/baylee-challenges/0123456789")
    );
    // Nothing to switch, or two commands to choose between: by hand.
    let none = "[Service]\nExecStart=\n";
    assert_eq!(state_dir(none), None);
    assert_eq!(with_state_dir(none, "/x"), None);
    let two = format!("{DROP_IN_TEXT}ExecStart=/x stock --state-dir /y\n");
    assert_eq!(state_dir(&two), None);
    assert_eq!(with_state_dir(&two, "/z"), None);
    let dangling = "[Service]\nExecStart=/x stock --state-dir\n";
    assert_eq!(with_state_dir(dangling, "/z"), None);
}

#[test]
fn a_kept_agent_is_the_agent_with_one_engine_of_its_build() {
    let engine =
        Path::new("/opt/baylee/engines/standard-loops-12a98cea80/baylee-engine-standard-loops");
    let env = retained_env("12a98cea80", engine, BUILD);
    assert!(env.contains(&format!("BAYLEE_ENGINE_BIN={}\n", engine.display())));
    assert!(env.contains("BAYLEE_ENGINE_BINS=\n"), "no siblings");
    assert!(env.contains(&format!("BAYLEE_ENGINE_BUILD=\"{BUILD}\"\n")));
    assert_eq!(
        env_value(&env, "BAYLEE_ENGINE_BUILD").as_deref(),
        Some(BUILD)
    );
    assert_eq!(env_value(&env, "BAYLEE_ENGINE_BINS").as_deref(), Some(""));
    let unit = retained_unit(
        Path::new("/etc/baylee"),
        Path::new("/opt/baylee/bin"),
        Path::new("/etc/baylee/agent-retained-12a98cea80.env"),
        BUILD,
    );
    let files: Vec<&str> = unit
        .lines()
        .filter_map(|line| line.strip_prefix("EnvironmentFile="))
        .collect();
    assert_eq!(
        files,
        [
            "/etc/baylee/secrets.env",
            "/etc/baylee/agent.env",
            "/etc/baylee/agent-retained-12a98cea80.env"
        ],
        "its own settings last"
    );
    for line in [
        "ExecStart=/opt/baylee/bin/baylee-agent",
        "User=baylee",
        "KillMode=process",
        "ProtectSystem=strict",
        "ReadWritePaths=/var/lib/baylee",
        "WantedBy=multi-user.target",
    ] {
        assert!(unit.lines().any(|l| l == line), "{line} in\n{unit}");
    }
}

/// What an engine really answers to `--metadata` is what [`Engine::read`]
/// takes, field for field.
#[test]
fn an_engines_real_metadata_reads_as_the_gateway_compares_it() {
    use baylee_protocol::execution::{Identity, Variant};
    let identity = Identity::native(Variant::StandardLoops, BUILD, "0123456789", 3);
    let metadata = String::from_utf8(identity.to_metadata()).unwrap();
    let engine = Engine::read(&metadata).expect("an engine's own metadata");
    assert_eq!(engine.build, BUILD);
    assert_eq!(u64::from(identity.protocol), engine.protocol);
    assert_eq!(engine.variant, "standard-loops");
    assert_eq!(engine.features, identity.features);
    assert_eq!(engine.rules, identity.rules);
    assert_eq!(engine.ai, identity.ai);
}

/// A slot's period as the publisher writes it (`central_api` `Period`,
/// inside the publication's `description` beside its `executor`).
#[test]
fn a_real_slot_period_is_read() {
    use central_api::challenges::{Kind, Period};
    let start = 1_795_392_000;
    let period = Period {
        kind: Kind::Weekly,
        starts_at: start,
        ends_at: start + Kind::Weekly.seconds(),
    };
    let body = serde_json::json!({
        "description": {"period": period, "executor": OLD},
        "package": [1, 2, 3],
    })
    .to_string();
    let needed = needed(&[(format!("weekly-{start}.json"), body)], start).unwrap();
    assert_eq!(needed.get(OLD), Some(&(start + 604_800)));
}
