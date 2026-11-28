//! Daily and Weekly across a deploy (`docs/deploy-hooks.md` §"Challenges
//! across a deploy", `docs/challenges.md` §"Retained executors"), on a server
//! whose publisher unit `baylee-challenges` is installed.
//!
//! A published Daily or Weekly names the build that certified it. The gateway
//! starts it only on an engine of exactly that build which it would also take
//! for its own kind: the same protocol, variant, features, rules and AI
//! (`baylee-gateway` `pick_variant`). So a deploy:
//!
//! 1. after building, before it holds admission, compares the new
//!    standard-loops engine with the engine of every build a published task
//!    still needs, and waits while one would no longer start ([`Deploy::challenge_gate`]).
//!    The timer asks again from the identity it probed (`state/gated`),
//!    without building again;
//! 2. still before the hold, keeps the outgoing standard-loops engine in
//!    `engines/standard-loops-<rev10>/` with an agent of its own,
//!    `baylee-agent-retained-<rev10>`, named by the engine's own build
//!    ([`Deploy::retain_outgoing`]); always, because the old publisher goes on
//!    publishing until the switch;
//! 3. once the new gateway answers, installs this release's publisher in
//!    `challenges/<rev>/`: the `challenge` it built and a checkout of its
//!    source ([`Deploy::install_publisher`]);
//! 4. then, and on every later run, proves that publisher with a generated
//!    Daily whose executor must be the installed engine's build, points
//!    `challenges/current` and the drop-in's `--state-dir` at it, starts the
//!    kept agents, and retires each kept build no published task needs any
//!    more ([`Deploy::reconcile_challenges`]).
//!
//! Which builds are needed is read from what was published, the slot files of
//! every publisher's state directory (`<kind>-<start>.json`: its executor and
//! period), never from the deploy history. What cannot be read means wait: no
//! release passes the gate and nothing is retired. `--force` does not waive
//! the gate; `stage <rev> --despite-challenges` does, by hand. The slot files
//! hold the private package: only the executor and the period are taken from
//! them, and nothing of a file is ever printed.
//!
//! The Tower cohort's pinned engine and `tower-engine.conf` are not touched,
//! and a published Tower activity stops the gate: this deploy keeps none.
use super::{Deploy, Run, Stop, engine, must, out_quiet, quiet, read_trim, say, short};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

/// The publisher's unit; without it this server publishes no challenges.
const UNIT: &str = "baylee-challenges";
/// The engine a Daily or Weekly runs on.
const ENGINE: &str = engine::BINARIES[1];
/// The kept agents' units, `<prefix><rev10>.service`.
const RETAINED: &str = "baylee-agent-retained-";
/// The publisher's drop-in, whose `ExecStart` names its `--state-dir`.
const DROP_IN: &str = "baylee-challenges.service.d/override.conf";
/// How long after its last period a kept build stays, and how old a kept
/// agent must be before it goes: a game begun just before a period ends goes
/// on, and the old publisher may have been mid-run at the switch.
const GRACE: i64 = 86_400;
/// How often a publisher that failed its proof is tried again.
const RETRY: i64 = 3_600;

/// What the gate and the kept agents compare of an engine (its `--metadata`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Engine {
    protocol: u64,
    variant: String,
    build: String,
    features: String,
    rules: String,
    ai: String,
}

impl Engine {
    /// From an engine's `--metadata` document.
    fn read(metadata: &str) -> Option<Self> {
        let value: serde_json::Value = serde_json::from_str(metadata.trim()).ok()?;
        let text = |key: &str| value.get(key)?.as_str().map(str::to_owned);
        Some(Self {
            protocol: value.get("protocol")?.as_u64()?,
            variant: text("variant")?,
            build: text("build")?,
            features: text("features")?,
            rules: text("rules")?,
            ai: text("ai")?,
        })
    }

    /// Asks the executable at `path`; `None` when it is not there or does
    /// not answer with a document.
    fn probe(path: &Path) -> Option<Self> {
        if !path.is_file() {
            return None;
        }
        Self::read(&out_quiet(Command::new(path).arg("--metadata"))?)
    }

