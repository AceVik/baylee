//! A profile-guided build, as a release makes one.
//!
//! The steps, each of which stops the build if it fails:
//!
//! 1. Build `engine_perf` instrumented.
//! 2. Play the fixed games with it ([`TRAINED_ON`]), which writes the counts.
//! 3. Merge the counts into a profile. It belongs to this commit alone: nothing
//!    reads a profile another commit made.
//! 4. Build what ships with the profile, and `engine_perf` beside it in the same
//!    `cargo` run, so that the two share every crate and every feature.
//! 5. Build `engine_perf` as a plain build.
//! 6. Hold the two to each other: their `--verify` output must be byte-equal,
//!    state hashes included, in every shape of [`PROVEN_ON`].
//! 7. Require the profile to have taken, from what the compiler reports in step
//!    4: at most [`MOST_UNMATCHED_PERCENT`] of the profile's functions may be
//!    left without counts. A profile that matches nothing still plays the same
//!    games, so step 6 cannot see it, and it is an unprofiled build under another
//!    name: selecting different crates in steps 1 and 4 did that, gaining 3 to 6 %
//!    where a working profile gains about 30 %. This is the compiler's own count
//!    and not a stopwatch, so a busy machine cannot stop a good release.
//!
//! Every build starts from empty target directories. The flag reaches rustc past
//! cargo, which cannot see it, so a crate no commit touched would otherwise keep
//! the code an earlier commit's profile made.
//!
//! There is no fallback. [`Plan::build`] answers the directory of the profiled
//! binaries or a [`Failure`], and a caller that gets a failure stops the release:
//! an unprofiled build never ships silently. What does not link the engine learns
//! nothing here and is left out of [`Plan::ship`] (`docs/releasing.md`).
//!
//! The flags reach the workspace's own crates only, through
//! `RUSTC_WORKSPACE_WRAPPER` ([`wrap_rustc`]), and never through `RUSTFLAGS`, which
//! would change every dependency's build as well.
//!
//! [`ClientPlan`] takes the same steps for the desktop client, and
//! [`TrainingPlan`] for the trained AI's training binaries, `eval4` and
//! `convert4`, whose workload and proof the caller brings.

use std::{
    env,
    ffi::{OsStr, OsString},
    fmt, fs,
    path::{Path, PathBuf},
    process::Command,
};

/// How the flags reach [`wrap_rustc`], parted by [`FLAG_SEPARATOR`].
const FLAGS: &str = "BAYLEE_PGO_RUSTC_FLAGS";
const FLAG_SEPARATOR: char = '\x1f';

/// What the compiler says of a function it found no counts for, when asked.
const REPORT_UNMATCHED: &str = "-Cllvm-args=-pgo-warn-missing-function";
const UNMATCHED: &str = "no profile data available for function";

/// The workload's package and binary (`crates/baylee-perf`).
const PACKAGE: &str = "baylee-perf";
const WORKLOAD: &str = "engine_perf";

/// The shapes a profile trains on: a live table first, then the house's games.
pub const TRAINED_ON: [&str; 2] = ["frames", "house"];

/// The shapes a profiled build is held to the plain one on.
pub const PROVEN_ON: [&str; 3] = ["house", "frames", "decide"];

/// The share of a profile's functions the compiler may find no counts for.
///
/// Measured on the engine server: a working profile leaves 1 518 of 14 978
/// functions without counts, 10 %, all of them in `baylee-engine-server`'s own
/// crate and in what is now `baylee-engine-runner`, which the workload does not
/// run. A selection that differs between the two builds leaves 14 156, 95 %, across every crate.
pub const MOST_UNMATCHED_PERCENT: usize = 25;

/// The libraries the desktop harness renames. `dev-control` changes Cargo's
/// metadata for each crate it switches a feature on in, and with it for every
/// library above that crate, whether that one has a feature of its own or not:
/// the world UI stands on the world renderer, the account and the seat on
/// `baylee-quick`. Give each library one distinct identity across training and
/// shipping. A test of `baylee-tools` (`every_library_the_harness_renames_is_pinned`)
/// holds the list to what Cargo resolves.
pub const PINNED_CRATES: [&str; 9] = [
    "baylee_account",
    "baylee_client",
    "baylee_client_mcp",
    "baylee_client_table",
    "baylee_client_world",
    "baylee_client_world_ui",
    "baylee_party_client",
    "baylee_quick",
    "baylee_seat",
];

