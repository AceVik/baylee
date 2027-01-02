//! Central's integration checks against an owned PostgreSQL 18 container
//! (`docs/central-login.md` §"Development and rollout").
//!
//! - `db`: `baylee-db`'s schema suite, plus named gateway e2e targets.
//! - `integration`: a real gateway and Central against the same isolated
//!   database (`baylee-gateway`'s ignored `e2e_central` tests, a module of its `e2e` test program).
//! - `chat`: several headless clients chatting over a real gateway and
//!   Central (`baylee-client`'s ignored `social::live` tests).
//! - `client`: the native client driven through dev-control against that
//!   integration fixture.
//!
//! No production setting reaches a child: `POSTGRES_PASSWORD`, `PGPASSWORD`
//! and `DATABASE_URL` are removed before each test process gets its own.
//! `--exercise-failure` fails right after the container is up, to prove the
//! cleanup path; it reports `synthetic fixture failure` only after cleanup.
use crate::{
    fixture::{self, Owned, Postgres},
    run::cargo,
};
use anyhow::{Context, Result, bail, ensure};
use baylee_client_e2e::Devctl;
use serde_json::{Value, json};
use std::{
    fmt::Write as _,
    fs,
    net::TcpListener,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};

/// The file the client reads its settings from. A wrong name is no error: the
/// client starts on its defaults, and `feedback_url` and `usage_count` written
/// here to keep a test run out of production are never applied.
const CLIENT_SETTINGS: &str = "client-settings.json";

/// The fixture's password for its synthetic account.
const FIXTURE_PASSWORD: &str = "synthetic legacy password";

/// The schema tests `db` requires by name: the link of a legacy account that
/// moved to Central. A suite that passes without it proves nothing about it.
const SCHEMA_MUST_RUN: &[&str] =
    &["a_moved_account_is_linked_at_its_first_admission_and_only_once"];

/// The gateway e2e targets `db` may add after the schema suite.
pub const GATEWAY_TESTS: &[&str] = &[
    "e2e_account",
    "e2e_admin",
    "e2e_admission",
    "e2e_central_barrier",
    "e2e_chair_tickets",
    "e2e_departure",
    "e2e_lobby_feed",
    "e2e_moderation",
    "e2e_rematch",
    "e2e_rooms",
    "e2e_seat_rate",
    "e2e_social_depart",
    "e2e_social_friends",
    "e2e_social_groups",
    "e2e_social_invites",
    "e2e_social_keys",
    "e2e_social_messages",
    "e2e_social_presence",
    "e2e_social_reports",
    "e2e_social_table",
    "e2e_spectate",
    "e2e_ws_tickets",
];

/// The gateway's end-to-end tests, one program with a module for each file,
/// and the schema suite, as cargo selects them to build and then to run.
const GATEWAY_E2E: [&str; 4] = ["-p", "baylee-gateway", "--test", "e2e"];
const GATEWAY_E2E_PACKAGES: [&str; 6] = [
    "-p",
    "baylee-gateway",
    "--features",
    "test-packages",
    "--test",
    "e2e",
];
const SCHEMA_SUITE: [&str; 4] = ["-p", "baylee-db", "--test", "schema"];

/// How a suite is built: the lockfile as committed, or an explicit local
/// patch configuration for the sibling Central crates (which necessarily
/// resolves the lockfile anew; restore the pins before committing).
fn cargo_options(config: Option<&Path>) -> Result<Vec<String>> {
    match config {
        None => Ok(vec!["--locked".into()]),
        Some(path) => {
            ensure!(path.is_file(), "the cargo config must be an existing file");
            Ok(vec![
                "--config".into(),
                fs::canonicalize(path)?.display().to_string(),
            ])
        }
    }
}

/// A `cargo test` with no ambient database secret.
fn test_command(options: &[String], args: &[&str]) -> Command {
    let mut command = cargo();
    command.arg("test").args(options).args(args);
    for name in ["POSTGRES_PASSWORD", "PGPASSWORD", "DATABASE_URL"] {
        command.env_remove(name);
    }
    command
}

/// The most a build may take before it counts as hung. A build has this limit
/// to itself and is finished before the clock of the tests it is for starts.
/// The gateway's test program took 3 to over 5 minutes on GitHub's runner on
/// 23. and 24.12.2026, more by the runner than by the cache or the compiler,
/// and its old limit of 5 failed two runs for being slow.
const BUILD_LIMIT: Duration = Duration::from_mins(15);