    /// What of `native` the gateway would find different in this engine,
    /// when a published task of this engine's build asks for it; empty when
    /// it would start the task.
    fn differs_from(&self, native: &Self) -> Vec<String> {
        let mut differs = Vec::new();
        if self.protocol != native.protocol {
            differs.push(format!(
                "protocol {} (the release speaks {})",
                self.protocol, native.protocol
            ));
        }
        for (name, kept, new) in [
            ("variant", &self.variant, &native.variant),
            ("features", &self.features, &native.features),
            ("rules", &self.rules, &native.rules),
            ("AI", &self.ai, &native.ai),
        ] {
            if kept != new {
                differs.push(format!("{name} {kept} (the release has {new})"));
            }
        }
        differs
    }
}

/// The revision a build names in its stamp, `0.2.3-beta.o1+build.7
/// (12a98cea80)`, which names the kept engine's folder and agent.
fn rev10_of(build: &str) -> Option<&str> {
    let inside = build.rsplit_once('(')?.1.strip_suffix(')')?;
    revision(inside).then_some(inside)
}

/// A short revision as this deploy names folders and units with it.
fn revision(text: &str) -> bool {
    (7..=40).contains(&text.len())
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Unix seconds as the log says them: `2026-11-30 00:00 UTC`.
fn utc(seconds: i64) -> String {
    let days = seconds.div_euclid(86_400);
    let minutes = seconds.rem_euclid(86_400) / 60;
    // Howard Hinnant's civil_from_days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02} UTC",
        minutes / 60,
        minutes % 60
    )
}

/// The builds published tasks still need, each with when its last period
/// ends, from the slot files (`name`, contents) of the publishers' state
/// directories. A Daily or Weekly is needed until [`GRACE`] after its end.
///
/// # Errors
/// A slot file that cannot be read, and a Tower activity still running,
/// which this deploy keeps no engine for. A message never quotes a file.
fn needed(files: &[(String, String)], now: i64) -> Result<BTreeMap<String, i64>, String> {
    let mut builds = BTreeMap::<String, i64>::new();
    for (name, body) in files {
        let Some((kind, start)) = name
            .strip_suffix(".json")
            .and_then(|stem| stem.split_once('-'))
            .filter(|(_, start)| !start.is_empty() && start.bytes().all(|b| b.is_ascii_digit()))
        else {
            continue;
        };
        let start: i64 = start
            .parse()
            .map_err(|_| format!("the slot file {name} names no start"))?;
        match kind {
            "daily" | "weekly" => {}
            "tower" => {
                // A Tower run is weekly; its manifest is not read here.
                let ends = start + 604_800;
                if ends + GRACE > now {
                    return Err(format!(
                        "the Tower activity {name} runs until {}; this deploy keeps no Tower activity",
                        utc(ends)
                    ));
                }
                continue;
            }
            _ => continue,
        }
        let value: serde_json::Value = serde_json::from_str(body)
            .map_err(|_| format!("the slot file {name} cannot be read"))?;
        let description = value.get("description");
        let executor = description
            .and_then(|d| d.get("executor"))
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| format!("the slot file {name} names no executor"))?;
        let period = description.and_then(|d| d.get("period"));
        let ends = period
            .and_then(|p| p.get("ends_at"))
            .and_then(serde_json::Value::as_i64)
            .ok_or_else(|| format!("the slot file {name} names no period"))?;
        let same_kind = period
            .and_then(|p| p.get("kind"))
            .and_then(serde_json::Value::as_str)
            == Some(kind);
        if !same_kind || ends <= start {
            return Err(format!("the slot file {name} does not hold its own period"));
        }
        if ends + GRACE > now {
            let latest = builds.entry(executor.to_owned()).or_insert(ends);
            *latest = (*latest).max(ends);
        }
    }
    Ok(builds)
}