/// The renderer's own crates, and how a function of each reads in a mangled
/// name. Each is held to the profile on its own: a crate whose hash or whose
/// codegen units differ between the harness build and the shipped one loses
/// its counts alone, which the whole's share hides while the crate is small.
/// `baylee_client_kit` has no `dev-control` feature and is not pinned.
/// `19baylee_client_table` is no part of `13baylee_client`, and the other way
/// round, so a table function never counts for the shell.
const RENDERER_CRATES: [(&str, &str); 3] = [
    ("baylee_client", "13baylee_client"),
    ("baylee_client_table", "19baylee_client_table"),
    ("baylee_client_kit", "17baylee_client_kit"),
];

/// Tells [`wrap_rustc`] which crates to pin, as names parted by commas (one name
/// is a list of one), and to leave what is not built for the target alone.
const PIN: &str = "BAYLEE_PGO_PIN_CRATE";

/// The fewest functions a client's training may reach. A run through the lobby
/// alone reaches more than this; a client that died at the door does not.
const FEWEST_CLIENT_FUNCTIONS: usize = 50_000;

/// The share of a client's functions the compiler may find no counts for.
pub const MOST_UNMATCHED_CLIENT_PERCENT: usize = 5;

/// The share of a training binary's functions the compiler may find no counts
/// for ([`TrainingPlan`]). Not measured yet: the engine's figure, until the
/// first whole run prints what a working profile leaves. Both binaries run
/// whole, so every function they link has a record, and a selection that
/// differs between the builds leaves nearly all of them without.
pub const MOST_UNMATCHED_TRAINING_PERCENT: usize = MOST_UNMATCHED_PERCENT;

/// Lines of a failed build's output kept in its [`Failure`].
const ERROR_LINES: usize = 30;

/// Why a profile-guided build stopped.
#[derive(Debug, PartialEq, Eq)]
pub struct Failure(pub String);

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Failure {}

mod engine;
pub use engine::{EngineArtifact, Plan};

mod client;
pub use client::{ClientBuild, ClientPlan, SHIPPED_PROGRAMS};

mod training;
pub use training::{Coverage, Instrumented, TrainingBinary, TrainingBuild, TrainingPlan};

/// Runs a build and answers what the compiler said.
fn output_of(build: &mut Command, what: &str) -> Result<String, Failure> {
    let output = build
        .output()
        .map_err(|e| Failure(format!("{what}: {e}")))?;
    let said = String::from_utf8_lossy(&output.stderr).into_owned();
    if output.status.success() {
        return Ok(said);
    }
    let last: Vec<&str> = said.lines().rev().take(ERROR_LINES).collect();
    let last: Vec<&str> = last.into_iter().rev().collect();
    Err(Failure(format!(
        "{what}: {}\n{}",
        output.status,
        last.join("\n")
    )))
}

fn run(command: &mut Command, what: &str) -> Result<(), Failure> {
    match command.status() {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(Failure(format!("{what}: {status}"))),
        Err(e) => Err(Failure(format!("{what}: {e}"))),
    }
}

/// Stops when the training left no counts: a program killed instead of ended
/// writes none, and an empty merge would make a build with no profile.
fn require_counts_written(raw: &Path) -> Result<(), Failure> {
    let entries = fs::read_dir(raw).map_err(|e| Failure(format!("{}: {e}", raw.display())))?;
    let written = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.metadata().is_ok_and(|file| file.len() > 0))
        .count();
    if written == 0 {
        return Err(Failure(format!(
            "the training left no counts in {}",
            raw.display()
        )));
    }
    Ok(())
}

fn clear_directory(path: &Path) -> Result<(), Failure> {
    match fs::remove_dir_all(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(Failure(format!("clearing {}: {error}", path.display()))),
    }
}

