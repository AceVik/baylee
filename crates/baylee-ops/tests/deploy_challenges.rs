//! What a run with nothing to deploy does for the Daily and Weekly
//! (`deploy/challenges.rs`, `docs/deploy-hooks.md` §"Challenges across a
//! deploy"): it moves the publisher to the deployed release once that proved
//! itself, and retires the kept agents no published task needs, in a scratch
//! tree with `sudo` and `systemctl` stood in for.

#![cfg(unix)]

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The deployed release, and its short form.
const DEPLOYED: &str = "0123456789abcdef0123456789abcdef01234567";
const DEPLOYED10: &str = "0123456789";

/// A build with its short revision.
fn build(rev10: &str) -> String {
    format!("0.2.4-beta.o1+build.8 ({rev10})")
}

fn script(path: &Path, body: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, format!("#!/usr/bin/env bash\n{body}\n")).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// A stand-in command that logs its arguments to `$CALLS` and runs `body`.
fn stub(dir: &Path, name: &str, body: &str) {
    script(
        &dir.join(name),
        &format!("echo \"{name} $*\" >> \"$CALLS\"\n{body}"),
    );
}

/// A standard-loops engine answering `--metadata` for `build`.
fn engine(path: &Path, build: &str) {
    script(
        path,
        &format!(
            r#"[ "$1" = --metadata ] && echo '{{"schema":1,"protocol":48,"variant":"standard-loops","build":"{build}","features":"{}","rules":"standard-2","cards":"registry@0123456789","ai":"standard-house-3"}}'"#,
            "f".repeat(64)
        ),
    );
}

/// The drop-in as the release thread wrote it, on the build `rev10`.
fn drop_in(rev10: &str, state: &Path) -> String {
    format!(
        "[Service]\nEnvironmentFile=/etc/baylee/challenges.env\nExecStart=\nExecStart=/opt/baylee/challenges/current/challenge stock --live --activities calendar --source-dir /opt/baylee/challenges/current/source --state-dir {}/{rev10} --days 1 --candidates 32\n",
        state.display()
    )
}

struct Server {
    scratch: PathBuf,
    root: PathBuf,
    etc: PathBuf,
    stubs: PathBuf,
}

impl Server {
    fn new(name: &str) -> Self {
        let scratch = std::env::temp_dir().join(format!(
            "baylee-deploy-challenges-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&scratch);
        let (root, etc, stubs) = (
            scratch.join("opt"),
            scratch.join("etc"),
            scratch.join("stubs"),
        );
        for dir in [
            // Where the deploy runs its commands, sudo included.
            root.join("src"),
            root.join("state"),
            root.join("bin"),
            root.join("systemd/baylee-challenges.service.d"),
            root.join("challenges"),
            root.join("challenges-state"),
            etc.clone(),
            stubs.clone(),
        ] {
            std::fs::create_dir_all(dir).unwrap();
        }
        std::fs::write(root.join("state/deployed"), format!("{DEPLOYED}\n")).unwrap();
        engine(
            &root.join("bin/baylee-engine-standard-loops"),
            &build(DEPLOYED10),
        );
        // sudo runs what reads and writes the scratch tree, and as baylee
        // what follows `-u baylee`; it stands in for files root must own.
        stub(
            &stubs,
            "sudo",
            r#"[ "$1" = -u ] && { shift 2; exec "$@"; }
case "$1" in
  find|cat|ln|rm|mv) exec "$@" ;;
  install) case " $* " in *" -o "*) exit 0 ;; *) exec "$@" ;; esac ;;
esac
exit 0"#,
        );
        // Every kept agent is enabled and stopped; the publisher's timer runs.
        stub(
            &stubs,
            "systemctl",
            r#"case "$1 $2" in
  "cat baylee-challenges") exit 0 ;;
  "is-active --quiet") [ "$3" = baylee-challenges.timer ] && exit 0; exit 3 ;;
  "is-enabled --quiet") exit 0 ;;