/// The drop-in's `--state-dir`: the one non-empty `ExecStart=` naming it.
fn state_dir(text: &str) -> Option<String> {
    let mut found = None;
    for line in text.lines() {
        let Some(command) = line.trim().strip_prefix("ExecStart=") else {
            continue;
        };
        let mut words = command.split_whitespace();
        if command.trim().is_empty() {
            continue;
        }
        let dir = words.by_ref().skip_while(|w| *w != "--state-dir").nth(1)?;
        if found.replace(dir.to_owned()).is_some() {
            return None;
        }
    }
    found
}

/// The drop-in with that `--state-dir` set to `dir`, every other line and
/// word as it was; `None` when [`state_dir`] finds none to change.
fn with_state_dir(text: &str, dir: &str) -> Option<String> {
    state_dir(text)?;
    let mut lines: Vec<String> = Vec::new();
    for line in text.lines() {
        let command = line.trim().strip_prefix("ExecStart=");
        if command.is_some_and(|c| c.split_whitespace().any(|w| w == "--state-dir")) {
            let mut words: Vec<&str> = line.split(' ').collect();
            let at = words.iter().position(|w| *w == "--state-dir")?;
            *words.get_mut(at + 1)? = dir;
            lines.push(words.join(" "));
        } else {
            lines.push(line.to_owned());
        }
    }
    let mut out = lines.join("\n");
    if text.ends_with('\n') {
        out.push('\n');
    }
    Some(out)
}

/// The kept agent's settings, read after `secrets.env` and `agent.env`: its
/// one engine, no siblings beside it, and the build it serves.
fn retained_env(rev10: &str, engine: &Path, build: &str) -> String {
    format!(
        "# Written by baylee-deploy (docs/deploy-hooks.md §\"Challenges across a deploy\"):\n\
         # the agent of the published Daily and Weekly certified by {build}.\n\
         BAYLEE_AGENT_NAME=retained-{rev10}\n\
         BAYLEE_ENGINE_BIN={}\n\
         BAYLEE_ENGINE_BINS=\n\
         BAYLEE_ENGINE_BUILD=\"{build}\"\n",
        engine.display()
    )
}

/// The kept agent's unit: the agent's own, with the kept settings last.
fn retained_unit(etc: &Path, bin: &Path, env: &Path, build: &str) -> String {
    format!(
        "# Written by baylee-deploy (docs/deploy-hooks.md §\"Challenges across a deploy\").\n\
         [Unit]\n\
         Description=Baylee agent for the challenges of {build}\n\
         After=network-online.target baylee-gateway.service\n\
         Wants=network-online.target\n\
         \n\
         [Service]\n\
         User=baylee\n\
         Group=baylee\n\
         WorkingDirectory=/var/lib/baylee\n\
         EnvironmentFile={}\n\
         EnvironmentFile={}\n\
         EnvironmentFile={}\n\
         ExecStart={}\n\
         Restart=always\n\
         RestartSec=3\n\
         NoNewPrivileges=true\n\
         ProtectSystem=strict\n\
         ProtectHome=true\n\
         PrivateTmp=true\n\
         ReadWritePaths=/var/lib/baylee\n\
         LimitNOFILE=65536\n\
         KillMode=process\n\
         \n\
         [Install]\n\
         WantedBy=multi-user.target\n",
        etc.join("secrets.env").display(),
        etc.join("agent.env").display(),
        env.display(),
        bin.join("baylee-agent").display(),
    )
}

/// The value of `name` in an env file's text, unquoted.
fn env_value(text: &str, name: &str) -> Option<String> {
    let value = text.lines().rev().find_map(|line| {
        line.trim()
            .strip_prefix(name)
            .and_then(|rest| rest.strip_prefix('='))
    })?;
    let value = value.trim();
    Some(
        value
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .unwrap_or(value)
            .to_owned(),
    )
}

impl Deploy {
    /// Whether this server publishes Daily and Weekly challenges.
    pub(super) fn challenges_here() -> bool {
        Self::installed(UNIT)
    }

    fn now() -> i64 {
        i64::try_from(super::sh::now()).unwrap_or(i64::MAX)
    }