/// Builds the test program `args` select, within [`BUILD_LIMIT`].
fn build_tests(options: &[String], args: &[&str], cancel: Option<&Path>) -> Result<()> {
    let mut build = test_command(options, args);
    build.arg("--no-run");
    let done = Owned::spawn(&mut build)?.wait(BUILD_LIMIT, cancel)?;
    print!("{}{}", done.stdout, done.stderr);
    ensure!(done.status.success(), "building the tests failed");
    Ok(())
}

/// The process-level ranked scenario launches these siblings of the gateway
/// test executable. The engine's default build advertises `StandardLoops`.
fn build_ranked_agents(options: &[String], cancel: Option<&Path>) -> Result<()> {
    let mut cmd = cargo();
    cmd.arg("build")
        .args(options)
        .args(["-p", "baylee-agent", "-p", "baylee-engine-server"]);
    let result = Owned::spawn(&mut cmd)?.wait(BUILD_LIMIT, cancel)?;
    print!("{}{}", result.stdout, result.stderr);
    ensure!(
        result.status.success(),
        "building ranked agent and engine failed"
    );
    Ok(())
}

/// Runs `body` against a fresh container and always cleans up; the body's
/// error and a cleanup failure are both reported.
fn with_postgres(
    prefix: &str,
    memory: &str,
    data_bytes: u64,
    failure: bool,
    body: impl FnOnce(&Postgres) -> Result<()>,
) -> Result<i32> {
    let postgres = Postgres::start(prefix, memory, data_bytes)?;
    let result = if failure {
        Err(anyhow::anyhow!("synthetic fixture failure"))
    } else {
        body(&postgres)
    };
    // A suite that lost its database fails on a symptom; the server's own
    // words name the cause, and only a failed run asks for them.
    let result = result.map_err(|e| {
        let trouble = postgres.trouble();
        if trouble.is_empty() {
            e
        } else {
            e.context(format!(
                "the PostgreSQL fixture said: {}",
                trouble.join(" | ")
            ))
        }
    });
    let cleanup = postgres.finish();
    match (result, cleanup) {
        (Ok(()), Ok(())) => {
            println!(
                "PostgreSQL fixture passed, and the PostgreSQL it owned and its listener are gone."
            );
            Ok(0)
        }
        (Err(e), Ok(())) => Err(e),
        (Ok(()), Err(c)) => Err(c),
        (Err(e), Err(c)) => Err(e.context(c)),
    }
}

/// `db`: the schema suite, then each named gateway target, one at a time.
pub fn db(gateway_tests: &[String], config: Option<&Path>, failure: bool) -> Result<i32> {
    for test in gateway_tests {
        ensure!(
            GATEWAY_TESTS.contains(&test.as_str()),
            "{test} is not an allowlisted gateway target"
        );
    }
    let options = cargo_options(config)?;
    // Repeated gateway schema creation also generates WAL: the optional suite
    // gets a larger, still bounded, filesystem.
    let (memory, data) = if gateway_tests.is_empty() {
        ("512m", 268_435_456)
    } else {
        ("2g", 1_073_741_824)
    };
    if !failure {
        build_tests(&options, &SCHEMA_SUITE, None)?;
        if !gateway_tests.is_empty() {
            build_tests(&options, &GATEWAY_E2E, None)?;
        }
    }
    with_postgres("baylee-central-db", memory, data, failure, |pg| {
        println!(
            "Testing real PostgreSQL {} in an isolated synthetic Baylee database.",
            pg.version()?
        );
        let mut suites = vec![("baylee-db", "schema")];
        let mut seen = std::collections::BTreeSet::new();
        suites.extend(
            gateway_tests
                .iter()
                .filter(|t| seen.insert(t.as_str()))
                .map(|t| ("baylee-gateway", t.as_str())),
        );
        for (package, target) in suites {
            println!("Testing {package}/{target}");
            // The gateway's end-to-end tests are one program (`tests/e2e.rs`),
            // each file a module: a suite is its module's tests.
            let module = format!("{target}::");
            let mut args: Vec<&str> = Vec::new();
            if package == "baylee-gateway" {
                args.extend(GATEWAY_E2E);
                args.extend(["--", &module]);
            } else {
                args.extend(SCHEMA_SUITE);
                args.push("--");
            }
            args.push("--test-threads=1");
            let mut test = test_command(&options, &args);
            test.env("DATABASE_URL", pg.admin_url());
            let done = Owned::spawn(&mut test)?.wait(Duration::from_secs(300), None)?;
            println!("{}", done.stdout);
            if !done.status.success() {
                println!("{}", done.stderr);
                bail!("PostgreSQL integration tests failed");
            }
            ensure!(
                all_passed(&done.stdout),
                "the expected PostgreSQL suite did not run completely"
            );
            if target == "schema" {
                let missing = not_passed(&done.stdout, SCHEMA_MUST_RUN);
                ensure!(
                    missing.is_empty(),
                    "the legacy move's schema tests did not pass: {}",
                    missing.join(", ")
                );
            }
            pg.checkpoint()?;
        }
        Ok(())
    })
}

