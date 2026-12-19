//! Training and release builds for the client.

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

use super::{
    FEWEST_CLIENT_FUNCTIONS, FLAG_SEPARATOR, FLAGS, Failure, MOST_UNMATCHED_CLIENT_PERCENT, PIN,
    PINNED_CRATES, RENDERER_CRATES, REPORT_UNMATCHED, UNMATCHED, clear_directory, output_of,
    require_counts_written, run,
};
use crate::warm::{self, Identity, Kept};

/// One profile-guided build of the client, on a machine with a screen.
///
/// The engine server's [`crate::Plan`] trains on a workload that needs nothing but a
/// CPU. A client's time goes through a window and a GPU, so a person's machine
/// trains it, and the time goes into its dependencies (`bevy`, `wgpu`) as much
/// as into this workspace: the flags reach every crate built for the target,
/// through `RUSTC_WRAPPER`, and no build script or macro.
///
/// The harness that drives the training is the `dev-control` feature, and what
/// ships never has it. A feature changes its crate's hash and with it every name
/// in that crate, so the two builds would share nothing of `baylee-client`, where
/// a good part of the frame's code is instantiated. [`crate::wrap_rustc`] pins
/// the affected libraries ([`PINNED_CRATES`]) in both builds, including the
/// world UI whose dependency on the renderer changes its hash transitively.
/// What differs between the two builds
/// then is only the harness's own code and the functions it is compiled into.
/// [`ClientPlan::build`] requires that from the compiler's report, for the
/// workspace's own crate as well as for the whole.
#[derive(Clone, Debug)]
pub struct ClientPlan {
    /// The `cargo` to run.
    pub cargo: PathBuf,
    /// The `llvm-profdata` of this toolchain ([`crate::profdata`]).
    pub profdata: PathBuf,
    /// A program that calls [`crate::wrap_rustc`] first.
    pub wrapper: PathBuf,
    /// The checkout, at the commit being built.
    pub root: PathBuf,
    /// Where this commit's counts and profile go.
    pub work: PathBuf,
    /// Where the builds keep their target directories: the profiled one always,
    /// emptied first, and the instrumented one and the local engine's unless
    /// [`Self::warm`] keeps them.
    pub targets: PathBuf,
    /// The cargo profile: `dist` for what ships.
    pub profile: String,
    /// The target triple, which has to be this machine's: it runs the build.
    pub triple: String,
    /// Where this machine keeps the instrumented build from one training to the
    /// next (`BAYLEE_PGO_WARM_DIR`, [`crate::warm`]); `None` builds it in
    /// `targets`, emptied first. What ships is built cold either way.
    pub warm: Option<PathBuf>,
}

/// The instrumented client, built and waiting for its training.
#[derive(Debug)]
pub struct InstrumentedClient {
    /// The client with the harness, the local engine beside it.
    pub client: PathBuf,
    /// The directory the training's runs write their counts to
    /// (`LLVM_PROFILE_FILE`), emptied before the build.
    pub raw: PathBuf,
    /// The kept directory it was built in, held until the counts are merged.
    kept: Option<Kept>,
}

impl InstrumentedClient {
    /// The kept directory it was built in, if the plan keeps one.
    #[must_use]
    pub fn kept(&self) -> Option<&Path> {
        self.kept.as_ref().map(|kept| kept.dir.as_path())
    }

    /// Directories of the same target that an older toolchain or wrapper had
    /// kept, removed before this build.
    #[must_use]
    pub fn evicted(&self) -> &[PathBuf] {
        self.kept.as_ref().map_or(&[], |kept| &kept.evicted)
    }
}

/// What a finished [`ClientPlan`] made and what the compiler said of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClientBuild {
    /// The directory of the profiled binaries.
    pub binaries: PathBuf,
    /// The merged profile.
    pub profile: PathBuf,
    /// Functions in the profile.
    pub functions: usize,
    /// Functions the compiler found no counts for.
    pub unmatched: usize,
    /// The same for each of the renderer's own crates.
    pub crates: Vec<CrateCounts>,
}

/// One of the renderer's own crates in a profile and in the build that used it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrateCounts {
    /// The crate's name as rustc spells it (`baylee_client`).
    pub name: &'static str,
    /// Its functions in the profile.
    pub functions: usize,
    /// Those of them the compiler found no counts for.
    pub unmatched: usize,
}