    /// Every slot file of every publisher's state directory, as root reads
    /// it (the directories are the publisher's, 0700).
    fn slot_files(&self) -> Result<Vec<(String, String)>, String> {
        let state = self.p.challenges_state.display().to_string();
        let listing = out_quiet(&mut self.sudo(&[
            "find",
            &state,
            "-mindepth",
            "1",
            "-maxdepth",
            "2",
            "-type",
            "f",
            "-name",
            "*.json",
        ]))
        .ok_or_else(|| format!("the publishers' state in {state} cannot be listed"))?;
        let mut files = Vec::new();
        for path in listing.lines().filter(|line| !line.is_empty()) {
            let name = Path::new(path)
                .file_name()
                .map_or_default(|n| n.to_string_lossy().into_owned());
            if !["daily-", "weekly-", "tower-"]
                .iter()
                .any(|kind| name.starts_with(kind))
            {
                continue;
            }
            let body = out_quiet(&mut self.sudo(&["cat", path]))
                .ok_or_else(|| format!("the slot file {name} cannot be read"))?;
            files.push((name, body));
        }
        Ok(files)
    }

    /// The builds published tasks need now ([`needed`]).
    fn needed_now(&self) -> Result<BTreeMap<String, i64>, String> {
        needed(&self.slot_files()?, Self::now())
    }

    /// The kept standard-loops engines, by their folder's revision.
    fn kept_engines(&self) -> Vec<(String, PathBuf)> {
        let Ok(entries) = fs::read_dir(&self.p.engines) else {
            return Vec::new();
        };
        let mut kept: Vec<(String, PathBuf)> = entries
            .flatten()
            .filter_map(|entry| {
                let name = entry.file_name().to_string_lossy().into_owned();
                let rev10 = name.strip_prefix("standard-loops-")?;
                revision(rev10).then(|| (rev10.to_owned(), entry.path().join(ENGINE)))
            })
            .collect();
        kept.sort();
        kept
    }

    /// Every standard-loops engine on this server, the installed one first,
    /// by its build.
    fn engines_by_build(&self) -> BTreeMap<String, Engine> {
        let mut engines = BTreeMap::new();
        let paths = std::iter::once(self.p.bin.join(ENGINE))
            .chain(self.kept_engines().into_iter().map(|(_, path)| path));
        for path in paths {
            if let Some(engine) = Engine::probe(&path) {
                engines.entry(engine.build.clone()).or_insert(engine);
            }
        }
        engines
    }

    fn gated(&self) -> PathBuf {
        self.p.state.join("gated")
    }

    /// The release a gate is holding back, which the timer stages again;
    /// none once that release is deployed.
    pub(super) fn gated_rev(&self) -> Option<String> {
        let text = fs::read_to_string(self.gated()).ok()?;
        let rev = text
            .lines()
            .next()
            .map(str::to_owned)
            .filter(|r| revision(r))?;
        if rev == read_trim(&self.p.state.join("deployed")) {
            let _ = fs::remove_file(self.gated());
            return None;
        }
        Some(rev)
    }

    /// Before building `rev`: whether a gate held it back on an earlier run
    /// and still does, checked from the identity probed then. True means
    /// wait (said why).
    pub(super) fn still_gated(&self, rev: &str) -> bool {
        let Ok(text) = fs::read_to_string(self.gated()) else {
            return false;
        };
        if self.despite_challenges {
            let _ = fs::remove_file(self.gated());
            return false;
        }
        let mut lines = text.lines();
        let (Some(gated), Some(metadata)) = (lines.next(), lines.next()) else {
            let _ = fs::remove_file(self.gated());
            return false;
        };
        if gated != rev {
            return false;
        }
        let Some(native) = Engine::read(metadata) else {
            let _ = fs::remove_file(self.gated());
            return false;
        };
        match self.challenge_check(&native) {
            Ok(()) => {
                let _ = fs::remove_file(self.gated());
                false
            }
            Err(why) => {
                say(&format!("waiting for {}: {why}", short(rev)));
                true
            }
        }
    }

