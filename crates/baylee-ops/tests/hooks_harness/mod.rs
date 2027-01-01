//! A server for `baylee-deploy` to deploy to, kept between
//! runs: every command that would change a real one is a stand-in that
//! notes its arguments, and the files under `ctl/` say what the machine
//! answers (the dispatcher's status per phase, the games `/health` counts,
//! what `/info` names, which release tags exist). The deploy hooks
//! themselves are the dispatcher's business (`crates/baylee-deploy-hooks`);
//! here a stand-in for it notes the phase, the commit, and whether the
//! admission hold was up and a stage was there when it was called.

#![allow(dead_code)] // each test binary uses its own part

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

pub mod packages;
#[path = "../support/profile_stubs.rs"]
mod profile_stubs;

/// The release a test deploys, and the one after it.
pub const A: &str = "aaaaaaaaaa0123456789aaaaaaaaaa0123456789";
pub const B: &str = "bbbbbbbbbb0123456789bbbbbbbbbb0123456789";

/// A stand-in command that appends its name and arguments to `calls` and
/// then runs `body`.
fn stub(dir: &Path, name: &str, body: &str) {
    let path = dir.join(name);
    std::fs::write(
        &path,
        format!("#!/usr/bin/env bash\necho \"{name} $*\" >> \"$DEPLOY_CALLS\"\n{body}\n"),
    )
    .unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// Reads the next answer from a `ctl` file: one per line, the last one
/// repeated once the others are used up.
const NEXT: &str = r#"next() {
    local file=$CTL/$1 first
    [ -f "$file" ] || { echo "$2"; return; }
    first=$(head -n1 "$file")
    if [ "$(wc -l < "$file")" -gt 1 ]; then
        tail -n +2 "$file" > "$file.rest" && mv "$file.rest" "$file"
    fi
    echo "$first"
}"#;

/// What one run of the deployer did.
/// The importer itself, not the `sudo` or `timeout` around it.
fn is_catalog_upgrade(line: &str) -> bool {
    line.starts_with("baylee-catalog --settings ") && line.ends_with(" upgrade")
}

pub struct Ran {
    pub ok: bool,
    pub code: Option<i32>,
    /// What it printed (its log lines).
    pub said: String,
    /// Every stand-in command it ran, one per line, in order.
    pub calls: String,
}

impl Ran {
    pub fn lines(&self) -> Vec<&str> {
        self.calls.lines().collect()
    }

    /// Where `wanted` is among the calls, or a panic that shows them.
    pub fn at(&self, wanted: &str) -> usize {
        self.calls
            .lines()
            .position(|l| l == wanted)
            .unwrap_or_else(|| panic!("no `{wanted}` in:\n{}\nsaid:\n{}", self.calls, self.said))
    }

    /// Where the importer's upgrade was run (`baylee-catalog --settings …
    /// upgrade`, the URL read from the settings files and never on the line).
    pub fn catalog(&self) -> Option<usize> {
        self.calls.lines().position(is_catalog_upgrade)
    }

    /// Where the first call starting with `prefix` is.
    pub fn first(&self, prefix: &str) -> Option<usize> {
        self.calls.lines().position(|l| l.starts_with(prefix))
    }

    pub fn has(&self, wanted: &str) -> bool {
        self.calls.lines().any(|l| l == wanted)
    }

    /// The hook phases the dispatcher was called for, in order.
    pub fn phases(&self) -> Vec<String> {
        self.calls
            .lines()
            .filter_map(|l| l.strip_prefix("hooks "))
            .map(|l| l.split(' ').next().unwrap_or_default().to_owned())
            .collect()
    }
}

/// The scratch server.
pub struct Server {
    pub scratch: PathBuf,
    pub root: PathBuf,
    pub etc: PathBuf,
    pub ctl: PathBuf,
    pub stubs: PathBuf,
    pub hold: PathBuf,
    calls: PathBuf,
}

impl Server {
    /// A server with deploy hooks set up (`10-example`), the admission hold
    /// configured, no game running, and `git` building [`A`].
    pub fn with_hooks() -> Self {
        let server = Self::bare();
        server.add_hook("10-example");
        server
    }