/// The tests of `names` that the libtest output does not report as passed.
fn not_passed<'a>(output: &str, names: &[&'a str]) -> Vec<&'a str> {
    names
        .iter()
        .copied()
        .filter(|name| {
            let passed = format!("test {name} ... ok");
            !output.lines().any(|line| line.trim_end() == passed)
        })
        .collect()
}

/// At least one test passed, none failed and none was ignored.
fn all_passed(output: &str) -> bool {
    output.lines().any(|line| {
        line.strip_prefix("test result: ok. ").is_some_and(|rest| {
            let n = rest
                .split_whitespace()
                .next()
                .and_then(|n| n.parse::<u32>().ok())
                .unwrap_or(0);
            n > 0 && rest.contains("passed; 0 failed; 0 ignored;")
        })
    })
}

/// The folder of another build's programs, which the ranked hosts are updated
/// to while their matches run.
fn next_build(folder: &Path) -> Result<PathBuf> {
    for name in ["baylee-gateway", "baylee-agent", "baylee-engine-server"] {
        let program = folder.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
        ensure!(program.is_file(), "{} is missing", program.display());
    }
    std::fs::canonicalize(folder).context("the next build's folder")
}

/// Resolve the optional real publisher used by the Tower evidence scenario.
fn integration_publisher() -> Result<Option<PathBuf>> {
    if std::env::var_os("BAYLEE_CENTRAL_TOWER_EVIDENCE").is_none() {
        return Ok(None);
    }
    let path = std::env::var_os("BAYLEE_CHALLENGE_BINARY").map_or_else(
        || PathBuf::from("target/debug").join(format!("challenge{}", std::env::consts::EXE_SUFFIX)),
        PathBuf::from,
    );
    let path = std::fs::canonicalize(path)
        .context("build the matching challenge publisher before Tower integration")?;
    ensure!(
        path.is_file(),
        "the Tower publisher must be an existing executable"
    );
    Ok(Some(path))
}

/// Which scenarios `integration` runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Only {
    /// Every scenario (or the one a special environment selects).
    Everything,
    /// Account migration, sign-in, device restore and renewal.
    SignIn,
    /// Two friends' call over the gateways Central names.
    Calls,
    /// Challenge generation, play, recovery and evaluation.
    Challenges,
    /// The cross-gateway ranked queue, game and settlement, the ranked
    /// runners included.
    Ranked,
    /// The ranked runner: an AI account fills a person's search and they
    /// play the game, and two AIs meet in the carousel.
    AiPlayers,
    /// The joint test's ranked matches across gateways, on a build for tests.
    Across,
    /// The joint test's cases of a host that does not come back.
    GoesOn,
    /// The joint test's cases of two hosts that disagree, and second runs.
    More,
}

impl Only {
    /// The tests it selects, how many must pass, and the seconds they may
    /// take: five minutes each, and ten each for the runners' two games
    /// (a person against an AI, two AIs in the carousel), which play whole
    /// games through Central's relay.
    fn selection(self, special: bool) -> (&'static str, u64, u64) {
        match self {
            Self::AiPlayers => ("e2e_central::ranked::runners::", 2, 1200),
            Self::Calls => ("e2e_central::calls::", 1, 300),
            Self::Ranked => ("e2e_central::ranked::", 5, 2100),
            Self::Across => ("e2e_central::ranked::replication::across::", 7, 3000),
            Self::GoesOn => ("e2e_central::ranked::replication::goes_on::", 10, 7200),
            Self::More => ("e2e_central::ranked::replication::more::", 15, 7200),
            _ if special || self == Self::SignIn => (
                "e2e_central::central_login_migrates_then_restores_and_admits_without_the_legacy_password",
                1,
                300,
            ),
            Self::Everything | Self::Challenges | Self::SignIn => ("e2e_central::", 7, 2700),
        }
    }
}