    /// After building `rev`, before the hold: whether its standard-loops engine
    /// (`staged`) starts every published task the outgoing builds certified.
    /// False means wait (said why, and the probed identity kept for the next
    /// run, which then does not build again).
    pub(super) fn challenge_gate(&self, rev: &str, staged: &Path) -> bool {
        if !Self::challenges_here() {
            return true;
        }
        if self.despite_challenges {
            let _ = fs::remove_file(self.gated());
            say(&format!(
                "{}: deployed despite the published challenges (--despite-challenges); tasks an old build certified may not start",
                short(rev)
            ));
            return true;
        }
        let metadata = out_quiet(Command::new(staged).arg("--metadata")).unwrap_or_default();
        let checked = Engine::read(&metadata)
            .ok_or_else(|| format!("the new {ENGINE} does not answer --metadata"))
            .and_then(|native| self.challenge_check(&native));
        match checked {
            Ok(()) => {
                let _ = fs::remove_file(self.gated());
                true
            }
            Err(why) => {
                say(&format!("waiting for {}: {why}", short(rev)));
                if !metadata.trim().is_empty() {
                    let _ = fs::write(self.gated(), format!("{rev}\n{}\n", metadata.trim()));
                }
                false
            }
        }
    }

    /// Whether `native` starts every task a published slot needs, on the
    /// engine of its build here.
    fn challenge_check(&self, native: &Engine) -> Result<(), String> {
        let needed = self.needed_now()?;
        let engines = self.engines_by_build();
        for (build, ends) in &needed {
            if *build == native.build {
                continue;
            }
            match engines.get(build) {
                Some(kept) => {
                    let differs = kept.differs_from(native);
                    if !differs.is_empty() {
                        return Err(format!(
                            "tasks certified by {build} are published until {}, and its engine has {}: the new gateway would not start them",
                            utc(*ends),
                            differs.join(", ")
                        ));
                    }
                }
                None => say(&format!(
                    "no engine of {build} is on this server: its tasks (until {}) cannot start, with or without this deploy",
                    utc(*ends)
                )),
            }
        }
        Ok(())
    }

    /// Before the hold: keeps the installed standard-loops engine with an
    /// agent of its own, named by its build, unless that is kept already.
    /// The agent is enabled here and started once the new gateway answers.
    ///
    /// # Errors
    /// What would leave its published tasks without an engine; nothing is
    /// held or replaced then.
    pub(super) fn retain_outgoing(&self) -> Run {
        if !Self::challenges_here() {
            return Ok(());
        }
        let installed = self.p.bin.join(ENGINE);
        let Some(outgoing) = Engine::probe(&installed) else {
            say(&format!(
                "{} does not answer --metadata: its published challenges would lose their engine",
                installed.display()
            ));
            return Err(Stop(1));
        };
        let Some(rev10) = rev10_of(&outgoing.build).map(str::to_owned) else {
            say(&format!(
                "the installed engine's build {} names no revision to keep it under",
                outgoing.build
            ));
            return Err(Stop(1));
        };
        let folder = self.p.engines.join(format!("standard-loops-{rev10}"));
        let kept = folder.join(ENGINE);
        let unit = self.retained_unit_path(&rev10);
        if unit.is_file() && Engine::probe(&kept).is_some_and(|k| k.build == outgoing.build) {
            return Ok(());
        }
        let folder_text = folder.display().to_string();
        must(&mut self.sudo(&["install", "-d", "-m755", &folder_text]))?;
        must(&mut self.sudo(&[
            "install",
            "-m755",
            &installed.display().to_string(),
            &format!("{folder_text}/"),
        ]))?;
        let env = self.p.etc.join(format!("agent-retained-{rev10}.env"));
        self.put(
            &env,
            &retained_env(&rev10, &kept, &outgoing.build),
            &format!("agent-retained-{rev10}.env"),
        )?;
        self.put(
            &unit,
            &retained_unit(&self.p.etc, &self.p.bin, &env, &outgoing.build),
            &format!("{RETAINED}{rev10}.service"),
        )?;
        must(&mut self.sudo(&["systemctl", "daemon-reload"]))?;
        must(&mut self.sudo(&["systemctl", "enable", &format!("{RETAINED}{rev10}")]))?;
        say(&format!(
            "the engine of {} kept with its own agent for its published challenges",
            outgoing.build
        ));
        Ok(())
    }

