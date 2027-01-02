//! The workspace's development tasks, one cross-platform binary instead of
//! shell scripts: `cargo dev <task>` (the alias is in `.cargo/config.toml`).
//! Each task keeps what its script learned; the comments say why a step has
//! the shape it has. Every task runs from the checkout's root.
mod account_build;
mod account_page;
mod api;
mod central;
mod changes;
mod ci_cache;
mod ci_groups;
mod deploy;
mod docs;
mod e2e;
mod features;
mod fixture;
mod gate;
mod joint;
mod keyring;
mod lan_network;
mod land;
mod mobile;
mod mobile_release;
mod reach;
mod run;
mod secret;
mod shipping;
mod stack;
mod staging;
mod toolchain;
mod tower;
#[cfg(test)]
mod vendored;
mod web_staging;

use clap::{Parser, Subcommand};
use std::{path::PathBuf, process::ExitCode};

#[derive(Parser)]
#[command(name = "cargo dev", about = "Baylee's development tasks", version)]
struct Cli {
    #[command(subcommand)]
    task: Task,
}

#[derive(Subcommand)]
enum Task {
    /// The Android test release (train and build, then `--sign`), or a private iOS build.
    MobileRelease(mobile_release::Options),
    /// On the release Mac, process one published Android release.
    #[cfg(all(target_os = "macos", feature = "android-agent"))]
    AndroidFollow(mobile_release::Follow),
    /// The gates; without a name, the full gate (needs `DATABASE_URL`): fmt,
    /// clippy and the rest over everything, and the tests of the crates the
    /// diff against `origin/main` reaches.
    Gate {
        /// Test every crate, as `land` does, and not only what the diff
        /// reaches.
        #[arg(long)]
        workspace: bool,
        /// Test every crate, and also run the slow tests that are left out
        /// while their crate is untouched (`BAYLEE_GATE_ALL=1` does the same,
        /// also for `land`).
        #[arg(long)]
        all: bool,
        #[command(subcommand)]
        which: Option<Gate>,
    },
    /// The full and desktop feature gates, then a fast-forward push to main.
    Land {
        /// Gate HEAD as it is and push nothing.
        #[arg(long)]
        check: bool,
        /// Internal: the part that runs under the machine's cargo lock.
        #[arg(long, hide = true)]
        locked: bool,
    },
    /// Classifies changed paths read from stdin for `ci.yml` (`key=true|false`).
    CiChanges,
    /// The workspace's own crates CI keeps from one main run to the next
    /// (`ci.yml`'s test jobs; `docs/releasing.md` §"CI").
    CiCache {
        #[command(subcommand)]
        which: CiCache,
    },
    /// The packages each CI test job builds and tests (`ci.yml`'s
    /// `test (<group>)` and `test-release (<group>)`); without a command,
    /// every group and its packages.
    CiGroups {
        #[command(subcommand)]
        which: Option<CiGroups>,
    },
    /// Deploys the committed HEAD to `BAYLEE_DEPLOY_HOST`.
    Deploy {
        /// End open games instead of waiting for them.
        #[arg(long)]
        force: bool,
    },
    /// The committed HEAD onto the staging machine, built by the builder
    /// (`~/.config/baylee/staging.toml` names both; docs/staging.md).
    Staging {
        #[command(subcommand)]
        which: staging::Staging,
    },
    /// Builds the client as an APK (and with `--run` installs and starts it).
    Android {
        #[command(subcommand)]
        env: Option<AndroidEnv>,
        #[command(flatten)]
        options: mobile::Android,
    },
    /// Builds the client for the iOS simulator and starts it there (macOS).
    IosSim {
        #[arg(long, default_value = "iPhone 15 Pro")]
        device: String,
        #[arg(long, default_value = "http://127.0.0.1:28766")]
        gateway: String,
        #[arg(long, default_value_t = 28770)]
        devctl: u16,
    },
    /// Starts a gateway and an agent a phone on this network can reach.
    ServeLan {
        /// Only print the address to use from each kind of client.
        #[arg(long)]
        print: bool,
    },
    /// The account's worker in a headless browser, with a stand-in Central.
    AccountPage(account_page::AccountPage),
    /// The isolated Secret Service round trip of `baylee-keyring` (Linux).
    KeyringLinux {
        /// Internal: the half that runs inside the private session bus.
        #[arg(long, hide = true)]
        inside: bool,
        /// Further arguments for `cargo test`.
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// The LAN party over a real network, in a network namespace (Linux).
    LanNetwork {
        /// Make the namespace with `sudo`, where the system gives none to everybody.
        #[arg(long)]
        sudo: bool,
    },
    /// Writes the API documents in `docs/api/` from the servers' sources.
    Api {
        #[command(subcommand)]
        which: Option<Api>,
    },
    /// Trunk post-build hook for the browser client's bootstrap.
    #[command(hide = true)]
    WebStaging,
    /// The client's end-to-end tests: real dev-control clients, one per test
    /// (`docs/dev/e2e.md`).
    E2e(e2e::E2e),
    /// The self-updating gateway tried with the real programs, from two
    /// packages built here and signed with a key of the run's own (Linux).
    Joint(joint::Joint),
    /// Offline Tower design fixtures and adapter conformance; starts no game or service.
    Tower(tower::Options),
    /// Local interactive stack, Adventure failover checks and native PostgreSQL gate wrapper.
    Stack(stack::Options),
    /// Central's integration checks against an owned PostgreSQL container.
    Central {
        #[command(subcommand)]
        check: Central,
    },
}

#[derive(Subcommand)]
enum Api {
    /// Writes nothing; fails on a stale document or an undocumented route.
    Check,
    /// Shows the documents in Swagger UI on 127.0.0.1 only.
    Serve {
        #[arg(long, default_value_t = 28768)]
        port: u16,
    },
}

#[derive(Subcommand)]
enum AndroidEnv {
    /// Prints the Android build environment for a shell to take over.
    Env,
}

#[derive(Subcommand)]
enum Central {
    /// Run a required gate with an owned, isolated PostgreSQL database.
    Gate {
        /// Run the desktop/server feature gate instead of the full default gate.
        #[arg(long)]
        features: bool,
        /// Fail after fixture startup to verify cleanup.
        #[arg(long)]
        exercise_failure: bool,
    },
    /// `baylee-db`'s schema suite, then any named gateway e2e targets.
    Db {
        /// Gateway e2e targets to add (e.g. `e2e_account`).
        #[arg(long = "gateway-test")]
        gateway_tests: Vec<String>,
        /// A local cargo patch configuration for sibling Central crates.
        #[arg(long)]
        cargo_config: Option<PathBuf>,
        /// Fail right after start-up to prove the cleanup path.
        #[arg(long)]
        exercise_failure: bool,
    },
    /// A real gateway and Central against one isolated database.
    Integration {
        /// Run the account migration and sign-in scenario without ranked hosts.
        #[arg(long, conflicts_with_all = ["challenges_only", "ranked_only", "ai_players_only", "across", "goes_on", "more", "next"])]
        sign_in_only: bool,
        /// Only two friends' call over the gateways Central names.
        #[arg(long, conflicts_with_all = ["sign_in_only", "challenges_only", "ranked_only", "ai_players_only", "across", "goes_on", "more", "next"])]
        calls_only: bool,
        /// Exercise only challenge generation, play, recovery and evaluation.
        #[arg(long)]
        challenges_only: bool,
        /// Only the cross-gateway ranked queue, game and settlement.
        #[arg(long, conflicts_with = "challenges_only")]
        ranked_only: bool,
        /// Only the ranked runner: an administrator creates an AI account
        /// and its runner token, the runner fills a person's search, and
        /// they finish a ranked game (`docs/llm-seat.md` §"The ranked
        /// runner").
        #[arg(long, conflicts_with_all = ["challenges_only", "ranked_only"])]
        ai_players_only: bool,
        /// Only the joint test's ranked matches across gateways
        /// (`docs/releasing.md` §"The joint test"); `BAYLEE_E2E_OLD` names the
        /// release before's programs.
        #[arg(long, conflicts_with_all = ["challenges_only", "ranked_only", "ai_players_only"])]
        across: bool,
        /// Only the joint test's cases of a ranked host that does not come
        /// back (written for Central's change that lets the other carry on).
        #[arg(long, conflicts_with_all = ["challenges_only", "ranked_only", "ai_players_only", "across"])]
        goes_on: bool,
        /// Only the joint test's cases of two hosts that vote differently,
        /// and second runs of the reworked rules' cases.
        #[arg(long, conflicts_with_all = ["challenges_only", "ranked_only", "ai_players_only", "across", "goes_on"])]
        more: bool,
        /// A folder with `baylee-gateway`, `baylee-agent` and
        /// `baylee-engine-server` of another clean build: the ranked hosts
        /// are updated to it in the middle of their matches, not only
        /// restarted.
        #[arg(long)]
        next: Option<PathBuf>,
        #[arg(long)]
        cargo_config: Option<PathBuf>,
        /// End early once this file exists.
        #[arg(long)]
        cancel_file: Option<PathBuf>,
        #[arg(long)]
        exercise_failure: bool,
    },
    /// Several clients chatting over a real gateway and Central, without a
    /// window (`docs/dev/e2e.md` §"Chat between real clients").
    Chat {
        /// Only tests whose names contain this.
        filter: Option<String>,
        /// An older client's test program, for the tests of an old client
        /// with a new one.
        #[arg(long)]
        old_client: Option<PathBuf>,
        /// Only hold the servers up, for tests started by hand.
        #[arg(long)]
        servers_only: bool,
    },
    /// The dev-control client signing in against the integration fixture.
    Client {
        /// A non-primary display index or the Mac's built-in display.
        #[arg(long)]
        #[cfg_attr(target_os = "macos", arg(default_value = "builtin"))]
        monitor: String,
        /// Visit a synthetic Advent calendar, solve a door and equip its reward.
        #[arg(long, conflicts_with = "challenges")]
        advent: bool,
        /// Publish fresh certified tasks with the real CLI and open Challenges.
        #[arg(long)]
        challenges: bool,
        /// Keep the isolated signed-in client available for manual challenge play.
        #[arg(long, default_value_t = 0, requires = "challenges", value_parser = clap::value_parser!(u64).range(0..=7200))]
        hold_seconds: u64,
    },
}

#[derive(Subcommand)]
enum CiCache {
    /// After the restore: sets every file the restored crates' commit shares
    /// with this checkout back in time, so only what changed builds again.
    Prepare {
        /// The cache, as `build` named it (`tests-debug`, `tests-optimized`).
        name: String,
    },
    /// `cargo test --no-run` in this profile with these arguments; after a
    /// green build, removes what it no longer has and stamps the commit.
    Build {
        name: String,
        #[arg(long)]
        profile: String,
        /// Select this CI group's packages (`cargo dev ci-groups`).
        #[arg(long)]
        group: Option<String>,
        /// The test step's own arguments, after `--`.
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
}

#[derive(Subcommand)]
enum CiGroups {
    /// Runs cargo with these arguments and the group's packages selected
    /// (`-p` each, before a `--`).
    Run {
        group: String,
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Runs each bench of the group's packages once (`cargo test --bench`,
    /// criterion's test mode), with these `cargo test` arguments.
    Benches {
        group: String,
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
}

#[derive(Subcommand)]
enum Gate {
    /// What the full gate would test for this diff, and why; runs nothing.
    Reach {
        /// Changed paths to ask about instead of the diff against
        /// `origin/main`.
        paths: Vec<String>,
    },
    /// Everything but the client and wasm; stops at the first red.
    Rules,
    /// fmt and clippy over changed `.rs` files (not a gate).
    Touched {
        /// Compare with this revision instead of the working tree.
        since: Option<String>,
    },
    /// Local-only development features `--workspace` never builds.
    Features,
    /// Ensures verification hooks are absent from shipped feature graphs.
    ShippedFeatures,
    /// The gateway with a real agent and real engines, from its first start to
    /// a killed supervisor: builds the three and runs the ignored tests
    /// `e2e_processes`. Before every release.
    Processes,
    /// The browser client's crates for wasm32, warnings denied; part of landing.
    Wasm,
}

fn gate_task(scope: gate::Scope, which: Option<Gate>) -> (&'static str, anyhow::Result<i32>) {
    // Every gate but `reach`, which compiles nothing, answers for CI's compiler.
    if !matches!(which, Some(Gate::Reach { .. }))
        && let Err(error) = toolchain::require_pinned()
    {
        return ("gate", Err(error));
    }
    match which {
        None => ("gate", gate::full(scope)),
        Some(Gate::Reach { paths }) => ("gate reach", gate::reach(paths)),
        Some(Gate::Rules) => ("gate rules", Ok(gate::rules())),
        Some(Gate::Touched { since }) => ("gate touched", gate::touched(since.as_deref())),
        Some(Gate::Features) => ("gate features", Ok(features::run())),
        Some(Gate::ShippedFeatures) => ("gate shipped-features", Ok(shipping::run())),
        Some(Gate::Processes) => ("gate processes", gate::processes()),
        Some(Gate::Wasm) => ("gate wasm", Ok(gate::wasm())),
    }
}

fn main() -> ExitCode {
    if let Some(code) = baylee_pgo::wrap_rustc() {
        std::process::exit(code);
    }
    let cli = Cli::parse();
    let root = match &cli.task {
        #[cfg(all(target_os = "macos", feature = "android-agent"))]
        Task::AndroidFollow(_) => mobile_release::Follow::enter_root(),
        _ => run::enter_root(),
    };
    let (name, result) = match root {
        Err(error) => ("dev", Err(error)),
        Ok(_) => match cli.task {
            Task::MobileRelease(options) => ("mobile-release", mobile_release::run(&options)),
            #[cfg(all(target_os = "macos", feature = "android-agent"))]
            Task::AndroidFollow(options) => ("android-follow", options.run()),
            Task::Gate {
                workspace,
                all,
                which,
            } => gate_task(gate::Scope::asked(workspace, all), which),
            Task::Land { check, locked } => ("land", land::run(check, locked)),
            Task::CiChanges => ("ci-changes", changes::run()),
            Task::CiCache {
                which: CiCache::Prepare { name },
            } => ("ci-cache prepare", ci_cache::prepare(&name)),
            Task::CiCache {
                which:
                    CiCache::Build {
                        name,
                        profile,
                        group,
                        args,
                    },
            } => (
                "ci-cache build",
                ci_cache::build(&name, &profile, group.as_deref(), &args),
            ),
            Task::CiGroups { which: None } => ("ci-groups", ci_groups::list()),
            Task::CiGroups {
                which: Some(CiGroups::Run { group, args }),
            } => ("ci-groups run", ci_groups::run(&group, &args)),
            Task::CiGroups {
                which: Some(CiGroups::Benches { group, args }),
            } => ("ci-groups benches", ci_groups::benches(&group, &args)),
            Task::Api { which } => (
                "api",
                Ok(match which {
                    None => api::run(&["write"]),
                    Some(Api::Check) => api::run(&["check"]),
                    Some(Api::Serve { port }) => api::run(&["serve", "--port", &port.to_string()]),
                }),
            ),
            Task::Deploy { force } => ("deploy", deploy::run(force)),
            Task::Staging { which } => ("staging", staging::run(&which)),
            Task::E2e(options) => ("e2e", e2e::run(&options)),
            Task::Joint(options) => ("joint", Ok(joint::run(&options))),
            Task::Tower(options) => ("tower", tower::run(options)),
            Task::Stack(options) => ("stack", stack::run(options)),
            Task::Android {
                env: Some(AndroidEnv::Env),
                ..
            } => ("android env", mobile::print_env()),
            Task::Android { env: None, options } => ("android", mobile::android(&options)),
            Task::IosSim {
                device,
                gateway,
                devctl,
            } => ("ios-sim", mobile::ios_sim(&device, &gateway, devctl)),
            Task::ServeLan { print } => ("serve-lan", mobile::serve_lan(print)),
            Task::WebStaging => ("web-staging", web_staging::run()),
            Task::AccountPage(task) => ("account-page", account_page::run(&task)),
            Task::KeyringLinux { inside, args } => ("keyring-linux", keyring::run(inside, &args)),
            Task::LanNetwork { sudo } => ("lan-network", lan_network::run(sudo)),
            Task::Central { check } => central_task(check),
        },
    };
    match result {
        Ok(code) => ExitCode::from(u8::try_from(code).unwrap_or(1)),
        Err(error) => {
            eprintln!("{name}: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn central_task(check: Central) -> (&'static str, anyhow::Result<i32>) {
    match check {
        Central::Db {
            gateway_tests,
            cargo_config,
            exercise_failure,
        } => (
            "central db",
            central::db(&gateway_tests, cargo_config.as_deref(), exercise_failure),
        ),
        Central::Gate {
            features,
            exercise_failure,
        } => (
            "central gate",
            central::verification::gate(features, exercise_failure),
        ),
        Central::Integration {
            sign_in_only,
            calls_only,
            challenges_only,
            ranked_only,
            ai_players_only,
            across,
            goes_on,
            more,
            next,
            cargo_config,
            cancel_file,
            exercise_failure,
        } => (
            "central integration",
            central::integration(
                cargo_config.as_deref(),
                cancel_file.as_deref(),
                exercise_failure,
                if sign_in_only {
                    central::Only::SignIn
                } else if calls_only {
                    central::Only::Calls
                } else if challenges_only {
                    central::Only::Challenges
                } else if ranked_only {
                    central::Only::Ranked
                } else if across {
                    central::Only::Across
                } else if goes_on {
                    central::Only::GoesOn
                } else if more {
                    central::Only::More
                } else if ai_players_only {
                    central::Only::AiPlayers
                } else {
                    central::Only::Everything
                },
                next.as_deref(),
            ),
        ),
        Central::Chat {
            filter,
            old_client,
            servers_only,
        } => (
            "central chat",
            central::chat(&central::Chat {
                filter: filter.as_deref(),
                old_client: old_client.as_deref(),
                servers_only,
            }),
        ),
        Central::Client {
            monitor,
            challenges,
            advent,
            hold_seconds,
        } => (
            "central client",
            central::client(&monitor, challenges, advent, hold_seconds),
        ),
    }
}

#[cfg(test)]
mod tests {
    /// clap finds a clash of names only when a command is read, and then
    /// every command fails.
    #[test]
    fn the_command_line_holds_together() {
        <super::Cli as clap::CommandFactory>::command().debug_assert();
    }
}