/// The fixture's memory, its data's room and how many cases run beside each
/// other. The joint test has a database for each case, some thirty migrated
/// ones; its cases mostly wait for Central's clocks, so three run at once.
const fn room(joint: bool) -> (&'static str, u64, &'static str) {
    if joint {
        ("4g", 2 << 30, "--test-threads=3")
    } else {
        ("1g", 536_870_912, "--test-threads=1")
    }
}

/// `integration`: builds first, so the bounded handoff to a UI run is spent
/// on the test and not the compile; then bootstraps Central's roles and runs
/// the selected end-to-end scenarios. `cancel` ends it early when it exists.
pub fn integration(
    config: Option<&Path>,
    cancel: Option<&Path>,
    failure: bool,
    only: Only,
    next: Option<&Path>,
) -> Result<i32> {
    let next = next.map(next_build).transpose()?;
    let challenges_only = only == Only::Challenges;
    let ranked_only = matches!(
        only,
        Only::Ranked | Only::AiPlayers | Only::Across | Only::GoesOn | Only::More
    );
    let options = cargo_options(config)?;
    let publisher = integration_publisher()?;
    let special = matches!(only, Only::SignIn | Only::Calls)
        || challenges_only
        || std::env::var("BAYLEE_CENTRAL_ADVENT_UI").as_deref() == Ok("1")
        || publisher.is_some()
        || std::env::var_os("BAYLEE_CENTRAL_UI_READY").is_some()
        || std::env::var_os("BAYLEE_CENTRAL_TOWER_AWARDS_ONLY").is_some()
        || std::env::var_os("BAYLEE_CENTRAL_DEMO").is_some();
    if !failure && (ranked_only || !special) {
        build_ranked_agents(&options, cancel)?;
    }
    let joint = matches!(only, Only::Across | Only::GoesOn | Only::More);
    let suite: &[&str] = if joint {
        &GATEWAY_E2E_PACKAGES
    } else {
        &GATEWAY_E2E
    };
    build_tests(&options, suite, cancel)?;
    ensure!(
        !cancel.is_some_and(Path::exists),
        "fixture cancelled by its owner"
    );
    let (migrator, runtime, legacy) = (
        crate::secret::hex(32)?,
        crate::secret::hex(32)?,
        crate::secret::hex(32)?,
    );
    // Seven scenarios, four with whole ranked games, in one cluster: 114 MB of
    // data at the end, and the WAL beside it bounded to a quarter of the
    // filesystem (`fixture::wal_bounds`). The tmpfs counts against the
    // container's memory, which peaked at 425 of 512 MiB on 256 MiB
    // (04.12.2026), so both have room to spare now.
    let (memory, data, threads) = room(joint);
    with_postgres("baylee-central-e2e", memory, data, failure, |pg| {
        // The secrets are generated hex, never caller-provided SQL.
        pg.sql(&bootstrap(&migrator, &runtime, &legacy, joint))?;
        println!(
            "Testing real PostgreSQL {} with isolated migration and runtime roles.",
            pg.version()?
        );
        let (selector, expected, seconds) = only.selection(special);
        let mut arguments = suite.to_vec();
        arguments.extend([
            "--",
            selector,
            "--ignored",
            threads,
            // It holds servers up for clients (`central chat`).
            "--skip",
            "chat_servers",
        ]);
        // The joint test says what it saw.
        if joint {
            arguments.push("--nocapture");
        }
        let mut test = test_command(&options, &arguments);
        if let Some(publisher) = &publisher {
            test.env("BAYLEE_CHALLENGE_BINARY", publisher);
        }
        test.env("CENTRAL_TEST_FIXTURE", "isolated-v1")
            .env(
                "BAYLEE_CENTRAL_CHALLENGES_ONLY",
                if challenges_only { "1" } else { "0" },
            )
            .env("CENTRAL_TEST_PORT", pg.port().to_string())
            .env("CENTRAL_TEST_MIGRATOR_PASSWORD", &migrator)
            .env("CENTRAL_TEST_RUNTIME_PASSWORD", &runtime)
            .env("CENTRAL_TEST_LEGACY_PASSWORD", &legacy)
            .env("DATABASE_URL", pg.admin_url());
        if let Some(next) = &next {
            test.env("BAYLEE_E2E_NEXT", next);
        }
        let ui_hold = if std::env::var_os("BAYLEE_CENTRAL_UI_READY").is_some() {
            std::env::var("BAYLEE_CENTRAL_UI_HOLD_SECS")
                .ok()
                .and_then(|value| value.parse::<u64>().ok())
                .unwrap_or(180)
                .min(7380)
                + 900
        } else {
            0
        };
        let done = Owned::spawn(&mut test)?.wait(Duration::from_secs(seconds + ui_hold), cancel)?;
        println!("{}", done.stdout);
        if !done.status.success() {
            println!("{}", done.stderr);
            bail!("PostgreSQL integration tests failed");
        }
        ensure!(
            done.stdout
                .matches(&format!("test result: ok. {expected} passed; 0 failed"))
                .count()
                == 1,
            "the expected gateway and Central integration test did not run"
        );
        Ok(())
    })
}