    /// Writes `text` to `to` (root, 0644), through the state directory.
    fn put(&self, to: &Path, text: &str, name: &str) -> Run {
        let staged = self.p.state.join(name);
        fs::write(&staged, text).map_err(|_| Stop(1))?;
        let done = must(&mut self.sudo(&[
            "install",
            "-m644",
            &staged.display().to_string(),
            &to.display().to_string(),
        ]));
        let _ = fs::remove_file(&staged);
        done
    }

    fn retained_unit_path(&self, rev10: &str) -> PathBuf {
        self.p.systemd.join(format!("{RETAINED}{rev10}.service"))
    }

    /// The kept agents' revisions, from their units.
    fn retained_units(&self) -> Vec<String> {
        let Ok(entries) = fs::read_dir(&self.p.systemd) else {
            return Vec::new();
        };
        let mut revisions: Vec<String> = entries
            .flatten()
            .filter_map(|entry| {
                let name = entry.file_name().to_string_lossy().into_owned();
                let rev10 = name.strip_prefix(RETAINED)?.strip_suffix(".service")?;
                revision(rev10).then(|| rev10.to_owned())
            })
            .collect();
        revisions.sort();
        revisions
    }

    /// Once the new gateway answers, before the stage is dropped: this
    /// release's publisher in `challenges/<rev>/`, beside the running one.
    /// Never stops the deploy; a publisher not installed says why.
    pub(super) fn install_publisher(&self, rev: &str) {
        if !Self::challenges_here() {
            return;
        }
        let staged = self.p.staged("challenge");
        if !staged.is_file() {
            say(&format!(
                "{}: no publisher was built; the challenges stay on the running one",
                short(rev)
            ));
            return;
        }
        let home = self.p.challenges.join(rev);
        if let Err(Stop(_)) = self.publisher_files(rev, &staged, &home) {
            say(&format!(
                "the publisher of {} was not installed; the challenges stay on the running one",
                short(rev)
            ));
        }
    }

    fn publisher_files(&self, rev: &str, staged: &Path, home: &Path) -> Run {
        let home_text = home.display().to_string();
        must(&mut self.sudo(&["install", "-d", "-m755", &home_text]))?;
        must(&mut self.sudo(&[
            "install",
            "-m755",
            &staged.display().to_string(),
            &format!("{home_text}/challenge"),
        ]))?;
        // Cloned as the deploy's user, who owns the source tree, then handed
        // to the publisher, who checks it as its own (`challenge` `source.rs`).
        let clone = self.p.state.join("challenge-source");
        let _ = fs::remove_dir_all(&clone);
        must(
            Command::new("git")
                .args(["clone", "-q", "--no-hardlinks", "--no-checkout"])
                .arg(&self.p.src)
                .arg(&clone),
        )?;
        must(
            Command::new("git")
                .arg("-C")
                .arg(&clone)
                .args(["checkout", "-q", "--detach", rev]),
        )?;
        let source = home.join("source").display().to_string();
        must(&mut self.sudo(&["rm", "-rf", &source]))?;
        must(&mut self.sudo(&["mv", &clone.display().to_string(), &source]))?;
        must(&mut self.sudo(&["chown", "-R", "baylee:baylee", &source]))?;
        say(&format!("publisher of {} installed", short(rev)));
        Ok(())
    }

    /// After a deploy, and on every run after: the kept agents running, the
    /// publisher on the deployed release, and kept builds no published task
    /// needs retired. Never stops anything; what waits says why.
    pub(super) fn reconcile_challenges(&self) {
        if !Self::challenges_here() {
            return;
        }
        for rev10 in self.retained_units() {
            let unit = format!("{RETAINED}{rev10}");
            if !quiet(Command::new("systemctl").args(["is-active", "--quiet", &unit]))
                && quiet(Command::new("systemctl").args(["is-enabled", "--quiet", &unit]))
                && must(&mut self.sudo(&["systemctl", "start", &unit])).is_ok()
            {
                say(&format!("{unit} started"));
            }
        }
        self.activate_publisher();
        self.retire();
    }