    /// A server with no hook directory at all.
    pub fn bare() -> Self {
        static RUN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let scratch = std::env::temp_dir().join(format!(
            "baylee-deploy-hooks-test-{}-{}",
            std::process::id(),
            RUN.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&scratch);
        let root = scratch.join("opt");
        for dir in [
            "src/target/release",
            "src/web/feedback",
            "src/crates/baylee-client",
            "src/scripts/server",
            "bin",
            "state",
        ] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
        }
        for binary in [
            "baylee-gateway",
            "baylee-catalog",
            "run-deploy-hooks",
            "baylee-agent",
            "baylee-engine-server",
            "baylee-deploy",
            "baylee-invite",
            "baylee-reboot",
            "baylee-orders",
        ] {
            std::fs::write(root.join("src/target/release").join(binary), b"").unwrap();
        }
        std::fs::write(
            root.join("src/scripts/server/baylee-deploy-hooks.sudoers"),
            b"",
        )
        .unwrap();
        let etc = scratch.join("etc");
        std::fs::create_dir_all(&etc).unwrap();
        std::fs::set_permissions(&etc, std::fs::Permissions::from_mode(0o755)).unwrap();
        let hold = scratch.join("hold/admission-hold");
        std::fs::write(
            etc.join("gateway.env"),
            format!("BAYLEE_ADMISSION_HOLD={}\n", hold.display()),
        )
        .unwrap();
        std::fs::write(
            etc.join("secrets.env"),
            "DATABASE_URL='postgres://catalog-secret@localhost/test'\n",
        )
        .unwrap();
        let ctl = scratch.join("ctl");
        std::fs::create_dir_all(&ctl).unwrap();
        let stubs = scratch.join("stubs");
        std::fs::create_dir_all(&stubs).unwrap();
        let server = Self {
            calls: scratch.join("calls"),
            scratch,
            root,
            etc,
            ctl,
            stubs,
            hold,
        };
        server.set("rev", A);
        server.write_stubs();
        server
    }

    fn write_stubs(&self) {
        let stubs = &self.stubs;
        let real_git = which("git");
        stub(
            stubs,
            "git",
            &format!(
                r#"{NEXT}
for arg in "$@"; do [ "$arg" = verify-tag ] && exec {real_git} "$@"; done
[ "$1" = -C ] && shift 2
case "$1" in
    rev-parse) next rev "" ;;
    ls-remote) cat "$CTL/tags" 2>/dev/null ;;
    show) cat "$CTL/shown" 2>/dev/null || exit 128 ;;
    show-ref)
        # The tags this checkout has, where a test names them.
        [ -f "$CTL/local-tags" ] && grep -qx -- "${{4#refs/tags/}}" "$CTL/local-tags" && exit 0
        exec {real_git} "$@" ;;
esac
exit 0"#,
                real_git = real_git.display()
            ),
        );
        self.write_catalog_stubs();
        stub(stubs, "cargo", profile_stubs::CARGO);
        profile_stubs::install(stubs, stub);

        stub(
            stubs,
            "sudo",
            r#"[ "$1" = -n ] && { shift; exec "$@"; }
last=${!#}
case "$1" in
    test|sed|grep|tee|chmod) exec "$@" ;;
    install)
        [ "$last" = "$HOLD" ] && : > "$HOLD"
        [ "$2" = -d ] && [ "$last" = "$(dirname "$HOLD")" ] && mkdir -p "$last"
        ;;
    rm) [ "$last" = "$HOLD" ] && rm -f "$HOLD" ;;