esac
exit 0"#,
        );
        stub(&stubs, "logger", "exit 0");
        Self {
            scratch,
            root,
            etc,
            stubs,
        }
    }

    fn state(&self) -> PathBuf {
        self.root.join("challenges-state")
    }

    /// The deployed release's publisher, whose generated Daily certifies
    /// for `executor`.
    fn publisher(&self, executor: &str) -> PathBuf {
        let home = self.root.join("challenges").join(DEPLOYED);
        std::fs::create_dir_all(home.join("source")).unwrap();
        script(
            &home.join("challenge"),
            &format!(
                r#"echo "challenge $*" >> "$CALLS"
while [ $# -gt 0 ]; do [ "$1" = --out ] && out=$2; shift; done
mkdir -p "$out" && echo '{{"executor":"{executor}","kind":"daily"}}' > "$out/report.json""#
            ),
        );
        home
    }

    /// The publisher's drop-in, on the build `rev10`.
    fn publishing(&self, rev10: &str) {
        std::fs::write(
            self.root
                .join("systemd/baylee-challenges.service.d/override.conf"),
            drop_in(rev10, &self.state()),
        )
        .unwrap();
    }

    /// A kept agent of `rev10`: kept just now, or with `days`, long ago.
    fn kept(&self, rev10: &str, days: u32) {
        engine(
            &self.root.join(format!(
                "engines/standard-loops-{rev10}/baylee-engine-standard-loops"
            )),
            &build(rev10),
        );
        std::fs::write(
            self.root
                .join(format!("systemd/baylee-agent-retained-{rev10}.service")),
            "[Service]\n",
        )
        .unwrap();
        let env = self.etc.join(format!("agent-retained-{rev10}.env"));
        std::fs::write(&env, format!("BAYLEE_ENGINE_BUILD=\"{}\"\n", build(rev10))).unwrap();
        if days > 0 {
            let status = Command::new("touch")
                .args(["-t", "202001010000"])
                .arg(&env)
                .status()
                .unwrap();
            assert!(status.success());
        }
    }

    /// A Daily of `rev10` published in its publisher's state, until tomorrow.
    fn published(&self, rev10: &str) {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let start = now - now % 86_400;
        let dir = self.state().join(rev10);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join(format!("daily-{start}.json")),
            format!(
                r#"{{"description":{{"period":{{"kind":"daily","starts_at":{start},"ends_at":{}}},"executor":"{}","title":"x"}},"package":[1,2,3]}}"#,
                start + 86_400,
                build(rev10)
            ),
        )
        .unwrap();
    }

    /// `baylee-deploy finish` with nothing staged: what it said and ran.
    fn finish(&self) -> (String, String) {
        let calls = self.scratch.join("calls");
        let _ = std::fs::remove_file(&calls);
        let out = Command::new(env!("CARGO_BIN_EXE_baylee-deploy"))
            .arg("finish")
            .env("BAYLEE_DEPLOY_ROOT", &self.root)
            .env("BAYLEE_DEPLOY_ETC", &self.etc)
            .env("CALLS", &calls)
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
        assert!(out.status.success(), "{out:?}");
        (
            String::from_utf8_lossy(&out.stdout).into_owned(),
            std::fs::read_to_string(calls).unwrap_or_default(),
        )
    }

    fn retired(ran: &str) -> Vec<&str> {
        ran.lines()
            .filter_map(|l| l.strip_prefix("sudo systemctl disable --now baylee-agent-retained-"))
            .collect()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.scratch);
    }
}