impl ClientPlan {
    /// Builds instrumented, has `train` run the binary, and builds what ships
    /// from the counts it left, in `targets/profiled`.
    ///
    /// `train` gets the instrumented client and the directory its runs write to
    /// through `LLVM_PROFILE_FILE`.
    ///
    /// # Errors
    /// [`Failure`] at the first step that fails, when training left nothing, and
    /// when the counts did not reach the build that ships.
    pub fn build(
        &self,
        train: impl FnOnce(&Path, &Path) -> Result<(), Failure>,
    ) -> Result<ClientBuild, Failure> {
        let merged = self.train(train)?;
        self.ship(&merged, &self.targets.join("profiled"))
    }

    /// The first half of [`Self::build`]: answers the merged profile, which belongs
    /// to this commit and this toolchain. [`Self::instrument`], `train`, then
    /// [`Self::merge`].
    ///
    /// # Errors
    /// [`Failure`] at the first step that fails, and when training left nothing.
    pub fn train(
        &self,
        train: impl FnOnce(&Path, &Path) -> Result<(), Failure>,
    ) -> Result<PathBuf, Failure> {
        let instrumented = self.instrument()?;
        train(&instrumented.client, &instrumented.raw)?;
        self.merge(&instrumented)
    }

    /// Builds the client with the harness and the counters, and the local engine
    /// beside it: in [`Self::warm`]'s kept directory, with the workspace's own
    /// crates cleaned out ([`crate::warm`]), or else in `targets/generate`,
    /// emptied first. Either way the counts' directory starts empty.
    ///
    /// # Errors
    /// [`Failure`] when the kept directory cannot be readied or a build fails.
    pub fn instrument(&self) -> Result<InstrumentedClient, Failure> {
        let kept = match &self.warm {
            Some(root) => Some(Kept::open(
                root,
                &self.identity()?,
                &self.cargo,
                &self.root,
            )?),
            None => None,
        };
        let (generate, raw) = if let Some(kept) = &kept {
            (kept.dir.join("generate"), kept.dir.join("raw"))
        } else {
            let generate = self.targets.join("generate");
            clear_directory(&generate)?;
            (generate, self.work.join("raw"))
        };
        clear_directory(&raw)?;
        fs::create_dir_all(&raw).map_err(|e| Failure(format!("{}: {e}", raw.display())))?;

        let flags = generate_flags(&raw);
        let flags: Vec<&str> = flags.iter().map(String::as_str).collect();
        self.cargo(&generate, &flags, true)?;
        let client = self
            .out(&generate)
            .join(format!("baylee-client{}", env::consts::EXE_SUFFIX));
        self.stage_engine(&self.out(&generate))?;
        Ok(InstrumentedClient { client, raw, kept })
    }

    /// Merges what the training left into one profile in `work`, and lets the
    /// kept directory go.
    ///
    /// # Errors
    /// [`Failure`] when the training left no counts or the merge fails.
    pub fn merge(&self, instrumented: &InstrumentedClient) -> Result<PathBuf, Failure> {
        require_counts_written(&instrumented.raw)?;
        fs::create_dir_all(&self.work)
            .map_err(|e| Failure(format!("{}: {e}", self.work.display())))?;
        let merged = self.work.join("merged.profdata");
        run(
            Command::new(&self.profdata)
                .arg("merge")
                .arg("-o")
                .arg(&merged)
                .arg(&instrumented.raw),
            "merging the counts",
        )?;
        Ok(merged)
    }

    /// What the kept directory is kept for: this toolchain, target and profile,
    /// and the flags of [`Self::instrument`].
    fn identity(&self) -> Result<Identity, Failure> {
        Ok(Identity {
            toolchain: warm::toolchain(&self.root)?,
            triple: self.triple.clone(),
            profile: self.profile.clone(),
            flags: generate_flags(Path::new("<raw>")),
        })
    }

    /// Where the local engine is built: a plain build, which cargo sees whole,
    /// so it is kept beside the instrumented one when that is.
    fn engine_target(&self) -> Result<PathBuf, Failure> {
        Ok(match &self.warm {
            Some(root) => warm::directory(root, &self.identity()?).join("engine"),
            None => self.targets.join("engine"),
        })
    }