/// The databases of the scenarios, one for each.
const DATABASES: &[&str] = &[
    "central_test",
    "central_native_test",
    "central_ranked_test",
    "central_replica_test",
    "central_single_test",
    "central_runners_test",
    "central_carousel_test",
    "central_calls_test",
];

/// Those of the joint test's cases. An empty one is 7.5 MB, so only it makes
/// them: together they filled half of the other scenarios' room.
const JOINT_DATABASES: &[&str] = &[
    "central_across_a_test",
    "central_across_b_test",
    "central_across_d_test",
    "central_across_e_test",
    "central_across_f_test",
    "central_across_g_test",
    "central_across_h_test",
    "central_goes_on_a_test",
    "central_goes_on_b_test",
    "central_goes_on_c_test",
    "central_goes_on_d_test",
    "central_goes_on_e_test",
    "central_goes_on_f_test",
    "central_goes_on_g_test",
    "central_goes_on_h_test",
    "central_goes_on_i_test",
    "central_goes_on_j_test",
    "central_own_a_test",
    "central_own_b_test",
    "central_own_c_test",
    "central_own_d_test",
    "central_more_e_test",
    "central_more_f_test",
    "central_more_g_test",
    "central_more_h_test",
    "central_own_e_test",
    "central_more_j_test",
    "central_more_k_test",
    "central_more_l_test",
    "central_more_m_test",
    "central_more_n_test",
    "central_more_o_test",
];

/// Central's roles as its own fixture makes them: a migrator owning the
/// test databases, a runtime role, the legacy store's role, and a NOINHERIT
/// member of the migrator the store must refuse.
fn bootstrap(migrator: &str, runtime: &str, legacy: &str, joint: bool) -> String {
    let mut sql = roles(migrator, runtime, legacy);
    let _ = write!(
        sql,
        "CREATE ROLE central_inherited LOGIN NOINHERIT NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS PASSWORD '{runtime}';\n\
         GRANT central_migrator TO central_inherited;\n"
    );
    sql.push_str(&databases(DATABASES));
    if joint {
        sql.push_str(&databases(JOINT_DATABASES));
    }
    sql
}

/// Central's three roles (Central's `central:docs/operations.md`): the
/// migrator that owns the schema, the runtime role the service connects as,
/// and the legacy store's. The passwords are generated hex, never
/// caller-provided SQL.
pub(crate) fn roles(migrator: &str, runtime: &str, legacy: &str) -> String {
    format!(
        "CREATE ROLE central_migrator LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS PASSWORD '{migrator}';\n\
         CREATE ROLE central_runtime LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS PASSWORD '{runtime}';\n\
         CREATE ROLE central_legacy LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS PASSWORD '{legacy}';\n"
    )
}

/// Empty databases the migrator owns, with the public rights Central's
/// migrations expect to be gone. A psql script: it reconnects per database.
pub(crate) fn databases(names: &[&str]) -> String {
    let mut sql = String::new();
    for db in names {
        let _ = writeln!(sql, "CREATE DATABASE {db} OWNER central_migrator;");
    }
    for db in names.iter().rev() {
        let _ = writeln!(
            sql,
            "\\connect {db}\nREVOKE CREATE, TEMP ON DATABASE {db} FROM PUBLIC;\nREVOKE CREATE ON SCHEMA public FROM PUBLIC;"
        );
    }
    sql
}

