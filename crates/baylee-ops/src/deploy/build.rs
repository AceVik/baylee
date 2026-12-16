//! The release build: what `baylee-deploy stage` builds from source on the
//! server, and what the release pipeline builds for the server package
//! (`baylee-server-package build`, `docs/releasing.md` §"The server
//! package"). One place, so the two cannot drift:
//!
//! 1. the server's packages in one `cargo build --release --locked`, the
//!    Tower's with them where it is built, so their features unify as they
//!    always have;
//! 2. the engine server's three variants, each trained, built and proven
//!    from its own profile of this commit (`docs/releasing.md`
//!    §"Profile-guided builds"), copied over the plain ones only once all
//!    three passed;
//! 3. Adventure's programs in a run of their own, so they change nothing of
//!    the first.
use super::{Run, Stop, engine, must, run_build, short, tower};
use crate::sh::{self, cmd};
use std::{
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

/// What `stage` has always built in its one `cargo build`.
pub(crate) const SERVER_PACKAGES: [&str; 8] = [
    "baylee-gateway",
    "baylee-agent",
    "baylee-catalog",
    "baylee-feedback",
    "baylee-seat",
    "baylee-seathost",
    "baylee-deploy-hooks",
    "baylee-ops",
];

/// Adventure's realm coordinator, zone worker and erasure command
/// (`docs/adventure.md` §"On the production server"), built apart.
pub(crate) const WORLD_PACKAGES: [&str; 3] =
    ["baylee-realm", "baylee-world-server", "baylee-realm-store"];

/// The programs those packages build.
pub(crate) const WORLD_BINARIES: [&str; 3] =
    ["baylee-realm", "baylee-world-server", "baylee-realm-erase"];

/// One release build in a checkout.
pub(crate) struct Build<'a> {
    /// Whose log lines these are (`baylee-deploy`, `baylee-server-package`).
    pub who: &'static str,
    /// The checkout, at the commit being built.
    pub root: &'a Path,
    pub cargo: &'a str,
    pub rustc: &'a str,
    pub rustup: &'a str,
    /// Build-time settings (`/etc/baylee/deploy.env` on the server).
    pub env: &'a [(String, String)],
    /// Whether the Tower's packages join the server's build.
    pub tower: bool,
}

impl Build<'_> {
    fn command<S: AsRef<OsStr>>(&self, words: &[S]) -> Command {
        let mut command = cmd(words);
        command
            .current_dir(self.root)
            .env("PWD", self.root)
            .envs(self.env.iter().cloned());
        command
    }

    fn say(&self, msg: &str) {
        sh::log(self.who, msg);
    }

    /// Where the programs are once built.
    pub fn release(&self) -> PathBuf {
        self.root.join("target/release")
    }

    /// Step 1: the server's packages, and the Tower's where it is built.
    pub fn servers(&self) -> Run {
        let mut build = self.command(&[self.cargo, "build", "--release", "--locked"]);
        for package in SERVER_PACKAGES {
            build.args(["-p", package]);
        }
        if self.tower {
            for package in tower::BINARIES {
                build.args(["-p", package]);
            }
        }
        run_build(&mut build)
    }

    /// Step 2: builds every static engine in isolation and proves each
    /// against its own plain build before making the complete set available
    /// to staging; each variant's name and merged profile.
    ///
    /// Everything else stays as [`Self::servers`] built it: the engine server
    /// is the one program here that plays the games a profile is made from,
    /// and the gateway and the agent do not link the engine at all
    /// (`docs/releasing.md` §"Profile-guided builds"). A step that fails stops
    /// the build, before anything is staged: an unprofiled engine does not go
    /// out silently.
    pub fn engines(&self, rev: &str) -> Run<Vec<(baylee_pgo::EngineArtifact, PathBuf)>> {
        must(&mut self.command(&[self.rustup, "component", "add", "llvm-tools"]))?;
        let target = self.root.join("target");
        let profiles = target.join("pgo-profiles");
        // A profile belongs to one commit: none outlives the deploy it was for.
        let _ = fs::remove_dir_all(&profiles);
        let fail = |failure: baylee_pgo::Failure| {
            self.say(&format!("the profile-guided build stopped: {failure}"));
            Stop(1)
        };
        let plan = baylee_pgo::Plan {
            cargo: PathBuf::from(self.cargo),
            profdata: baylee_pgo::profdata(self.rustc.as_ref()).map_err(fail)?,
            // Cargo starts this program in rustc's place: its `main` calls
            // `baylee_pgo::wrap_rustc` first.
            wrapper: std::env::current_exe().map_err(|_| Stop(1))?,
            root: self.root.to_path_buf(),
            work: profiles.join(rev),
            targets: target.join("pgo"),
            plain: target.clone(),
            profile: "release".to_owned(),
            ship: Vec::new(),
        };
        let mut built = Vec::new();
        for artifact in baylee_pgo::EngineArtifact::ALL {
            let variant = plan.for_artifact(artifact);
            let directory = variant.build().map_err(fail)?;
            built.push((artifact, directory, variant.work.join("merged.profdata")));
        }
        // All three proofs passed. A failed variant never makes a partial
        // immutable stage, and the agent stays alive until the verified drain.
        let mut merged = Vec::new();
        for (artifact, directory, profile) in built {
            fs::copy(
                directory.join("baylee-engine-server"),
                target.join("release").join(artifact.binary()),
            )
            .map_err(|error| {
                self.say(&format!("the profiled {} engine: {error}", artifact.name()));
                Stop(1)
            })?;
            merged.push((artifact, profile));
        }
        debug_assert_eq!(merged.len(), engine::BINARIES.len());
        self.say(&format!(
            "all three engine variants {} profiled",
            short(rev)
        ));
        Ok(merged)
    }

    /// Step 3: Adventure's programs.
    pub fn world(&self) -> Run {
        let mut build = self.command(&[self.cargo, "build", "--release", "--locked"]);
        for package in WORLD_PACKAGES {
            build.args(["-p", package]);
        }
        run_build(&mut build)
    }
}