    /// The second half of [`Self::build`]: what ships, in `target`, from a merged
    /// profile of this commit.
    /// `target` is emptied first.
    ///
    /// # Errors
    /// [`Failure`] when the build fails, when the profile holds too little, and
    /// when its counts did not reach the build.
    pub fn ship(&self, merged: &Path, target: &Path) -> Result<ClientBuild, Failure> {
        let built = self.ship_renderer(merged, target)?;
        self.stage_engine(&built.binaries)?;
        Ok(built)
    }

    /// Builds the shipping executables other than the independently prepared engine.
    ///
    /// # Errors
    /// Compilation fails, or the profile lacks coverage.
    pub fn ship_renderer(&self, merged: &Path, target: &Path) -> Result<ClientBuild, Failure> {
        // Cargo cannot see the flag: in a used directory it would keep the code
        // and replay the report of the build before.
        let counts = self.profile_counts(merged)?;
        clear_directory(target)?;
        let flag = format!("-Cprofile-use={}", merged.display());
        let report = self.cargo(target, &[&flag, REPORT_UNMATCHED], false)?;
        self.verified(target, merged, &report, counts)
    }

    /// Instrument the target (including its dependencies) for a run on a
    /// phone. Only the phone knows the writable directory at runtime.
    ///
    /// # Errors
    /// Returns the compiler failure or an error creating the fresh target.
    pub fn instrument_mobile(&self, build: &mut Command, target: &Path) -> Result<(), Failure> {
        self.mobile(
            build,
            target,
            &["-Cprofile-generate", "--cfg=baylee_mobile_pgo"],
        )?;
        Ok(())
    }

    /// Consume the device profile under the desktop renderer coverage limits.
    ///
    /// # Errors
    /// Fails for a missing profile, build failure or insufficient coverage.
    pub fn ship_mobile(
        &self,
        build: &mut Command,
        target: &Path,
        merged: &Path,
    ) -> Result<ClientBuild, Failure> {
        let counts = self.profile_counts(merged)?;
        let flag = format!("-Cprofile-use={}", merged.display());
        let report = self.mobile(build, target, &[&flag, REPORT_UNMATCHED])?;
        self.verified(target, merged, &report, counts)
    }

    fn mobile(
        &self,
        build: &mut Command,
        target: &Path,
        flags: &[&str],
    ) -> Result<String, Failure> {
        // A reused target would let Cargo skip rustc and replay stale warnings.
        fs::create_dir(target).map_err(|e| Failure(format!("{}: {e}", target.display())))?;
        self.compile(build, target, flags, "building the mobile renderer")
    }

    fn verified(
        &self,
        target: &Path,
        merged: &Path,
        report: &str,
        (functions, mut crates): (usize, Vec<CrateCounts>),
    ) -> Result<ClientBuild, Failure> {
        for (counts, (_, mangled)) in crates.iter_mut().zip(RENDERER_CRATES) {
            counts.unmatched = report
                .lines()
                .filter(|line| line.contains(UNMATCHED) && line.contains(mangled))
                .count();
        }
        let built = ClientBuild {
            binaries: self.out(target),
            profile: merged.to_owned(),
            functions,
            unmatched: report.matches(UNMATCHED).count(),
            crates,
        };
        built.require_counts_used()?;
        Ok(built)
    }