    fn drop_in(&self) -> PathBuf {
        self.p.systemd.join(DROP_IN)
    }

    /// Points the publisher at the deployed release once it proved itself.
    fn activate_publisher(&self) {
        let deployed = read_trim(&self.p.state.join("deployed"));
        if deployed.len() < 10 || !revision(&deployed) {
            return;
        }
        let home = self.p.challenges.join(&deployed);
        if !home.join("challenge").is_file() {
            return;
        }
        let rev10 = &deployed[..10];
        let state = self.p.challenges_state.join(rev10).display().to_string();
        let drop_in = self.drop_in().display().to_string();
        let Some(text) = out_quiet(&mut self.sudo(&["cat", &drop_in])) else {
            say(&format!(
                "{drop_in} cannot be read: the publisher is switched to {} by hand",
                short(&deployed)
            ));
            return;
        };
        let current = self.p.challenges.join("current");
        let points = fs::read_link(&current).is_ok_and(|to| to == home);
        if points && state_dir(&text).as_deref() == Some(state.as_str()) {
            return;
        }
        let Some(switched) = with_state_dir(&text, &state) else {
            say(&format!(
                "{drop_in} names no single ExecStart with --state-dir: the publisher is switched to {} by hand",
                short(&deployed)
            ));
            return;
        };
        let failed = self.p.state.join("publisher-proof-failed");
        let last: i64 = read_trim(&failed).parse().unwrap_or(0);
        if Self::now() - last < RETRY {
            return;
        }
        if let Err(why) = self.prove_publisher(&home, rev10) {
            let _ = fs::write(&failed, format!("{}\n", Self::now()));
            say(&format!(
                "the publisher stays on its build: the one of {} {why}; tried again in an hour",
                short(&deployed)
            ));
            return;
        }
        let _ = fs::remove_file(&failed);
        if self.point_publisher(&home, &state, &switched).is_err() {
            say(&format!(
                "the publisher was not switched to {}; tried again on the next run",
                short(&deployed)
            ));
            return;
        }
        say(&format!(
            "publisher switched to {} (state in {state})",
            short(&deployed)
        ));
    }

    /// A Daily generated by the publisher in `home` as the publisher runs it,
    /// whose executor must be the build of the installed engine: what it
    /// publishes then starts here.
    fn prove_publisher(&self, home: &Path, rev10: &str) -> Result<(), String> {
        let engine = Engine::probe(&self.p.bin.join(ENGINE))
            .ok_or_else(|| "has no installed engine to prove against".to_owned())?;
        let state = self.p.challenges_state.display().to_string();
        let out = self
            .p
            .challenges_state
            .join(format!("preflight-{rev10}"))
            .display()
            .to_string();
        let _ = quiet(&mut self.sudo(&["rm", "-rf", &out]));
        let generated = quiet(&mut self.sudo(&[
            "-u",
            "baylee",
            "env",
            &format!("HOME={state}"),
            &home.join("challenge").display().to_string(),
            "generate",
            "--kind",
            "daily",
            "--at",
            &Self::now().to_string(),
            // Another seed each hour: a proof that failed on one candidate
            // set does not fail on the same set again.
            "--seed",
            &Self::now().to_string(),
            "--candidates",
            "4",
            "--source-dir",
            &home.join("source").display().to_string(),
            "--out",
            &out,
        ]));
        let report = out_quiet(&mut self.sudo(&["cat", &format!("{out}/report.json")]));
        let _ = quiet(&mut self.sudo(&["rm", "-rf", &out]));
        if !generated {
            return Err("did not generate a Daily".into());
        }
        let executor = report
            .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
            .and_then(|value| value.get("executor")?.as_str().map(str::to_owned))
            .ok_or_else(|| "generated a Daily with no executor".to_owned())?;
        if executor != engine.build {
            return Err(format!(
                "certifies for {executor}, and the installed engine is {}",
                engine.build
            ));
        }
        Ok(())
    }