esac
exit 0"#,
        );
        stub(stubs, "logger", "exit 0");
        stub(stubs, "flock", "exit 0");
        stub(stubs, "rustup", "exit 0");
        stub(
            stubs,
            "systemctl",
            r#"[ "$1 $2" = "cat baylee-tower" ] && { [ -e "$CTL/tower" ] && exit 0; exit 1; }
[ "$1 $2" = "cat baylee-realm" ] && { [ -e "$CTL/world" ] && exit 0; exit 1; }
[ "$1 $2" = "cat baylee-feedback" ] && { [ -e "$CTL/feedback" ] && exit 0; exit 1; }
exit 0"#,
        );
        self.write_curl_stub();
        // This machine's glibc, as Ubuntu 26.04 says it.
        stub(stubs, "getconf", r#"echo "glibc ${GLIBC:-2.43}""#);
        // The dispatcher: notes what it was called with and in what state
        // the server was, then answers with the phase's next status.
        stub(
            stubs,
            "run-deploy-hooks",
            &format!(
                r#"{NEXT}
held=open; [ -e "$HOLD" ] && held=held
staged=unstaged; [ -d "$BAYLEE_DEPLOY_ROOT/state/staged" ] && staged=staged
echo "hooks $1 $2 ($held, $staged)" >> "$DEPLOY_CALLS"
echo "run-deploy-hooks: $1: neutral"
exit "$(next "code-$1" 0)""#
            ),
        );
    }

    /// `curl`: what the gateway, the Tower and a GitHub release answer.
    fn write_curl_stub(&self) {
        let stubs = &self.stubs;
        stub(
            stubs,
            "curl",
            &format!(
                r#"{NEXT}
url=${{!#}}
case "$url" in
    */tower-health)
        [ -e "$CTL/tower" ] && echo ready
        ;;
    */health)
        mode=$(next admission honours)
        [ "$mode" = down ] && exit 7
        running=$(next running 0)
        locally=$(next local_running "$running")
        waiting=$(next waiting 0)
        admission=''
        if [ "$mode" = honours ]; then
            if [ -e "$HOLD" ]; then admission=',"admission":"held"'; else admission=',"admission":"open"'; fi
        fi
        echo "{{\"games\":{{\"running\":$running,\"local_running\":$locally,\"waiting\":$waiting}}$admission}}"
        ;;
    */info)
        info=$(next info '')
        [ "$info" = down ] && exit 7
        [ -n "$info" ] || info="{{\"commit\":\"$(head -n1 "$CTL/rev")\",\"dirty\":false}}"
        echo "$info"
        ;;
    https://play.baylee.app/*|https://play-staging.home.baylee.app/*)
        cat "$CTL/page" 2>/dev/null || exit 7
        ;;
    https://github.com/AceVik/baylee/releases/download/*)
        # A release's asset: served from `releases/<tag>/<name>` under
        # `ctl`, 404 where the test published none; written where `-o` says
        # and the HTTP status printed, as `-w %{{http_code}}` asks.
        out=''; prev=''
        for arg in "$@"; do [ "$prev" = -o ] && out=$arg; prev=$arg; done
        asset=$CTL/releases/${{url#https://github.com/AceVik/baylee/releases/download/}}
        # `<name>.next`, where a test put one, replaces the asset once it
        # was served: a release republished while it is fetched.
        if [ -f "$asset" ]; then cp "$asset" "$out"; printf 200; else printf 404; fi
        [ -f "$asset.next" ] && mv "$asset.next" "$asset"
        ;;
esac
exit 0"#
            ),
        );
    }

    fn write_catalog_stubs(&self) {
        // Stands in for the importer without contacting a database.
        // Deliberately echo the secret to both streams: deploy must redact both.
        stub(
            &self.root.join("src/target/release"),
            "baylee-catalog",
            &format!(
                r#"{NEXT}
# As the real importer reads `--settings`: in order, the last URL wins,
# a file that is not there is skipped; nothing may follow `upgrade`.
url=''
while [ $# -gt 0 ]; do
    case $1 in
        --settings)
            if [ -r "$2" ]; then
                v=$(sed -n 's/^DATABASE_URL=//p' "$2" | tail -1)
                [ -n "$v" ] && url=$v
            fi
            shift 2 ;;
        upgrade) shift; [ $# -eq 0 ] || exit 2; break ;;
        *) exit 2 ;;
    esac
done
url=${{url#\'}}; url=${{url%\'}}; url=${{url#\"}}; url=${{url%\"}}
[ "$url" = "$(next catalog-url 'postgres://catalog-secret@localhost/test')" ] || exit 3
echo "$url"
echo "$url" >&2
exit "$(next catalog-code 0)""#
            ),
        );
        stub(
            &self.stubs,
            "timeout",
            r#"[ "$1 $2" = '--kill-after=5s 15m' ] || exit 2
shift 2
exec "$@""#,
        );
    }

    /// Adds a hook file under `name` (its content is the dispatcher's
    /// business; here only its name counts).
    pub fn add_hook(&self, name: &str) {
        let dir = self.etc.join("deploy-hooks.d");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(name), "#!/bin/sh\nexit 0\n").unwrap();
        std::fs::set_permissions(dir.join(name), std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// Makes this a server with the Tower authority (`deploy/tower.rs`): its
    /// unit, its root-only documents, the release's Tower binaries, and a
    /// `/health` that answers `ready`.
    pub fn with_tower(&self) {
        std::fs::write(self.ctl.join("tower"), b"").unwrap();
        let documents = self.root.join("tower/etc");
        std::fs::create_dir_all(&documents).unwrap();
        for name in ["service.json", "migrate.json", "grants.json"] {
            std::fs::write(documents.join(name), b"{}").unwrap();
        }
        for binary in ["baylee-tower-service", "baylee-tower-provision"] {
            std::fs::write(self.root.join("src/target/release").join(binary), b"").unwrap();
        }
    }

    /// Sets a `ctl` answer (several lines: one per question, the last kept).
    pub fn set(&self, name: &str, value: &str) {
        std::fs::write(self.ctl.join(name), format!("{value}\n")).unwrap();
    }

    /// The dispatcher's status for `phase`, one per call.
    pub fn hook_codes(&self, phase: &str, codes: &str) {
        self.set(&format!("code-{phase}"), codes);
    }

    pub fn state(&self, name: &str) -> Option<String> {
        std::fs::read_to_string(self.root.join("state").join(name))
            .ok()
            .map(|s| s.trim().to_owned())
    }

    pub fn deployed(&self) -> Option<String> {
        self.state("deployed")
    }

    pub fn staged(&self) -> bool {
        self.root.join("state/staged/rev").exists()
    }

    /// The transaction's `key`, if there is one.
    pub fn txn(&self, key: &str) -> Option<String> {
        self.state("transaction")?
            .lines()
            .find_map(|l| l.strip_prefix(&format!("{key}=")).map(str::to_owned))
    }

    pub fn held(&self) -> bool {
        self.hold.exists()
    }

    /// Runs `baylee-deploy <args>` once.
    pub fn run(&self, args: &[&str]) -> Ran {
        let _ = std::fs::remove_file(&self.calls);
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_baylee-deploy"))
            .args(args)
            .env("BAYLEE_DEPLOY_ROOT", &self.root)
            .env("BAYLEE_DEPLOY_ETC", &self.etc)
            .env(
                "BAYLEE_DEPLOY_HOOKS_BIN",
                self.stubs.join("run-deploy-hooks"),
            )
            .env("BAYLEE_DEPLOY_TRUSTED_UID", rustix_free_euid().to_string())
            .env("BAYLEE_DEPLOY_INFO_TRIES", "2")
            .env(
                "BAYLEE_DEPLOY_TOWER_HEALTH",
                "http://127.0.0.1:9/tower-health",
            )
            .env("CARGO", self.stubs.join("cargo"))
            .env("RUSTC", self.stubs.join("rustc"))
            .env("NPM", self.scratch.join("no-such-npm"))
            .env("TRUNK", self.scratch.join("no-such-trunk"))
            .env("RUSTUP", self.stubs.join("rustup"))
            .env("DEPLOY_CALLS", &self.calls)
            .env("CTL", &self.ctl)
            .env("HOLD", &self.hold)
            .env(
                "PATH",
                format!(
                    "{}:{}",
                    self.stubs.display(),
                    std::env::var("PATH").unwrap_or_default()
                ),
            )
            .output()
            .expect("baylee-deploy runs");
        Ran {
            ok: out.status.success(),
            code: out.status.code(),
            said: String::from_utf8_lossy(&out.stdout).into_owned()
                + &String::from_utf8_lossy(&out.stderr),
            calls: std::fs::read_to_string(&self.calls).unwrap_or_default(),
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.scratch);
    }
}

/// The effective uid: the owner of a file this process makes (this crate
/// links no rustix). Read from `/proc` it was 0 on a Mac, where the checks
/// that a file is "root's" then refused every file the test wrote.
fn rustix_free_euid() -> u32 {
    use std::os::unix::fs::MetadataExt as _;
    let probe = tempfile::NamedTempFile::new().expect("a scratch file");
    probe.as_file().metadata().expect("its owner").uid()
}

/// Where a real program is, before the stand-ins shadow it.
pub fn which(program: &str) -> PathBuf {
    std::env::var_os("PATH")
        .map_or_default(|path| std::env::split_paths(&path).collect::<Vec<_>>())
        .into_iter()
        .map(|dir| dir.join(program))
        .find(|candidate| candidate.is_file())
        .unwrap_or_else(|| PathBuf::from(program))
}