/// This toolchain's `llvm-profdata`, which has to be the one rustc's LLVM wrote
/// the counts for: the toolchain component `llvm-tools`.
///
/// # Errors
/// [`Failure`] when `rustc` cannot be asked or the component is missing.
pub fn profdata(rustc: &OsStr) -> Result<PathBuf, Failure> {
    let ask = |args: &[&str]| -> Result<String, Failure> {
        let output = Command::new(rustc)
            .args(args)
            .output()
            .map_err(|e| Failure(format!("asking rustc: {e}")))?;
        if !output.status.success() {
            return Err(Failure(format!("asking rustc: {}", output.status)));
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    };
    let sysroot = ask(&["--print", "sysroot"])?;
    let version = ask(&["-vV"])?;
    let host = version
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .ok_or_else(|| Failure("rustc names no host".to_owned()))?;
    let tool = Path::new(sysroot.trim())
        .join("lib/rustlib")
        .join(host)
        .join("bin")
        .join(format!("llvm-profdata{}", env::consts::EXE_SUFFIX));
    if tool.is_file() {
        Ok(tool)
    } else {
        Err(Failure(format!(
            "{} is missing: rustup component add llvm-tools",
            tool.display()
        )))
    }
}

/// Runs rustc with the build's flags when cargo started this process in its place,
/// and answers its exit status; `None` when it did not, and the program goes on.
///
/// Call it first in `main` of a program named as [`Plan::wrapper`].
#[must_use]
pub fn wrap_rustc() -> Option<i32> {
    let flags = env::var(FLAGS).ok()?;
    let mut args: Vec<OsString> = env::args_os().skip(1).collect();
    if args.is_empty() {
        return None;
    }
    let rustc = args.remove(0);
    let pin = env::var(PIN).ok();
    let mut read = in_full(&args);
    if let Some(names) = &pin {
        for name in pinned_names(names) {
            pin_metadata(&mut args, name);
            pin_argfiles(&args, &read, name);
            pin_metadata(&mut read, name);
        }
    }
    let mut compile = Command::new(rustc);
    compile.args(&args);
    if pin.is_none() || built_for_the_target(&read) {
        compile.args(flags.split(FLAG_SEPARATOR).filter(|flag| !flag.is_empty()));
    }
    Some(
        compile
            .status()
            .map_or(1, |status| status.code().unwrap_or(1)),
    )
}

/// The crate names of a [`PIN`] value: one name, or several parted by commas.
fn pinned_names(value: &str) -> impl Iterator<Item = &str> {
    value
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
}

/// The arguments with their argument files opened. Cargo moves a command line too
/// long for the system into a file named `@path`, one argument a line, and on
/// Windows the client's crate, with its hundreds of `--extern`, is one of those.
fn in_full(args: &[OsString]) -> Vec<OsString> {
    let mut read = Vec::with_capacity(args.len());
    for arg in args {
        match argfile(arg).and_then(|file| fs::read_to_string(file).ok()) {
            Some(lines) => read.extend(lines.lines().map(OsString::from)),
            None => read.push(arg.clone()),
        }
    }
    read
}

/// The file an `@path` argument names.
fn argfile(arg: &OsStr) -> Option<PathBuf> {
    arg.to_str()?.strip_prefix('@').map(PathBuf::from)
}

/// Pins inside the argument files, which is where the hash then is.
fn pin_argfiles(args: &[OsString], read: &[OsString], name: &str) {
    let mut pinned = read.to_vec();
    pin_metadata(&mut pinned, name);
    if pinned == read {
        return;
    }
    for file in args.iter().filter_map(|arg| argfile(arg)) {
        let Ok(text) = fs::read_to_string(&file) else {
            continue;
        };
        let lines: Vec<String> = text
            .lines()
            .map(|line| {
                if line.starts_with("metadata=") {
                    format!("metadata=baylee-pgo-{name}")
                } else {
                    line.to_owned()
                }
            })
            .collect();
        let _ = fs::write(&file, lines.join("\n"));
    }
}

/// Whether this is a crate that ends up in the binary. Cargo names the target
/// only there: not for a build script or a macro, which run on this machine
/// during the build and would leave their own counts, nor for a question to
/// rustc, which compiles nothing.
fn built_for_the_target(args: &[OsString]) -> bool {
    args.iter().any(|arg| arg == "--crate-name")
        && args
            .iter()
            .any(|arg| arg == "--target" || arg.to_string_lossy().starts_with("--target="))
}

/// Gives the library `name` the same hash in every build, by what it is called
/// rather than by the features cargo hashed.
fn pin_metadata(args: &mut [OsString], name: &str) {
    let named = args
        .windows(2)
        .any(|pair| pair[0] == "--crate-name" && pair[1] == name);
    let binary = args
        .windows(2)
        .any(|pair| pair[0] == "--crate-type" && pair[1] == "bin");
    if !named || binary {
        return;
    }
    for arg in args.iter_mut() {
        if arg.to_string_lossy().starts_with("metadata=") {
            *arg = OsString::from(format!("metadata=baylee-pgo-{name}"));
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    /// `llvm-profdata`: merges into an empty file, and shows a hundred functions.
    const PROFDATA: &str = r#"[ "$1" = merge ] && : > "$3"
[ "$1" = show ] && echo "Total functions: 100"
exit 0"#;

    /// A stand-in for a program: a file of shell, written by the test.
    fn program(path: &Path, body: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// A plan whose cargo drops an `engine_perf` into the target directory it is
    /// told, printing `plain_says` or `profiled_says`, and logs what it is asked.
    fn plan(root: &Path, plain_says: &str, profiled_says: &str, cargo_fails_on: &str) -> Plan {
        let cargo = root.join("bin/cargo");
        let log = root.join("log");
        program(
            &cargo,
            &format!(
                r#"echo "$CARGO_TARGET_DIR|$RUSTC_WORKSPACE_WRAPPER|$BAYLEE_PGO_RUSTC_FLAGS|$*" >> {log}
if [ -n "{cargo_fails_on}" ]; then
  case "$CARGO_TARGET_DIR" in *{cargo_fails_on}*) exit 3;; esac
fi
mkdir -p "$CARGO_TARGET_DIR/release"
case "$CARGO_TARGET_DIR" in
  *profiled*) says='{profiled_says}';;
  *) says='{plain_says}';;
esac
printf '#!/bin/sh\necho "$1" >> {log}.played\necho %s\n' "$says" > "$CARGO_TARGET_DIR/release/engine_perf"
chmod +x "$CARGO_TARGET_DIR/release/engine_perf""#,
                log = log.display(),
            ),
        );
        let profdata = root.join("bin/llvm-profdata");
        program(&profdata, PROFDATA);
        Plan {
            cargo,
            profdata,
            wrapper: root.join("bin/wrapper"),
            root: root.to_owned(),
            work: root.join("work"),
            targets: root.join("targets"),
            plain: root.join("plain"),
            profile: "release".to_owned(),
            ship: vec!["-p".to_owned(), "baylee-engine-server".to_owned()],
        }
    }

    #[test]
    fn a_build_trains_on_this_commit_and_proves_itself_against_the_plain_build() {
        let dir = tempfile::tempdir().unwrap();
        let chosen = plan(dir.path(), "same", "same", "").for_artifact(EngineArtifact::Standard);
        let out = chosen.build().unwrap();
        assert_eq!(out, dir.path().join("targets/standard/profiled/release"));
        let log = fs::read_to_string(dir.path().join("log")).unwrap();
        let builds: Vec<&str> = log.lines().collect();
        assert_eq!(builds.len(), 3, "{log}");
        assert!(builds[0].contains("generate|") && builds[0].contains("-Cprofile-generate="));
        assert!(builds[1].contains("profiled|") && builds[1].contains("-Cprofile-use="));
        // Selected alike, or the counts would name other functions.
        assert!(builds[0].contains("-p baylee-engine-server"), "{log}");
        assert!(builds[1].contains("-p baylee-engine-server"), "{log}");
        assert!(builds[2].contains("-p baylee-engine-server"), "{log}");
        assert!(
            builds[2].contains("standard||"),
            "no wrapper on a plain build: {log}"
        );
        for build in &builds {
            assert!(build.ends_with(&chosen.ship.join(" ")), "{log}");
        }
        let played = fs::read_to_string(dir.path().join("log.played")).unwrap();
        assert_eq!(
            played.lines().collect::<Vec<_>>(),
            [
                "frames", "house", "house", "house", "frames", "frames", "decide", "decide"
            ]
        );
    }

    #[test]
    fn a_profiled_build_that_plays_differently_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let failure = plan(dir.path(), "same", "other", "").build().unwrap_err();
        assert!(failure.0.contains("does not play house"), "{failure}");
    }

    /// A plan whose profiled build reports `unmatched` functions without counts.
    fn reporting(root: &Path, unmatched: usize) -> Plan {
        let mut plan = plan(root, "same", "same", "");
        let reports = root.join("bin/cargo-reports");
        program(
            &reports,
            &format!(
                r#"{} "$@" || exit $?
case "$CARGO_TARGET_DIR" in *profiled*)
  i=0; while [ $i -lt {unmatched} ]; do
    echo "warning: no profile data available for function f$i" >&2; i=$((i+1))
  done;;
esac"#,
                plan.cargo.display()
            ),
        );
        plan.cargo = reports;
        plan
    }

    /// A profile that matched nothing plays the same games, so the proof cannot
    /// see it; the failure names the compiler's figures.
    #[test]
    fn a_profile_the_compiler_found_no_counts_for_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let failure = reporting(dir.path(), 60).build().unwrap_err();
        assert!(failure.0.contains("took no effect"), "{failure}");
        assert!(failure.0.contains("60 functions against 100"), "{failure}");
    }

    #[test]
    fn a_few_functions_without_counts_are_a_working_profile() {
        let dir = tempfile::tempdir().unwrap();
        reporting(dir.path(), MOST_UNMATCHED_PERCENT)
            .build()
            .unwrap();
    }

    /// The flag reaches rustc past cargo, so a target directory kept from an
    /// earlier commit would keep that commit's profile in every crate left alone.
    #[test]
    fn a_build_starts_from_empty_target_directories() {
        let dir = tempfile::tempdir().unwrap();
        let plan = plan(dir.path(), "same", "same", "");
        let stale = plan.targets.join("profiled/stale");
        fs::create_dir_all(stale.parent().unwrap()).unwrap();
        fs::write(&stale, b"").unwrap();
        plan.build().unwrap();
        assert!(!stale.exists());
    }

    #[test]
    fn every_failed_build_stops_it() {
        for step in ["generate", "profiled", "plain"] {
            let dir = tempfile::tempdir().unwrap();
            let failure = plan(dir.path(), "same", "same", step).build().unwrap_err();
            assert!(failure.0.contains(step), "{step}: {failure}");
        }
    }

    #[test]
    fn a_failed_merge_stops_the_build() {
        let dir = tempfile::tempdir().unwrap();
        let plan = plan(dir.path(), "same", "same", "");
        program(&plan.profdata, "exit 7");
        let failure = plan.build().unwrap_err();
        assert!(failure.0.contains("merging"), "{failure}");
    }

    #[test]
    fn a_failed_training_run_stops_the_build() {
        let dir = tempfile::tempdir().unwrap();
        let mut plan = plan(dir.path(), "same", "same", "");
        let cargo = dir.path().join("bin/cargo-no-workload");
        program(&cargo, r#"mkdir -p "$CARGO_TARGET_DIR/release""#);
        plan.cargo = cargo;
        let failure = plan.build().unwrap_err();
        assert!(failure.0.contains("training on frames"), "{failure}");
    }

    #[test]
    fn a_toolchain_without_the_component_says_so() {
        let dir = tempfile::tempdir().unwrap();
        let rustc = dir.path().join("rustc");
        program(
            &rustc,
            &format!(
                r#"[ "$1" = --print ] && echo {}; [ "$1" = -vV ] && echo "host: x"; exit 0"#,
                dir.path().display()
            ),
        );
        let failure = profdata(rustc.as_os_str()).unwrap_err();
        assert!(
            failure.0.contains("rustup component add llvm-tools"),
            "{failure}"
        );
        let tool = dir.path().join("lib/rustlib/x/bin/llvm-profdata");
        program(&tool, "exit 0");
        assert_eq!(profdata(rustc.as_os_str()).unwrap(), tool);
    }
}