    /// The publisher's state directory, drop-in and `current`, with its timer
    /// stopped meanwhile. A run already under way finishes on its old build.
    fn point_publisher(&self, home: &Path, state: &str, switched: &str) -> Run {
        let timer = format!("{UNIT}.timer");
        let ticking = quiet(Command::new("systemctl").args(["is-active", "--quiet", &timer]));
        must(&mut self.sudo(&[
            "install", "-d", "-o", "baylee", "-g", "baylee", "-m700", state,
        ]))?;
        if ticking {
            must(&mut self.sudo(&["systemctl", "stop", &timer]))?;
        }
        let pointed = self
            .put(&self.drop_in(), switched, "challenges-override.conf")
            .and_then(|()| {
                must(&mut self.sudo(&[
                    "ln",
                    "-sfn",
                    &home.display().to_string(),
                    &self.p.challenges.join("current").display().to_string(),
                ]))
            })
            .and_then(|()| must(&mut self.sudo(&["systemctl", "daemon-reload"])));
        if ticking && must(&mut self.sudo(&["systemctl", "start", &timer])).is_err() {
            say(&format!("{timer} did not start again"));
        }
        pointed
    }

    /// Retires each kept agent whose build no published task needs: never
    /// the installed build, never the publisher's, never one kept less than
    /// [`GRACE`] ago, and nothing at all while the slots, the installed
    /// engine or the publisher's drop-in cannot be read.
    fn retire(&self) {
        let units = self.retained_units();
        if units.is_empty() {
            return;
        }
        let needed = match self.needed_now() {
            Ok(needed) => needed,
            Err(why) => {
                say(&format!("no kept build is retired: {why}"));
                return;
            }
        };
        let Some(installed) = Engine::probe(&self.p.bin.join(ENGINE))
            .and_then(|engine| rev10_of(&engine.build).map(str::to_owned))
        else {
            say("no kept build is retired: the installed engine names no build");
            return;
        };
        let Some(publishing) =
            out_quiet(&mut self.sudo(&["cat", &self.drop_in().display().to_string()]))
                .and_then(|text| state_dir(&text))
                .and_then(|dir| {
                    Path::new(&dir)
                        .file_name()
                        .map(|name| name.to_string_lossy().into_owned())
                })
        else {
            say("no kept build is retired: the publisher's drop-in names no state directory");
            return;
        };
        let mut retired = false;
        for rev10 in units {
            if rev10 == installed || rev10 == publishing {
                continue;
            }
            let env = self.p.etc.join(format!("agent-retained-{rev10}.env"));
            let young = fs::metadata(&env)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|at| at.elapsed().ok())
                .is_none_or(|age| i64::try_from(age.as_secs()).unwrap_or(i64::MAX) < GRACE);
            if young {
                continue;
            }
            let folder = self.p.engines.join(format!("standard-loops-{rev10}"));
            let build = Engine::probe(&folder.join(ENGINE))
                .map(|e| e.build)
                .or_else(|| env_value(&fs::read_to_string(&env).ok()?, "BAYLEE_ENGINE_BUILD"));
            let Some(build) = build else {
                say(&format!(
                    "{RETAINED}{rev10} names no build: kept until it is looked at"
                ));
                continue;
            };
            if needed.contains_key(&build) {
                continue;
            }
            let unit = format!("{RETAINED}{rev10}");
            if must(&mut self.sudo(&["systemctl", "disable", "--now", &unit])).is_err() {
                continue;
            }
            let _ = must(&mut self.sudo(&[
                "rm",
                "-f",
                &self.retained_unit_path(&rev10).display().to_string(),
                &env.display().to_string(),
            ]));
            let _ = must(&mut self.sudo(&["rm", "-rf", &folder.display().to_string()]));
            retired = true;
            say(&format!(
                "{unit} retired: no published task needs {build} any more"
            ));
        }
        if retired {
            let _ = must(&mut self.sudo(&["systemctl", "daemon-reload"]));
        }
    }
}

#[cfg(test)]
mod tests;
