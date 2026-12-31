//! The trained AI's training binaries: `eval4`, which plays the collections,
//! and `convert4`, which turns their records into datasets (`baylee-train`,
//! cargo profile `selfplay`).
//!
//! The steps are the engine's ([`crate::Plan`]), for two binaries that a
//! training runtime builds with different selections: `eval4` with
//! `onnx-cuda`, `convert4` with the crate's default features, which link no
//! ONNX Runtime ([`TrainingBinary::cargo_args`]). Each is built in a `cargo`
//! run of its own with exactly that selection, three times: instrumented,
//! profiled and plain. The two runs of one kind share a target directory, so
//! a crate both select alike is compiled once, with the same flags either way.
//! All three directories are emptied first ([`TrainingPlan::targets`]).
//!
//! 1. Build both instrumented, the flag on the workspace's crates alone.
//! 2. Run the caller's workload ([`Instrumented`]): each binary writes its
//!    counts into a directory of its own.
//! 3. Merge each binary's counts on their own, which says how many functions
//!    each one recorded, then all of them into the one profile both builds use.
//! 4. Build both from that profile, and hold each build's report of functions
//!    without counts to what its binary recorded
//!    ([`MOST_UNMATCHED_TRAINING_PERCENT`]).
//! 5. Build both plainly.
//! 6. Run the caller's proof on the plain and the profiled binaries.
//!
//! The ONNX Runtime is a library of its own and gets no flag: what is profiled
//! is the engine, the house, the encoders and the records, which is where a
//! collection's CPU time goes beside the net.

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

use super::{
    FLAG_SEPARATOR, FLAGS, Failure, MOST_UNMATCHED_TRAINING_PERCENT, REPORT_UNMATCHED, UNMATCHED,
    clear_directory, output_of, require_counts_written, run,
};

/// The crate both binaries are in.
const PACKAGE: &str = "baylee-train";

/// Where the counts of what runs during the instrumented builds go: the
/// workspace's build scripts, which get the flag as its crates do.
const BUILD_COUNTS: &str = "build";

/// One binary of a training runtime.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrainingBinary {
    /// The collections and evaluations (`crates/baylee-train/src/bin/eval4`).
    Eval4,
    /// Records into datasets (`crates/baylee-train/src/bin/convert4`).
    Convert4,
}

impl TrainingBinary {
    /// Both, in the order they are built and run.
    pub const ALL: [Self; 2] = [Self::Eval4, Self::Convert4];

    /// The binary's name, and that of the directory of its counts.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Eval4 => "eval4",
            Self::Convert4 => "convert4",
        }
    }

    /// The selection a training runtime builds it with
    /// (`docs/trained-ai.md` §"Bringing a model onto a new catalog, step by
    /// step"), the same in its instrumented, profiled and plain builds: a
    /// feature changes its crate's hash, and with it the name of every
    /// function in that crate.
    #[must_use]
    pub fn cargo_args(self) -> Vec<String> {
        let mut args = vec!["-p", PACKAGE, "--bin", self.name()];
        if self == Self::Eval4 {
            args.extend(["--features", "onnx-cuda"]);
        }
        args.into_iter().map(str::to_owned).collect()
    }
}

/// One profile-guided build of the training binaries.
#[derive(Clone, Debug)]
pub struct TrainingPlan {
    /// The `cargo` to run.
    pub cargo: PathBuf,
    /// The `llvm-profdata` of this toolchain ([`crate::profdata`]).
    pub profdata: PathBuf,
    /// A program that calls [`crate::wrap_rustc`] first.
    pub wrapper: PathBuf,
    /// The checkout, as it stands.
    pub root: PathBuf,
    /// Where the counts and the profiles go.
    pub work: PathBuf,
    /// Where the instrumented, the profiled and the plain builds keep their
    /// target directories (`generate`, `profiled`, `plain`). Emptied first: see
    /// the crate's comment. The plain one too, because the proof compares
    /// records that carry the build's stamp (`baylee_build`), and a used
    /// directory can keep a stamp the tree no longer has: its build script
    /// runs again when the commit moves, not when the tree is edited.
    pub targets: PathBuf,
    /// The cargo profile: `selfplay`.
    pub profile: String,
}

/// The instrumented binaries, as the workload of [`TrainingPlan::build`] gets
/// them.
#[derive(Clone, Debug)]
pub struct Instrumented<'a> {
    binaries: PathBuf,
    raw: &'a Path,
}

