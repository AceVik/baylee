//! Training and release builds for the desktop client.

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

use super::{
    FEWEST_CLIENT_FUNCTIONS, FLAG_SEPARATOR, FLAGS, Failure, MOST_UNMATCHED_CLIENT_PERCENT,
    OWN_CRATE, PIN, PINNED_CRATE, REPORT_UNMATCHED, UNMATCHED, output_of, run,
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
/// a good part of the frame's code is instantiated. [`crate::wrap_rustc`] pins that one
/// hash in both builds ([`PIN`]): the feature forwards to no dependency, so the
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
    /// The functions of the client's own crate in the profile.
    pub own_functions: usize,
    /// Those of them the compiler found no counts for.
    pub own_unmatched: usize,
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
        let (functions, own_functions) = self.profile_counts(merged)?;
        clear_directory(target)?;
        let flag = format!("-Cprofile-use={}", merged.display());
        let report = self.cargo(target, &[&flag, REPORT_UNMATCHED], false)?;
        let built = ClientBuild {
            binaries: self.out(target),
            profile: merged.to_owned(),
            functions,
            unmatched: report.matches(UNMATCHED).count(),
            own_functions,
            own_unmatched: report
                .lines()
                .filter(|line| line.contains(UNMATCHED) && line.contains(OWN_CRATE))
                .count(),
        };
        built.require_counts_used()?;
        Ok(built)
    }

    /// Reads the total and client-crate function counts from a merged profile.
    ///
    /// # Errors
    /// [`Failure`] if LLVM cannot read the profile or training missed the client.
    pub fn profile_counts(&self, merged: &Path) -> Result<(usize, usize), Failure> {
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
        let own_functions = shown
            .lines()
            .filter(|line| line.contains(OWN_CRATE) && line.trim_end().ends_with(':'))
            .count();
        if own_functions == 0 {
            return Err(Failure(
                "the profile contains no baylee_client functions".into(),
            ));
        }
        Ok((functions, own_functions))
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
        build
            .args(["--profile", &self.profile])
            .args(["--target", &self.triple])
            .current_dir(&self.root)
            .env("CARGO_TARGET_DIR", target)
            .env("RUSTC_WRAPPER", &self.wrapper)
            .env(FLAGS, flags.join(&FLAG_SEPARATOR.to_string()))
            .env(PIN, PINNED_CRATE);
        output_of(&mut build, &what)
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
    /// Holds the compiler's report to the profile: as a whole, and for the
    /// client's own crate, which a hash that differs would empty alone.
    fn require_counts_used(&self) -> Result<(), Failure> {
        for (what, unmatched, total) in [
            ("the client", self.unmatched, self.functions),
            ("its own crate", self.own_unmatched, self.own_functions),
        ] {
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

/// Stops when the training left no counts: a client killed instead of closed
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

#[cfg(test)]
mod tests {
    use super::*;

    fn build(unmatched: usize, own_unmatched: usize) -> ClientBuild {
        ClientBuild {
            binaries: PathBuf::new(),
            profile: PathBuf::new(),
            functions: 1000,
            unmatched,
            own_functions: 100,
            own_unmatched,
        }
    }

    /// The crate the pin exists for is held on its own: a hash that differs
    /// empties that crate alone, which the whole's share could not show.
    #[test]
    fn a_profile_that_missed_the_clients_crate_stops_the_build() {
        assert!(build(20, 2).require_counts_used().is_ok());
        let failure = build(20, 90).require_counts_used().unwrap_err();
        assert!(failure.0.contains("its own crate"), "{failure}");
        assert!(build(900, 2).require_counts_used().is_err());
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