/// The deployed release's publisher proves itself and takes over: the
/// drop-in's `--state-dir` (that word only) and `current` move to it, with
/// the timer stopped meanwhile. Of the kept agents only the one that is old
/// enough, not needed and neither the installed nor the publisher's build
/// goes, with its unit, settings and engine.
#[test]
fn the_publisher_moves_to_the_release_and_only_a_needless_kept_agent_goes() {
    let server = Server::new("moves");
    let home = server.publisher(&build(DEPLOYED10));
    server.publishing("aaaaaaaaaa");
    server.kept("aaaaaaaaaa", 3); // the publisher's until now, needed
    server.published("aaaaaaaaaa");
    server.kept("bbbbbbbbbb", 3); // needed by nothing
    server.kept("cccccccccc", 0); // kept just now
    server.kept(DEPLOYED10, 3); // the installed build
    let (said, ran) = server.finish();
    let text = std::fs::read_to_string(
        server
            .root
            .join("systemd/baylee-challenges.service.d/override.conf"),
    )
    .unwrap();
    assert_eq!(text, drop_in(DEPLOYED10, &server.state()), "{said}\n{ran}");
    assert_eq!(
        std::fs::read_link(server.root.join("challenges/current")).unwrap(),
        home
    );
    let stop = ran
        .lines()
        .position(|l| l == "sudo systemctl stop baylee-challenges.timer")
        .expect("the timer stopped");
    let start = ran
        .lines()
        .position(|l| l == "sudo systemctl start baylee-challenges.timer")
        .expect("and started again");
    assert!(stop < start);
    assert!(ran.contains("challenge generate --kind daily"), "{ran}");
    assert_eq!(Server::retired(&ran), ["bbbbbbbbbb"], "{said}\n{ran}");
    assert!(
        !server
            .root
            .join("engines/standard-loops-bbbbbbbbbb")
            .exists()
    );
    assert!(!server.etc.join("agent-retained-bbbbbbbbbb.env").exists());
    assert!(
        !server
            .root
            .join("systemd/baylee-agent-retained-bbbbbbbbbb.service")
            .exists()
    );
    for kept in ["aaaaaaaaaa", "cccccccccc", DEPLOYED10] {
        assert!(
            server
                .root
                .join(format!("engines/standard-loops-{kept}"))
                .exists(),
            "{kept} retired"
        );
    }
    assert!(
        said.contains(&format!("publisher switched to {DEPLOYED10}")),
        "{said}"
    );
    // Every kept agent that is enabled and stopped is started.
    assert!(
        ran.contains("sudo systemctl start baylee-agent-retained-aaaaaaaaaa"),
        "{ran}"
    );
}

/// A publisher whose Daily certifies for another build than the installed
/// engine's stays where it is, and so does its build's kept agent, which is
/// then still the publisher's.
#[test]
fn a_publisher_that_fails_its_proof_stays_and_keeps_its_agent() {
    let server = Server::new("proof");
    server.publisher(&build("ffffffffff"));
    server.publishing("aaaaaaaaaa");
    server.kept("aaaaaaaaaa", 3);
    let (said, ran) = server.finish();
    assert!(said.contains("the publisher stays on its build"), "{said}");
    assert!(said.contains("certifies for"), "{said}");
    assert_eq!(
        std::fs::read_to_string(
            server
                .root
                .join("systemd/baylee-challenges.service.d/override.conf")
        )
        .unwrap(),
        drop_in("aaaaaaaaaa", &server.state())
    );
    assert!(!server.root.join("challenges/current").exists());
    assert!(Server::retired(&ran).is_empty(), "{ran}");
    // Tried again in an hour, not on the next minute's run.
    let (_, again) = server.finish();
    assert!(!again.contains("challenge generate"), "{again}");
}

/// A slot that cannot be read retires nothing, and says so.
#[test]
fn an_unreadable_slot_retires_nothing() {
    let server = Server::new("unreadable");
    server.publisher(&build(DEPLOYED10));
    server.publishing(DEPLOYED10);
    server.kept("bbbbbbbbbb", 3);
    let dir = server.state().join("bbbbbbbbbb");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("weekly-1795392000.json"), "PRIVATE {").unwrap();
    let (said, ran) = server.finish();
    assert!(
        said.contains(
            "no kept build is retired: the slot file weekly-1795392000.json cannot be read"
        ),
        "{said}"
    );
    assert!(!said.contains("PRIVATE"), "{said}");
    assert!(Server::retired(&ran).is_empty(), "{ran}");
    assert!(
        server
            .root
            .join("engines/standard-loops-bbbbbbbbbb")
            .exists()
    );
}