impl Instrumented<'_> {
    /// Where the instrumented `binary` is.
    #[must_use]
    pub fn binary(&self, binary: TrainingBinary) -> PathBuf {
        self.binaries
            .join(format!("{}{}", binary.name(), env::consts::EXE_SUFFIX))
    }

    /// What a run of `binary` sets `LLVM_PROFILE_FILE` to: a file per process
    /// in that binary's own directory.
    #[must_use]
    pub fn counts(&self, binary: TrainingBinary) -> PathBuf {
        self.raw.join(binary.name()).join("%m_%p.profraw")
    }
}

/// What the compiler said of one binary's profiled build.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Coverage {
    /// The binary.
    pub binary: TrainingBinary,
    /// The functions its run recorded.
    pub functions: usize,
    /// The functions of its profiled build the compiler found no counts for.
    pub unmatched: usize,
}

impl Coverage {
    fn require_counts_used(&self) -> Result<(), Failure> {
        if self.functions == 0
            || self.unmatched * 100 > self.functions * MOST_UNMATCHED_TRAINING_PERCENT
        {
            return Err(Failure(format!(
                "the profile took no effect on {}: the compiler found no counts for {} \
                 functions against {} its run recorded, and {MOST_UNMATCHED_TRAINING_PERCENT} % \
                 is the most allowed",
                self.binary.name(),
                self.unmatched,
                self.functions
            )));
        }
        Ok(())
    }
}

/// What a finished [`TrainingPlan`] made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrainingBuild {
    /// The directory of the profiled binaries.
    pub binaries: PathBuf,
    /// The directory of the plain binaries they were proven against.
    pub plain: PathBuf,
    /// The merged profile both were built from.
    pub profile: PathBuf,
    /// Each binary's figures, in [`TrainingBinary::ALL`]'s order.
    pub coverage: Vec<Coverage>,
}

