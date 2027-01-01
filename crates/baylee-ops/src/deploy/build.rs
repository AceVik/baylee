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
/// (`docs/play/adventure.md` §"On the production server"), built apart.
pub(crate) const WORLD_PACKAGES: [&str; 3] =
    ["baylee-realm", "baylee-world-server", "baylee-realm-store"];

/// The programs those packages build.
pub(crate) const WORLD_BINARIES: [&str; 3] =
    ["baylee-realm", "baylee-world-server", "baylee-realm-erase"];

/// The cargo profile of everything a release ships here.
pub(crate) const RELEASE: &str = "release";

/// One release build in a checkout.
pub(crate) struct Build<'a> {
    /// Whose log lines these are (`baylee-deploy`, `baylee-server-package`).
    pub who: &'static str,
    /// The checkout, at the commit being built.
    pub root: &'a Path,
    pub cargo: &'a str,
    pub rustc: &'a str,
    pub rustup: &'a str,
    /// The cargo profile: [`RELEASE`], or `quick` for a staging machine
    /// (`quick.rs`).
    pub profile: &'a str,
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
        self.root.join("target").join(self.profile)
    }

    /// `cargo build` in this build's profile. A release says `--release`, as
    /// it always has.
    fn cargo_build(&self) -> Command {
        let mut build = self.command(&[self.cargo, "build"]);
        if self.profile == RELEASE {
            build.arg("--release");
        } else {
            build.args(["--profile", self.profile]);
        }
        build.arg("--locked");
        build
    }

    /// Step 1: the server's packages, and the Tower's where it is built.
    pub fn servers(&self) -> Run {
        let mut build = self.cargo_build();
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
        let target = self.root.join("target");
        // A profile belongs to one commit: none outlives the deploy it was for.
        let _ = fs::remove_dir_all(target.join("pgo-profiles"));
        let plan = self.engine_plan(rev)?;
        let mut built = Vec::new();
        for artifact in baylee_pgo::EngineArtifact::ALL {
            let (program, profile) = self.engine(&plan, artifact)?;
            built.push((artifact, program, profile));
        }
        // All three proofs passed. A failed variant never makes a partial
        // immutable stage, and the agent stays alive until the verified drain.
        let mut merged = Vec::new();
        for (artifact, program, profile) in built {
            fs::copy(program, target.join("release").join(artifact.binary())).map_err(|error| {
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

    fn pgo_failed(&self, failure: &baylee_pgo::Failure) -> Stop {
        self.say(&format!("the profile-guided build stopped: {failure}"));
        Stop(1)
    }

    /// The profile-guided plan every variant of `rev` is built from: this
    /// toolchain's `llvm-profdata`, and this program as the rustc wrapper
    /// (cargo starts it in rustc's place; its `main` calls
    /// `baylee_pgo::wrap_rustc` first).
    pub fn engine_plan(&self, rev: &str) -> Run<baylee_pgo::Plan> {
        must(&mut self.command(&[self.rustup, "component", "add", "llvm-tools"]))?;
        let target = self.root.join("target");
        Ok(baylee_pgo::Plan {
            cargo: PathBuf::from(self.cargo),
            profdata: baylee_pgo::profdata(self.rustc.as_ref())
                .map_err(|failure| self.pgo_failed(&failure))?,
            wrapper: std::env::current_exe().map_err(|_| Stop(1))?,
            root: self.root.to_path_buf(),
            work: target.join("pgo-profiles").join(rev),
            targets: target.join("pgo"),
            plain: target.clone(),
            profile: "release".to_owned(),
            ship: Vec::new(),
        })
    }

    /// One variant, trained, built and proven in cargo runs and target
    /// directories of its own (so on its own machine too, as the release
    /// pipeline builds them): the profiled program and its merged profile.
    pub fn engine(
        &self,
        plan: &baylee_pgo::Plan,
        artifact: baylee_pgo::EngineArtifact,
    ) -> Run<(PathBuf, PathBuf)> {
        let variant = plan.for_artifact(artifact);
        let directory = variant
            .build()
            .map_err(|failure| self.pgo_failed(&failure))?;
        Ok((
            directory.join("baylee-engine-server"),
            variant.work.join("merged.profdata"),
        ))
    }

    /// One variant as it is, without a profile, for a quick build only. The
    /// next variant built takes its place.
    pub fn plain_engine(&self, artifact: baylee_pgo::EngineArtifact) -> Run<PathBuf> {
        run_build(self.cargo_build().args(plain_engine_args(artifact)))?;
        Ok(self.release().join("baylee-engine-server"))
    }

    /// The browser client (#327), trunk's `dist` into `dist`, served at
    /// `/play/`: true once it built and holds its page. trunk runs cargo
    /// from `PATH`, which a systemd unit's `PATH` may not have, so the
    /// cargo's directory comes first. A warning fails it, through cargo and
    /// not `RUSTFLAGS`, which would replace the target's own flags and with
    /// them the wasm SIMD the Mana-AI's net runs on (`.cargo/config.toml`).
    /// So does a build over its budget ([`crate::webclient`]).
    pub fn play(&self, trunk: &str, dist: &Path) -> bool {
        // trunk runs in the client's directory: a relative `--dist` would land
        // there, and the page be looked for here.
        let dist = &self.root.join(dist);
        let cargo_dir = Path::new(self.cargo)
            .parent()
            .map_or_default(Path::to_path_buf);
        let path = std::env::join_paths(std::iter::once(cargo_dir).chain(std::env::split_paths(
            &std::env::var_os("PATH").unwrap_or_default(),
        )))
        .unwrap_or_default();
        let client = self.root.join("crates/baylee-client");
        let mut build = self.command(&[
            trunk,
            "build",
            "index.html",
            "--release",
            "--locked",
            "--public-url",
            "/play/",
            "--dist",
        ]);
        build
            .arg(dist)
            .current_dir(&client)
            .env("PWD", &client)
            .env("PATH", path)
            .env("CARGO_BUILD_WARNINGS", "deny");
        if run_build(&mut build).is_err() {
            return false;
        }
        // Trunk holds this file while it writes and leaves it behind (0.22 on).
        // It is no part of the page, and everything in `dist` is served.
        let _ = fs::remove_file(dist.join(".trunk-lock"));
        match crate::webclient::check(dist) {
            Ok(size) => {
                self.say(&format!(
                    "browser client: {} bytes of WebAssembly, {} as gzip, {}",
                    size.wasm,
                    size.wasm_gzip,
                    crate::webclient::pack_all(&size).join(", ")
                ));
                true
            }
            Err(error) => {
                self.say(&error);
                false
            }
        }
    }

    /// The feedback service's web UI (`web/feedback`, #311): `npm ci` and
    /// `npm run build`; where it lands, relative to the checkout
    /// (`web/feedback/dist`, as the deploy's commands have always named it),
    /// once it built and holds its page.
    pub fn feedback_web(&self, npm: &str) -> Option<PathBuf> {
        let ui = self.root.join("web/feedback");
        let built = sh::quiet(cmd(&[npm, "ci", "--no-audit", "--no-fund"]).current_dir(&ui))
            && sh::quiet(cmd(&[npm, "run", "build"]).current_dir(&ui));
        let dist = PathBuf::from("web/feedback/dist");
        (built && self.root.join(&dist).join("index.html").is_file()).then_some(dist)
    }

    /// Step 3: Adventure's programs.
    pub fn world(&self) -> Run {
        let mut build = self.cargo_build();
        for package in WORLD_PACKAGES {
            build.args(["-p", package]);
        }
        run_build(&mut build)
    }
}

/// A variant's selection for a build of its own. The workload's crate is
/// selected with it, as in every build of a release's engine: what one cargo
/// run selects decides the features, and some are named by that crate.
fn plain_engine_args(artifact: baylee_pgo::EngineArtifact) -> Vec<String> {
    let mut args = vec!["-p".to_owned(), "baylee-perf".to_owned()];
    args.extend(artifact.cargo_args());
    args
}

/// Copies the plain files and directories under `from` to a new `to`: a
/// built or verified tree into a stage or a package. Anything else (a link,
/// a device) is an error.
pub(crate) fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    let _ = fs::remove_dir_all(to);
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let target = to.join(entry.file_name());
        if kind.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else if kind.is_file() {
            fs::copy(entry.path(), target)?;
        } else {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("{} is not a plain file", entry.path().display()),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cargo takes each variant's selection, and the engine gets exactly the
    /// variant's own features.
    #[test]
    fn a_plain_engine_has_the_features_a_release_gives_it() {
        for artifact in baylee_pgo::EngineArtifact::ALL {
            let mut args = plain_engine_args(artifact);
            // `cargo tree` selects packages, not binaries.
            while let Some(at) = args.iter().position(|arg| arg == "--bin") {
                args.drain(at..=at + 1);
            }
            let tree = sh::out_quiet(
                Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
                    .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
                    .args(["tree", "--locked", "--offline", "-e", "features"])
                    .args(&args)
                    .args(["-i", "baylee-engine-server", "--prefix", "none"]),
            )
            .unwrap_or_else(|| panic!("cargo refuses {args:?}"));
            let on = |feature: &str| {
                tree.contains(&format!("baylee-engine-server feature \"{feature}\""))
            };
            let wanted = match artifact {
                baylee_pgo::EngineArtifact::Standard => (false, false),
                baylee_pgo::EngineArtifact::StandardLoops => (true, false),
                baylee_pgo::EngineArtifact::Tower => (false, true),
            };
            assert_eq!((on("loop-detection"), on("tower")), wanted, "{args:?}");
        }
    }
}