mod chat;
mod client;
pub(crate) mod verification;
pub use chat::{Chat, chat};
pub use client::client;
#[cfg(test)]
use client::loopback_origin;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_in_needs_no_clean_ranked_host() {
        let (name, count, _) = Only::SignIn.selection(false);
        assert!(name.starts_with("e2e_central::central_login_"));
        assert_eq!(count, 1);
        assert_eq!(Only::Everything.selection(false).1, 7);
        assert_eq!(Only::Calls.selection(true).0, "e2e_central::calls::");
    }

    #[test]
    fn the_scenario_names_what_the_client_and_the_fixture_name() {
        // Nothing in the gate runs the scenario: a wrong name here only shows
        // when somebody does, as `settings.json` did not for two weeks.
        let settings = include_str!("../../baylee-client-table/src/settings.rs");
        assert!(settings.contains(&format!("const SETTINGS: &str = \"{CLIENT_SETTINGS}\";")));
        let fixture = include_str!("../../baylee-gateway/tests/e2e_central.rs");
        assert!(fixture.contains(&format!("const PASSWORD: &str = \"{FIXTURE_PASSWORD}\";")));
    }

    #[test]
    fn a_suite_counts_only_when_every_test_ran_and_passed() {
        assert!(all_passed(
            "test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured"
        ));
        assert!(!all_passed(
            "test result: ok. 0 passed; 0 failed; 0 ignored;"
        ));
        assert!(!all_passed(
            "test result: ok. 3 passed; 0 failed; 1 ignored;"
        ));
        assert!(!all_passed(
            "test result: FAILED. 3 passed; 1 failed; 0 ignored;"
        ));
    }

    #[test]
    fn the_required_schema_tests_exist_and_must_each_pass() {
        // A rename in the schema suite fails here, in every gate, and not
        // only in the CI job that runs PostgreSQL.
        let suite = include_str!("../../baylee-db/tests/schema.rs");
        for name in SCHEMA_MUST_RUN {
            assert!(suite.contains(&format!("async fn {name}(")), "{name}");
        }
        let all = SCHEMA_MUST_RUN
            .iter()
            .map(|name| format!("test {name} ... ok"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(not_passed(&all, SCHEMA_MUST_RUN).is_empty());
        let one_failed = all.replacen(" ... ok", " ... FAILED", 1);
        assert_eq!(
            not_passed(&one_failed, SCHEMA_MUST_RUN),
            [SCHEMA_MUST_RUN[0]]
        );
        assert_eq!(not_passed("", SCHEMA_MUST_RUN), SCHEMA_MUST_RUN);
    }

    #[test]
    fn only_numeric_loopback_origins_are_fixture_origins() {
        assert!(loopback_origin("http://127.0.0.1:5432"));
        for bad in [
            "http://localhost:1",
            "https://127.0.0.1:1",
            "http://127.0.0.1:",
            "http://127.0.0.1:1/x",
            "http://10.0.0.1:1",
        ] {
            assert!(!loopback_origin(bad), "{bad}");
        }
    }

    #[test]
    fn the_bootstrap_makes_the_roles_and_revokes_public_rights() {
        let sql = bootstrap("aa", "bb", "cc", false);
        assert!(sql.contains("central_migrator") && sql.contains("PASSWORD 'aa'"));
        assert!(sql.contains("ROLE central_legacy") && sql.contains("PASSWORD 'cc'"));
        for db in [
            "central_test",
            "central_native_test",
            "central_ranked_test",
            "central_replica_test",
            "central_runners_test",
            "central_carousel_test",
            "central_calls_test",
        ] {
            assert!(sql.contains(&format!("CREATE DATABASE {db} OWNER central_migrator;")));
            assert!(sql.contains(&format!(
                "\\connect {db}\nREVOKE CREATE, TEMP ON DATABASE {db} FROM PUBLIC;\nREVOKE CREATE ON SCHEMA public FROM PUBLIC;"
            )));
        }
        assert!(sql.contains("GRANT central_migrator TO central_inherited;"));
        assert!(!sql.contains("central_across_"));
        let joint = bootstrap("aa", "bb", "cc", true);
        assert!(joint.starts_with(&sql) && joint.contains("DATABASE central_across_a_test "));
    }
}