    /// Reads the total function count from a merged profile, and each of the
    /// renderer's own crates' ([`CrateCounts::unmatched`] left at zero).
    ///
    /// # Errors
    /// [`Failure`] if LLVM cannot read the profile or training missed the
    /// client or one of its crates.
    pub fn profile_counts(&self, merged: &Path) -> Result<(usize, Vec<CrateCounts>), Failure> {
        let output = Command::new(&self.profdata)
            .args(["show", "--all-functions"])
            .arg(merged)
            .output()
            .map_err(|e| Failure(format!("reading the profile: {e}")))?;
        if !output.status.success() {
            return Err(Failure(format!("reading the profile: {}", output.status)));
        }
        let shown = String::from_utf8_lossy(&output.stdout);
        let functions: usize = shown
            .lines()
            .find_map(|line| line.strip_prefix("Total functions: "))
            .and_then(|count| count.trim().parse().ok())
            .ok_or_else(|| Failure("the profile names no function count".into()))?;
        if functions < FEWEST_CLIENT_FUNCTIONS {
            return Err(Failure(format!(
                "the training reached {functions} functions, and {FEWEST_CLIENT_FUNCTIONS} is \
                 the fewest a client's run touches"
            )));
        }
        let mut crates = Vec::with_capacity(RENDERER_CRATES.len());
        for (name, mangled) in RENDERER_CRATES {
            let functions = shown
                .lines()
                .filter(|line| line.contains(mangled) && line.trim_end().ends_with(':'))
                .count();
            if functions == 0 {
                return Err(Failure(format!("the profile contains no {name} functions")));
            }
            crates.push(CrateCounts {
                name,
                functions,
                unmatched: 0,
            });
        }
        Ok((functions, crates))
    }

    /// The scenes run the client. Only a shipping build links the launcher and seat.
    fn cargo(&self, target: &Path, flags: &[&str], harness: bool) -> Result<String, Failure> {
        let what = format!("building in {}", target.display());
        let mut build = Command::new(&self.cargo);
        if harness {
            build
                .args(["build", "--locked", "--workspace", "--bin", "baylee-client"])
                // Select the feature on the workspace members that declare it.
                // Cargo can resolve the namespaced feature on the Android
                // wrapper without enabling it on this native binary.
                .args(["--features", "dev-control"])
                .env_remove("BAYLEE_RELEASE_BUILD");
        } else {
            build
                .args([
                    "build",
                    "--locked",
                    "--workspace",
                    "--bin",
                    "baylee-client",
                    "--bin",
                    "baylee-launch",
                    "--bin",
                    "baylee-seat",
                ])
                .env("BAYLEE_RELEASE_BUILD", "1");
        }
        self.compile(&mut build, target, flags, &what)
    }

    fn compile(
        &self,
        build: &mut Command,
        target: &Path,
        flags: &[&str],
        what: &str,
    ) -> Result<String, Failure> {
        build
            .args(["--profile", &self.profile])
            .args(["--target", &self.triple])
            .current_dir(&self.root)
            .env("CARGO_TARGET_DIR", target)
            .env("RUSTC_WRAPPER", &self.wrapper)
            .env(FLAGS, flags.join(&FLAG_SEPARATOR.to_string()))
            .env(PIN, PINNED_CRATES.join(","));
        output_of(build, what)
    }

    /// The renderer's scenes start the headless engine. Keep its build outside the
    /// renderer's instrumentation and use the same engine for a full local build.
    fn stage_engine(&self, beside: &Path) -> Result<(), Failure> {
        let target = self.engine_target()?;
        run(
            Command::new(&self.cargo)
                .args([
                    "build",
                    "--locked",
                    "--workspace",
                    "--bin",
                    "baylee-engine-local",
                    "--profile",
                    &self.profile,
                    "--target",
                    &self.triple,
                ])
                .env("CARGO_TARGET_DIR", &target)
                .current_dir(&self.root),
            "building the local engine",
        )?;
        let name = format!("baylee-engine-local{}", env::consts::EXE_SUFFIX);
        fs::copy(self.out(&target).join(&name), beside.join(&name))
            .map_err(|e| Failure(format!("staging the local engine: {e}")))?;
        Ok(())
    }

    /// Where a target directory's binaries are.
    fn out(&self, target: &Path) -> PathBuf {
        target.join(&self.triple).join(&self.profile)
    }
}

/// The wrapper's flags for the instrumented build. The training names where
/// its runs write (`LLVM_PROFILE_FILE`), so `raw` is only the default.
fn generate_flags(raw: &Path) -> Vec<String> {
    vec![format!("-Cprofile-generate={}", raw.display())]
}