#[cfg(test)]
mod pin_tests {
    use super::*;

    fn args(words: &[&str]) -> Vec<OsString> {
        words.iter().map(OsString::from).collect()
    }

    /// Two builds that differ by a feature end up with one hash for the library.
    #[test]
    fn the_client_library_gets_one_hash_in_both_builds() {
        let mut with_harness = args(&["--crate-name", "baylee_client", "-C", "metadata=aaa"]);
        let mut shipped = args(&["--crate-name", "baylee_client", "-C", "metadata=bbb"]);
        pin_metadata(&mut with_harness, "baylee_client");
        pin_metadata(&mut shipped, "baylee_client");
        assert_eq!(with_harness, shipped);
    }

    /// Every other crate keeps what cargo gave it, and so does the binary of the
    /// same name, which links the library.
    #[test]
    fn nothing_else_is_pinned() {
        let other = args(&["--crate-name", "bevy_ui", "-C", "metadata=aaa"]);
        let mut pinned = other.clone();
        pin_metadata(&mut pinned, "baylee_client");
        assert_eq!(pinned, other);
        let binary = args(&[
            "--crate-name",
            "baylee_client",
            "--crate-type",
            "bin",
            "-C",
            "metadata=aaa",
        ]);
        let mut pinned = binary.clone();
        pin_metadata(&mut pinned, "baylee_client");
        assert_eq!(pinned, binary);
    }