impl TrainingPlan {
    /// Builds instrumented, has `train` run the workload, builds from its
    /// counts, builds plainly, and has `prove` hold the plain binaries'
    /// directory (first) and the profiled one's (second) to each other.
    ///
    /// # Errors
    /// [`Failure`] at the first step that fails, when a binary's run left no
    /// counts, when the profile did not reach a binary's build, and when
    /// `prove` refuses.
    pub fn build(
        &self,
        train: impl FnOnce(&Instrumented<'_>) -> Result<(), Failure>,
        prove: impl FnOnce(&Path, &Path) -> Result<(), Failure>,
    ) -> Result<TrainingBuild, Failure> {
        let raw = self.work.join("raw");
        let generate = self.targets.join("generate");
        let profiled = self.targets.join("profiled");
        let plain = self.targets.join("plain");
        for dir in [&raw, &generate, &profiled, &plain] {
            clear_directory(dir)?;
        }
        for name in TrainingBinary::ALL
            .map(TrainingBinary::name)
            .into_iter()
            .chain([BUILD_COUNTS])
        {
            let dir = raw.join(name);
            fs::create_dir_all(&dir).map_err(|e| Failure(format!("{}: {e}", dir.display())))?;
        }

        let flag = format!("-Cprofile-generate={}", raw.join(BUILD_COUNTS).display());
        for binary in TrainingBinary::ALL {
            self.cargo(&generate, &[&flag], binary)?;
        }
        train(&Instrumented {
            binaries: self.out(&generate),
            raw: &raw,
        })?;

        let mut coverage = Vec::new();
        let mut inputs = Vec::new();
        for binary in TrainingBinary::ALL {
            let counts = raw.join(binary.name());
            require_counts_written(&counts)?;
            let own = self.work.join(format!("{}.profdata", binary.name()));
            self.merge(
                &own,
                &[counts],
                &format!("merging the counts of {}", binary.name()),
            )?;
            coverage.push(Coverage {
                binary,
                functions: self.functions(&own)?,
                unmatched: 0,
            });
            inputs.push(own);
        }
        if require_counts_written(&raw.join(BUILD_COUNTS)).is_ok() {
            inputs.push(raw.join(BUILD_COUNTS));
        }
        let merged = self.work.join("merged.profdata");
        self.merge(&merged, &inputs, "merging the counts")?;

        let flag = format!("-Cprofile-use={}", merged.display());
        for figures in &mut coverage {
            let report = self.cargo(&profiled, &[&flag, REPORT_UNMATCHED], figures.binary)?;
            figures.unmatched = report.matches(UNMATCHED).count();
            figures.require_counts_used()?;
        }
        for binary in TrainingBinary::ALL {
            self.cargo(&plain, &[], binary)?;
        }
        prove(&self.out(&plain), &self.out(&profiled))?;
        Ok(TrainingBuild {
            binaries: self.out(&profiled),
            plain: self.out(&plain),
            profile: merged,
            coverage,
        })
    }

    fn merge(&self, into: &Path, inputs: &[PathBuf], what: &str) -> Result<(), Failure> {
        run(
            Command::new(&self.profdata)
                .arg("merge")
                .arg("-o")
                .arg(into)
                .args(inputs),
            what,
        )
    }

    /// The functions a profile holds.
    fn functions(&self, profile: &Path) -> Result<usize, Failure> {
        let output = Command::new(&self.profdata)
            .arg("show")
            .arg(profile)
            .output()
            .map_err(|e| Failure(format!("reading {}: {e}", profile.display())))?;
        if !output.status.success() {
            return Err(Failure(format!(
                "reading {}: {}",
                profile.display(),
                output.status
            )));
        }
        let shown = String::from_utf8_lossy(&output.stdout);
        shown
            .lines()
            .find_map(|line| line.strip_prefix("Total functions: "))
            .and_then(|count| count.trim().parse().ok())
            .ok_or_else(|| {
                Failure(format!(
                    "{} names no function count: {shown}",
                    profile.display()
                ))
            })
    }

    /// Where a target directory's binaries are.
    fn out(&self, target: &Path) -> PathBuf {
        target.join(if self.profile == "dev" {
            "debug"
        } else {
            &self.profile
        })
    }

    /// Builds `binary` in `target` with its selection and `flags` on the
    /// workspace's crates, and answers what the compiler said. A plain build
    /// gets no wrapper, whatever this process was started with.
    fn cargo(
        &self,
        target: &Path,
        flags: &[&str],
        binary: TrainingBinary,
    ) -> Result<String, Failure> {
        let what = format!("building {} in {}", binary.name(), target.display());
        let mut build = Command::new(&self.cargo);
        build
            .args(["build", "--locked", "--profile", &self.profile])
            .args(binary.cargo_args())
            .current_dir(&self.root)
            .env("CARGO_TARGET_DIR", target);
        if flags.is_empty() {
            build
                .env_remove("RUSTC_WORKSPACE_WRAPPER")
                .env_remove(FLAGS);
        } else {
            build
                .env("RUSTC_WORKSPACE_WRAPPER", &self.wrapper)
                .env(FLAGS, flags.join(&FLAG_SEPARATOR.to_string()));
        }
        output_of(&mut build, &what)
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    /// `llvm-profdata`: merges into an empty file, shows a hundred functions,
    /// and logs what it is asked.
    fn profdata(path: &Path) {
        program(
            path,
            &format!(
                r#"echo "$*" >> {log}
if [ "$1" = merge ]; then
  shift
  while [ $# -gt 0 ]; do
    if [ "$1" = -o ]; then : > "$2"; shift; fi
    shift
  done
fi
[ "$1" = show ] && echo "Total functions: 100"
exit 0"#,
                log = path.with_extension("log").display()
            ),
        );
    }

    fn program(path: &Path, body: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// A plan whose cargo drops the binary it is asked for into the target
    /// directory it is told, logs what it is asked, fails in a directory whose
    /// path holds `fails_in`, and in a profiled build of `unmatched.0` reports
    /// `unmatched.1` functions without counts. An instrumented build leaves
    /// counts where a build script's would go.
    fn plan(root: &Path, fails_in: &str, unmatched: (&str, usize)) -> TrainingPlan {
        let cargo = root.join("bin/cargo");
        let log = root.join("log");
        program(
            &cargo,
            &format!(
                r#"echo "$CARGO_TARGET_DIR|$RUSTC_WORKSPACE_WRAPPER|$BAYLEE_PGO_RUSTC_FLAGS|$*" >> {log}
if [ -n "{fails_in}" ]; then
  case "$CARGO_TARGET_DIR" in *{fails_in}*) exit 3;; esac
fi
bin=""; previous=""
for arg in "$@"; do
  [ "$previous" = --bin ] && bin="$arg"
  previous="$arg"
done
case "$BAYLEE_PGO_RUSTC_FLAGS" in
  -Cprofile-generate=*) echo build > "${{BAYLEE_PGO_RUSTC_FLAGS#-Cprofile-generate=}}/default_1.profraw";;
esac
mkdir -p "$CARGO_TARGET_DIR/selfplay"
printf '#!/bin/sh\nexit 0\n' > "$CARGO_TARGET_DIR/selfplay/$bin"
chmod +x "$CARGO_TARGET_DIR/selfplay/$bin"
case "$CARGO_TARGET_DIR" in *profiled*)
  if [ "$bin" = "{reported}" ]; then
    i=0; while [ $i -lt {count} ]; do
      echo "warning: no profile data available for function f$i" >&2; i=$((i+1))
    done
  fi;;
esac
exit 0"#,
                log = log.display(),
                reported = unmatched.0,
                count = unmatched.1,
            ),
        );
        let profdata_tool = root.join("bin/llvm-profdata");
        profdata(&profdata_tool);
        TrainingPlan {
            cargo,
            profdata: profdata_tool,
            wrapper: root.join("bin/wrapper"),
            root: root.to_owned(),
            work: root.join("work"),
            targets: root.join("targets"),
            profile: "selfplay".to_owned(),
        }
    }

    /// A workload that runs both binaries, each leaving counts.
    #[allow(
        clippy::unnecessary_wraps,
        reason = "it stands where the plan takes a workload that can fail"
    )]
    fn workload(instrumented: &Instrumented<'_>) -> Result<(), Failure> {
        for binary in TrainingBinary::ALL {
            assert!(instrumented.binary(binary).is_file(), "{binary:?}");
            let counts = instrumented.counts(binary);
            assert!(counts.ends_with(format!("{}/%m_%p.profraw", binary.name())));
            fs::write(counts.with_file_name("run.profraw"), b"counts").unwrap();
        }
        Ok(())
    }

    fn cargo_log(root: &Path) -> Vec<String> {
        fs::read_to_string(root.join("log"))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    #[test]
    fn each_binary_keeps_its_runtime_selection() {
        assert_eq!(
            TrainingBinary::Eval4.cargo_args(),
            [
                "-p",
                "baylee-train",
                "--bin",
                "eval4",
                "--features",
                "onnx-cuda"
            ]
        );
        // The runtime's convert4 links no ONNX Runtime.
        assert_eq!(
            TrainingBinary::Convert4.cargo_args(),
            ["-p", "baylee-train", "--bin", "convert4"]
        );
    }

    #[test]
    fn each_binary_is_selected_alike_in_its_three_builds_and_proven() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let chosen = plan(root, "", ("", 0));
        let mut proven = None;
        let built = chosen
            .build(workload, |plain, profiled| {
                proven = Some((plain.to_owned(), profiled.to_owned()));
                Ok(())
            })
            .unwrap();
        let plain = root.join("targets/plain/selfplay");
        let profiled = root.join("targets/profiled/selfplay");
        assert_eq!(proven, Some((plain.clone(), profiled.clone())));
        assert_eq!(built.binaries, profiled);
        assert_eq!(built.plain, plain);
        assert_eq!(built.profile, root.join("work/merged.profdata"));
        assert_eq!(
            built.coverage,
            TrainingBinary::ALL.map(|binary| Coverage {
                binary,
                functions: 100,
                unmatched: 0
            })
        );

        let log = cargo_log(root);
        assert_eq!(log.len(), 6, "{log:#?}");
        let kinds = [
            "generate", "generate", "profiled", "profiled", "plain", "plain",
        ];
        for (at, (build, kind)) in log.iter().zip(kinds).enumerate() {
            let binary = TrainingBinary::ALL[at % 2];
            assert!(build.contains(&format!("{kind}|")), "{build}");
            assert!(
                build.ends_with(&format!(
                    "build --locked --profile selfplay {}",
                    binary.cargo_args().join(" ")
                )),
                "{build}"
            );
        }
        let wrapper = root.join("bin/wrapper");
        for build in &log[..2] {
            assert!(
                build.contains(&format!("|{}|", wrapper.display())),
                "{build}"
            );
            assert!(build.contains("|-Cprofile-generate="), "{build}");
        }
        for build in &log[2..4] {
            assert!(build.contains("|-Cprofile-use="), "{build}");
            assert!(build.contains("-pgo-warn-missing-function|"), "{build}");
        }
        for build in &log[4..] {
            assert!(
                build.contains("plain|||build"),
                "no wrapper on a plain build: {build}"
            );
        }

        // Each binary's counts alone, then all of them, build scripts included.
        let merges: Vec<String> = fs::read_to_string(root.join("bin/llvm-profdata.log"))
            .unwrap()
            .lines()
            .filter(|line| line.starts_with("merge"))
            .map(str::to_owned)
            .collect();
        let work = root.join("work");
        assert_eq!(
            merges,
            [
                format!(
                    "merge -o {} {}",
                    work.join("eval4.profdata").display(),
                    work.join("raw/eval4").display()
                ),
                format!(
                    "merge -o {} {}",
                    work.join("convert4.profdata").display(),
                    work.join("raw/convert4").display()
                ),
                format!(
                    "merge -o {} {} {} {}",
                    work.join("merged.profdata").display(),
                    work.join("eval4.profdata").display(),
                    work.join("convert4.profdata").display(),
                    work.join("raw/build").display()
                ),
            ]
        );
    }

    /// convert4 is the second binary: a run of eval4 alone is half a profile.
    #[test]
    fn a_binary_whose_run_left_no_counts_stops_the_build() {
        let dir = tempfile::tempdir().unwrap();
        let chosen = plan(dir.path(), "", ("", 0));
        let failure = chosen
            .build(
                |instrumented| {
                    let counts = instrumented.counts(TrainingBinary::Eval4);
                    fs::write(counts.with_file_name("run.profraw"), b"counts").unwrap();
                    Ok(())
                },
                |_, _| panic!("nothing to prove"),
            )
            .unwrap_err();
        assert!(failure.0.contains("left no counts"), "{failure}");
        assert!(failure.0.contains("raw/convert4"), "{failure}");
        assert_eq!(
            cargo_log(dir.path()).len(),
            2,
            "no build after the training"
        );
    }

    #[test]
    fn a_failed_training_run_stops_the_build() {
        let dir = tempfile::tempdir().unwrap();
        let failure = plan(dir.path(), "", ("", 0))
            .build(
                |_| Err(Failure("the training: eval4 exited 101".into())),
                |_, _| panic!("nothing to prove"),
            )
            .unwrap_err();
        assert!(failure.0.contains("eval4 exited"), "{failure}");
    }

    /// A profile that matched nothing proves alike, so the proof cannot see
    /// it; the failure names the binary and the compiler's figures.
    #[test]
    fn a_profile_the_compiler_found_no_counts_for_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let failure = plan(dir.path(), "", ("convert4", 60))
            .build(workload, |_, _| panic!("nothing to prove"))
            .unwrap_err();
        assert!(
            failure.0.contains("took no effect on convert4"),
            "{failure}"
        );
        assert!(failure.0.contains("60 functions against 100"), "{failure}");
        assert!(
            !cargo_log(dir.path())
                .iter()
                .any(|build| build.contains("plain|")),
            "no plain build after a refusal"
        );
    }

    #[test]
    fn a_few_functions_without_counts_are_a_working_profile() {
        let dir = tempfile::tempdir().unwrap();
        let built = plan(dir.path(), "", ("eval4", MOST_UNMATCHED_TRAINING_PERCENT))
            .build(workload, |_, _| Ok(()))
            .unwrap();
        assert_eq!(built.coverage[0].unmatched, MOST_UNMATCHED_TRAINING_PERCENT);
        assert_eq!(built.coverage[1].unmatched, 0);
    }

    #[test]
    fn a_refused_proof_stops_the_build() {
        let dir = tempfile::tempdir().unwrap();
        let failure = plan(dir.path(), "", ("", 0))
            .build(workload, |_, _| {
                Err(Failure("games.jsonl differs at line 3".into()))
            })
            .unwrap_err();
        assert_eq!(failure.0, "games.jsonl differs at line 3");
    }

    #[test]
    fn every_failed_build_stops_it() {
        for step in ["generate", "profiled", "plain"] {
            let dir = tempfile::tempdir().unwrap();
            let failure = plan(dir.path(), step, ("", 0))
                .build(workload, |_, _| panic!("nothing to prove"))
                .unwrap_err();
            assert!(failure.0.contains(step), "{step}: {failure}");
        }
    }

    /// The flag reaches rustc past cargo, so a target directory kept from an
    /// earlier run would keep that run's profile in every crate left alone, a
    /// plain one a stamp the tree no longer has; and counts kept from it would
    /// join this run's.
    #[test]
    fn a_build_starts_from_empty_target_directories_and_counts() {
        let dir = tempfile::tempdir().unwrap();
        let chosen = plan(dir.path(), "", ("", 0));
        let stale = [
            chosen.targets.join("generate/stale"),
            chosen.targets.join("profiled/stale"),
            chosen.targets.join("plain/stale"),
            chosen.work.join("raw/eval4/stale.profraw"),
        ];
        for file in &stale {
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, b"old").unwrap();
        }
        chosen.build(workload, |_, _| Ok(())).unwrap();
        for file in &stale {
            assert!(!file.exists(), "{}", file.display());
        }
    }
}