impl ClientBuild {
    /// Holds the compiler's report to the profile: as a whole, and for each of
    /// the renderer's own crates, which a hash or codegen units that differ
    /// would empty alone.
    fn require_counts_used(&self) -> Result<(), Failure> {
        let whole = [("the client".to_owned(), self.unmatched, self.functions)];
        let crates = self.crates.iter().map(|counts| {
            (
                format!("the crate {}", counts.name),
                counts.unmatched,
                counts.functions,
            )
        });
        for (what, unmatched, total) in whole.into_iter().chain(crates) {
            if total == 0 || unmatched * 100 > total * MOST_UNMATCHED_CLIENT_PERCENT {
                return Err(Failure(format!(
                    "the profile did not reach {what}: the compiler found no counts for \
                     {unmatched} functions against {total} in the profile, and \
                     {MOST_UNMATCHED_CLIENT_PERCENT} % is the most it may"
                )));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build(unmatched: usize, own_unmatched: usize, kit_unmatched: usize) -> ClientBuild {
        build_with_table(unmatched, own_unmatched, kit_unmatched, 0)
    }

    fn build_with_table(
        unmatched: usize,
        own_unmatched: usize,
        kit_unmatched: usize,
        table_unmatched: usize,
    ) -> ClientBuild {
        ClientBuild {
            binaries: PathBuf::new(),
            profile: PathBuf::new(),
            functions: 1000,
            unmatched,
            crates: vec![
                CrateCounts {
                    name: "baylee_client",
                    functions: 100,
                    unmatched: own_unmatched,
                },
                CrateCounts {
                    name: "baylee_client_table",
                    functions: 100,
                    unmatched: table_unmatched,
                },
                CrateCounts {
                    name: "baylee_client_kit",
                    functions: 20,
                    unmatched: kit_unmatched,
                },
            ],
        }
    }

    /// Each renderer crate is held on its own: a hash or codegen units that
    /// differ empty that crate alone, which the whole's share could not show.
    #[test]
    fn a_profile_that_missed_one_of_the_renderers_crates_stops_the_build() {
        assert!(build(20, 2, 0).require_counts_used().is_ok());
        let failure = build(20, 90, 0).require_counts_used().unwrap_err();
        assert!(failure.0.contains("baylee_client:"), "{failure}");
        let failure = build(20, 2, 18).require_counts_used().unwrap_err();
        assert!(failure.0.contains("baylee_client_kit"), "{failure}");
        let failure = build_with_table(20, 2, 0, 90)
            .require_counts_used()
            .unwrap_err();
        assert!(failure.0.contains("baylee_client_table"), "{failure}");
        assert!(build(900, 2, 0).require_counts_used().is_err());
    }

    /// The mangled spellings are told apart: `13baylee_client` is no part of
    /// `17baylee_client_kit`, so a kit function never counts for the client.
    #[test]
    fn a_kit_function_is_not_counted_for_the_client() {
        let kit = "_ZN17baylee_client_kit7metrics2at17h0123456789abcdefE:";
        let client = "_ZN13baylee_client3hud5glide17h0123456789abcdefE:";
        let table = "_ZN19baylee_client_table4felt5paint17h0123456789abcdefE:";
        let [(_, own), (_, table_mangled), (_, kit_mangled)] = RENDERER_CRATES;
        assert!(!kit.contains(own));
        assert!(kit.contains(kit_mangled));
        assert!(client.contains(own));
        assert!(!client.contains(kit_mangled));
        assert!(!table.contains(own) && !table.contains(kit_mangled));
        assert!(table.contains(table_mangled));
        assert!(!client.contains(table_mangled) && !kit.contains(table_mangled));
    }

    #[test]
    fn a_training_that_wrote_nothing_stops_the_build() {
        let dir = tempfile::tempdir().unwrap();
        assert!(require_counts_written(dir.path()).is_err());
        fs::write(dir.path().join("empty.profraw"), b"").unwrap();
        assert!(require_counts_written(dir.path()).is_err());
        fs::write(dir.path().join("run.profraw"), b"counts").unwrap();
        assert!(require_counts_written(dir.path()).is_ok());
    }

    /// A plan whose cargo logs each call's target directory, flags and
    /// arguments, and leaves the binary a build names where cargo would.
    #[cfg(unix)]
    fn plan(dir: &Path, warm: Option<PathBuf>) -> ClientPlan {
        use std::os::unix::fs::PermissionsExt;
        let cargo = dir.join("bin/cargo");
        fs::create_dir_all(cargo.parent().unwrap()).unwrap();
        fs::write(
            &cargo,
            format!(
                r#"#!/bin/sh
echo "$CARGO_TARGET_DIR|$BAYLEE_PGO_RUSTC_FLAGS|$*" >> {log}
[ "$1" = build ] || exit 0
out="$CARGO_TARGET_DIR/aarch64-apple-darwin/dist"
mkdir -p "$out"
case "$*" in
  *baylee-engine-local*) : > "$out/baylee-engine-local";;
  *) : > "$out/baylee-client";;
esac"#,
                log = dir.join("cargo.log").display()
            ),
        )
        .unwrap();
        fs::set_permissions(&cargo, fs::Permissions::from_mode(0o755)).unwrap();
        ClientPlan {
            cargo,
            profdata: dir.join("bin/llvm-profdata"),
            wrapper: dir.join("bin/wrapper"),
            root: dir.to_owned(),
            work: dir.join("work"),
            targets: dir.join("targets"),
            profile: "dist".to_owned(),
            triple: "aarch64-apple-darwin".to_owned(),
            warm,
        }
    }

    /// Kept, the instrumented build keeps what it compiled, writes its counts
    /// inside the kept directory, so the flags follow from the directory's
    /// name, and has the workspace cleaned out of both builds the next time.
    #[cfg(unix)]
    #[test]
    fn a_kept_instrumented_build_keeps_its_dependencies_and_rebuilds_the_workspace() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("warm");
        let plan = plan(dir.path(), Some(root.clone()));
        let first = plan.instrument().unwrap();
        let kept = first.kept().unwrap().to_owned();
        assert_eq!(kept.parent(), Some(root.as_path()));
        assert_eq!(first.raw, kept.join("raw"));
        assert_eq!(
            first.client,
            kept.join("generate/aarch64-apple-darwin/dist/baylee-client")
        );
        assert!(first.client.with_file_name("baylee-engine-local").is_file());
        let dependency = kept.join("generate/aarch64-apple-darwin/dist/deps/libbevy.rlib");
        fs::create_dir_all(dependency.parent().unwrap()).unwrap();
        fs::write(&dependency, b"kept").unwrap();
        drop(first);

        let second = plan.instrument().unwrap();
        assert_eq!(second.kept(), Some(kept.as_path()));
        assert!(dependency.is_file(), "a kept dependency survives");
        assert!(!plan.targets.join("generate").exists());
        let log = fs::read_to_string(dir.path().join("cargo.log")).unwrap();
        let calls: Vec<&str> = log.lines().collect();
        let flags = format!("-Cprofile-generate={}", kept.join("raw").display());
        let generate = kept.join("generate").display().to_string();
        let engine = kept.join("engine").display().to_string();
        assert_eq!(calls.len(), 6, "{log}");
        for build in [calls[0], calls[4]] {
            assert!(
                build.starts_with(&format!("{generate}|{flags}|build "))
                    && build.contains("--features dev-control"),
                "{build}"
            );
        }
        for build in [calls[1], calls[5]] {
            assert!(build.starts_with(&format!("{engine}||build ")), "{build}");
        }
        for (clean, target) in [(calls[2], &generate), (calls[3], &engine)] {
            assert!(
                clean.contains("|clean --locked --quiet --workspace --profile dist")
                    && clean.ends_with(&format!("--target-dir {target}")),
                "{clean}"
            );
        }
    }

    /// Without a kept directory everything is built cold, as before.
    #[cfg(unix)]
    #[test]
    fn without_a_kept_directory_the_instrumented_build_starts_empty() {
        let dir = tempfile::tempdir().unwrap();
        let plan = plan(dir.path(), None);
        let stale = plan.targets.join("generate/stale");
        fs::create_dir_all(stale.parent().unwrap()).unwrap();
        fs::write(&stale, b"").unwrap();
        let built = plan.instrument().unwrap();
        assert!(!stale.exists());
        assert_eq!(built.kept(), None);
        assert_eq!(built.raw, plan.work.join("raw"));
        let log = fs::read_to_string(dir.path().join("cargo.log")).unwrap();
        assert!(
            log.starts_with(&format!(
                "{}|-Cprofile-generate={}|build ",
                plan.targets.join("generate").display(),
                plan.work.join("raw").display()
            )),
            "{log}"
        );
        assert!(!log.contains("clean"), "{log}");
    }
}