    /// On Windows a long command line arrives as a file: the hash is pinned there,
    /// and what the file says counts as said.
    #[test]
    fn an_argument_file_is_read_and_pinned_like_a_command_line() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("rustc-args");
        fs::write(
            &file,
            "--crate-name\nbaylee_client\n--target\nx86_64-pc-windows-msvc\n-C\nmetadata=aaa\n",
        )
        .unwrap();
        let args = vec![OsString::from(format!("@{}", file.display()))];
        let read = in_full(&args);
        assert!(built_for_the_target(&read));
        pin_argfiles(&args, &read, "baylee_client");
        let text = fs::read_to_string(&file).unwrap();
        assert!(text.contains("metadata=baylee-pgo-baylee_client"), "{text}");
        assert!(!text.contains("metadata=aaa"), "{text}");
    }

    /// The pin is a list, and a single name is still read as one.
    #[test]
    fn the_pin_is_a_list_and_one_name_is_a_list_of_one() {
        assert_eq!(
            pinned_names("baylee_client").collect::<Vec<_>>(),
            ["baylee_client"]
        );
        let names = PINNED_CRATES.join(",");
        assert_eq!(pinned_names(&names).collect::<Vec<_>>(), PINNED_CRATES);
        assert_eq!(pinned_names(" a, ,b,").collect::<Vec<_>>(), ["a", "b"]);
    }

    /// Exercise the names that depend on the desktop harness, including the
    /// indirect world UI dependency. A shared hash would alias two libraries.
    #[test]
    fn harness_dependent_libraries_keep_their_own_identity_in_both_builds() {
        for library in [
            "baylee_client",
            "baylee_client_table",
            "baylee_client_mcp",
            "baylee_client_world",
            "baylee_client_world_ui",
        ] {
            let expected = OsString::from(format!("metadata=baylee-pgo-{library}"));
            for metadata in ["metadata=training", "metadata=shipping"] {
                let mut command = args(&["--crate-name", library, "-C", metadata]);
                for name in PINNED_CRATES {
                    pin_metadata(&mut command, name);
                }
                assert_eq!(command[3], expected, "{library} with {metadata}");
            }
        }
    }

    #[test]
    fn a_build_script_and_a_question_to_rustc_get_no_flags() {
        let crate_for_the_target = args(&["--crate-name", "bevy_ui", "--target", "aarch64"]);
        assert!(built_for_the_target(&crate_for_the_target));
        assert!(!built_for_the_target(&args(&[
            "--crate-name",
            "build_script_build"
        ])));
        assert!(!built_for_the_target(&args(&[
            "--target", "aarch64", "--print", "cfg"
        ])));
    }
}
