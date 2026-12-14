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
/// a good part of the frame's code is instantiated. The client is two crates, the
/// shell and the table (`baylee-client-table`), and the feature reaches the table
/// through the shell's forward. [`crate::wrap_rustc`] pins both hashes in both
/// builds ([`PIN`]): the feature forwards to no other dependency, so the
/// other crates are the same crates anyway. What differs between the two builds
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
    /// Where the two builds keep their target directories. Emptied first.
    pub targets: PathBuf,
    /// The cargo profile: `dist` for what ships.
    pub profile: String,
    /// The target triple, which has to be this machine's: it runs the build.
    pub triple: String,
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
    /// from the counts it left.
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
    /// to this commit and this toolchain.
    ///
    /// # Errors
    /// [`Failure`] at the first step that fails, and when training left nothing.
    pub fn train(
        &self,
        train: impl FnOnce(&Path, &Path) -> Result<(), Failure>,
    ) -> Result<PathBuf, Failure> {
        let raw = self.work.join("raw");
        let generate = self.targets.join("generate");
        clear_directory(&raw)?;
        clear_directory(&generate)?;
        fs::create_dir_all(&raw).map_err(|e| Failure(format!("{}: {e}", raw.display())))?;

        let flag = format!("-Cprofile-generate={}", raw.display());
        self.cargo(&generate, &[&flag], true)?;
        let client = self
            .out(&generate)
            .join(format!("baylee-client{}", env::consts::EXE_SUFFIX));
        self.stage_engine(&self.out(&generate))?;
        train(&client, &raw)?;
        require_counts_written(&raw)?;

        let merged = self.work.join("merged.profdata");
        run(
            Command::new(&self.profdata)
                .arg("merge")
                .arg("-o")
                .arg(&merged)
                .arg(&raw),
            "merging the counts",
        )?;
        Ok(merged)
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
        let target = self.targets.join("engine");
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
}
