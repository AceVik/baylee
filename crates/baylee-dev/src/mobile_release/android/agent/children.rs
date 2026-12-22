//! The programs the agent starts, and how they end.
use anyhow::{Result, ensure};
use std::{
    env,
    ffi::OsStr,
    path::Path,
    process::{Command, Stdio},
};

/// The two public addresses a release client is built with
/// (`docs/releasing.md` §"Cutting one").
pub(super) const ADDRESSES: [&str; 2] = ["BAYLEE_FEEDBACK_PUBLIC_URL", "BAYLEE_REPORT_PUBLIC_URL"];
/// Where the toolchains are, when not in their usual places.
pub(super) const TOOLCHAINS: [&str; 7] = [
    "ANDROID_AVD_HOME",
    "ANDROID_HOME",
    "ANDROID_NDK_ROOT",
    "ANDROID_USER_HOME",
    "CARGO_HOME",
    "JAVA_HOME",
    "RUSTUP_HOME",
];
/// What the agent itself needs to find the key, and no program it starts.
#[cfg(all(target_os = "macos", feature = "android-agent"))]
pub(super) const KEYSTORE: [&str; 2] = ["BAYLEE_ANDROID_KEYSTORE", "BAYLEE_ANDROID_ALIAS"];
/// Where `gh` keeps its sign-in, when not in its usual place.
pub(super) const SIGN_IN: &str = "GH_CONFIG_DIR";
const SESSION: [&str; 9] = [
    SIGN_IN, "HOME", "LANG", "LC_ALL", "LC_CTYPE", "LOGNAME", "PATH", "TMPDIR", "USER",
];

/// A program that sees nothing else of this process's environment: no token,
/// no password, no SSH agent and no other setting that changes a build.
pub(super) fn child(program: impl AsRef<OsStr>) -> Command {
    let mut command = Command::new(program);
    command.env_clear().envs(env::vars_os().filter(|(key, _)| {
        let allowed = [&ADDRESSES[..], &TOOLCHAINS, &SESSION].concat();
        key.to_str().is_some_and(|key| allowed.contains(&key))
    }));
    command
}

pub(super) fn capture(command: &mut Command) -> Result<String> {
    let out = command.stderr(Stdio::inherit()).output()?;
    ensure!(out.status.success(), "{} failed", name(command));
    Ok(String::from_utf8(out.stdout)?.trim().to_owned())
}

pub(super) fn run(command: &mut Command) -> Result<()> {
    ensure!(command.status()?.success(), "{} failed", name(command));
    Ok(())
}

/// The program and its words up to the first path, without the options.
fn name(command: &Command) -> String {
    let program = Path::new(command.get_program())
        .file_name()
        .unwrap_or_default();
    let mut name = program.to_string_lossy().into_owned();
    for arg in command.get_args().filter_map(OsStr::to_str) {
        if arg.contains('/') {
            break;
        }
        if !arg.starts_with('-') {
            name.push(' ');
            name.push_str(arg);
        }
    }
    name
}

/// Kills everything `root` started and what that started in turn: a killed
/// cargo leaves its compilers running. They stay in `root`'s process group,
/// where launchd and Ctrl-C reach them too, so the group cannot tell them
/// from `root`.
pub(super) fn kill_descendants(root: u32) -> Result<()> {
    let table = capture(child("ps").args(["-axo", "pid=,ppid="]))?;
    let found = descendants(&table, root);
    if !found.is_empty() {
        // One of them is the `ps` that has ended, so the status says nothing.
        child("kill")
            .arg("-KILL")
            .args(found.iter().map(u32::to_string))
            .stderr(Stdio::null())
            .status()?;
    }
    Ok(())
}

fn descendants(table: &str, root: u32) -> Vec<u32> {
    let rows: Vec<(u32, u32)> = table
        .lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace().map(str::parse);
            Some((fields.next()?.ok()?, fields.next()?.ok()?))
        })
        .collect();
    let mut found = vec![root];
    let mut at = 0;
    while let Some(&parent) = found.get(at) {
        for &(pid, of) in &rows {
            if of == parent && !found.contains(&pid) {
                found.push(pid);
            }
        }
        at += 1;
    }
    found.split_off(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read as _;

    /// Cargo gives every test `CARGO_MANIFEST_DIR`, which stands here for
    /// whatever else a shell exports.
    #[test]
    fn a_child_sees_only_the_allowed_environment() {
        assert!(env::var_os("CARGO_MANIFEST_DIR").is_some());
        let seen = capture(&mut child("env")).unwrap();
        assert!(seen.lines().any(|line| line.starts_with("PATH=")));
        assert!(!seen.contains("CARGO_MANIFEST_DIR"));
    }

    #[test]
    fn a_failure_names_the_program_and_its_task() {
        let error = run(child("false").args(["-q", "build", "/a/b", "c"])).unwrap_err();
        assert_eq!(error.to_string(), "false build failed");
    }

    #[test]
    fn the_children_of_children_are_found() {
        let table = "    1     0\n  10     1\n  11    10\n  12    11\n  20     1\n junk\n";
        assert_eq!(descendants(table, 10), [11, 12]);
        assert!(descendants(table, 12).is_empty());
    }

    /// The shell stands for cargo, its `sleep` for a compiler that holds the
    /// pipe open for as long as it lives.
    #[test]
    fn a_grandchild_does_not_survive() {
        let mut root = Command::new("sh")
            .args(["-c", "sh -c 'sleep 60; :'; echo ended"])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let sleeping = || {
            let table = capture(child("ps").args(["-axo", "pid=,ppid="])).unwrap();
            descendants(&table, root.id()).len() == 2
        };
        let start = std::time::Instant::now();
        while !sleeping() {
            assert!(start.elapsed().as_secs() < 30, "no grandchild found");
        }
        kill_descendants(root.id()).unwrap();
        let mut said = String::new();
        let mut out = root.stdout.take().unwrap();
        out.read_to_string(&mut said).unwrap();
        assert_eq!(said, "ended\n");
        assert!(root.wait().unwrap().success(), "the root itself is spared");
    }
}
