//! Which agent CLIs this machine has, for the chair's sheet to offer
//! (`docs/llm-seat.md` §"A language model at your table"): where each
//! tool's program is, whether the seat bridge would find it itself, and what
//! version it says it is.
//!
//! Pure: the environment and the test "may this user run this file" are
//! handed in, so every rule here is decided without touching a disk. The
//! client's shell (`seatbin`) asks the real ones on a thread of its own.
//!
//! The bridge runs a tool by the first of its name on its `PATH`, in the
//! absolute entries only (`baylee-seat`'s `cli::launch::program`), or by the
//! whole path a profile names in `command`. A program started from a dock
//! or a launcher does not inherit a shell's `PATH`, which is where most of
//! these tools install themselves, so a tool that is there but not on
//! `PATH` is looked for in the directories their installers use, and a
//! profile made for one found that way names its whole path.

use super::CliTool;
use crate::userdirs::Os;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// One tool's program on this machine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// The whole path of the program.
    pub program: PathBuf,
    /// Whether it is the first of its name on `PATH`: what the bridge runs
    /// for a profile that names no `command`.
    pub on_path: bool,
}

impl Found {
    /// What a new profile for this tool names as its `command`: nothing
    /// where the bridge finds the program itself, else its whole path.
    #[must_use]
    pub fn command(&self) -> Option<String> {
        (!self.on_path).then(|| self.program.display().to_string())
    }
}

/// The file name of `tool`'s program in a directory, with the suffix this
/// system gives a program (`.exe` on Windows, as the bridge looks for it).
#[must_use]
pub fn file_name(tool: CliTool, exe_suffix: &str) -> String {
    format!("{}{exe_suffix}", tool.name())
}

/// The directories these tools' installers put a program in, in the order
/// they are looked through after `PATH`: the user's own first, then the
/// machine's. Only directories under a home that `env` names, and whole
/// paths.
#[must_use]
pub fn install_dirs(os: Os, env: &dyn Fn(&str) -> Option<OsString>) -> Vec<PathBuf> {
    let set = |name: &str| env(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let mut dirs = Vec::new();
    match os {
        Os::Windows => {
            if let Some(home) = set("USERPROFILE") {
                dirs.push(home.join(".local").join("bin"));
                dirs.push(home.join(".opencode").join("bin"));
                dirs.push(home.join(".bun").join("bin"));
                dirs.push(home.join(".cargo").join("bin"));
            }
            if let Some(roaming) = set("APPDATA") {
                dirs.push(roaming.join("npm"));
            }
            if let Some(local) = set("LOCALAPPDATA") {
                dirs.push(local.join("Programs").join("opencode"));
            }
        }
        Os::Android => {}
        Os::Apple | Os::Other => {
            if let Some(home) = set("HOME") {
                // Claude Code's own installer, and most others'.
                dirs.push(home.join(".local").join("bin"));
                dirs.push(home.join("bin"));
                dirs.push(home.join(".claude").join("local"));
                dirs.push(home.join(".opencode").join("bin"));
                dirs.push(home.join(".bun").join("bin"));
                dirs.push(home.join(".npm-global").join("bin"));
                dirs.push(home.join(".volta").join("bin"));
                dirs.push(home.join(".cargo").join("bin"));
            }
            if os == Os::Apple {
                dirs.push(PathBuf::from("/opt/homebrew/bin"));
            } else {
                dirs.push(PathBuf::from("/home/linuxbrew/.linuxbrew/bin"));
                dirs.push(PathBuf::from("/snap/bin"));
            }
            dirs.push(PathBuf::from("/usr/local/bin"));
        }
    }
    dirs.retain(|dir| dir.is_absolute());
    dirs
}

/// Where `tool`'s program is: the first of its name on `PATH` (in `path`'s
/// absolute entries only, as the bridge reads it), else the first in
/// [`install_dirs`]. `runnable` says whether this user may run a file.
#[must_use]
pub fn locate(
    tool: CliTool,
    exe_suffix: &str,
    path: &[PathBuf],
    install: &[PathBuf],
    runnable: &dyn Fn(&Path) -> bool,
) -> Option<Found> {
    let name = file_name(tool, exe_suffix);
    let first = |dirs: &[PathBuf]| {
        dirs.iter()
            .filter(|dir| dir.is_absolute())
            .map(|dir| dir.join(&name))
            .find(|candidate| runnable(candidate))
    };
    if let Some(program) = first(path) {
        return Some(Found {
            program,
            on_path: true,
        });
    }
    first(install).map(|program| Found {
        program,
        on_path: false,
    })
}

/// The version in what a tool printed for `--version`: the first word that
/// reads as one (`2.1.34 (Claude Code)`, `codex-cli 0.46.0`, `v1.5.18`),
/// without a leading `v`. `None` where it printed none, and for anything
/// longer than a version is: what is drawn beside the tool's name is never
/// a page of a program's output.
#[must_use]
pub fn parse_version(stdout: &str) -> Option<String> {
    stdout
        .lines()
        .take(4)
        .flat_map(str::split_whitespace)
        .map(|word| {
            word.trim_matches(|c: char| !c.is_ascii_alphanumeric())
                .trim_start_matches(['v', 'V'])
        })
        .find(|word| {
            word.len() <= 24
                && word.starts_with(|c: char| c.is_ascii_digit())
                && word.contains('.')
                && word
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+'))
        })
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env_of<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
        move |name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| OsString::from(value))
        }
    }

    /// The bridge's own rule first: the first runnable program of the
    /// tool's name on `PATH`, relative entries skipped, is what plays, and a
    /// profile for it names no `command`.
    #[test]
    fn a_tool_on_path_is_found_there_and_needs_no_command() {
        let path = [
            PathBuf::from("bin"),
            PathBuf::from("/usr/bin"),
            PathBuf::from("/opt/tools"),
        ];
        let install = [PathBuf::from("/home/u/.local/bin")];
        let there = |p: &Path| p == Path::new("/opt/tools/claude") || p == Path::new("bin/claude");
        let found = locate(CliTool::Claude, "", &path, &install, &there).unwrap();
        assert_eq!(found.program, PathBuf::from("/opt/tools/claude"));
        assert!(found.on_path);
        assert_eq!(found.command(), None);
    }

    /// A client started from a dock has no shell `PATH`: the tool is found
    /// where its installer put it, and the profile names that whole path,
    /// which is what the bridge then runs.
    #[test]
    fn a_tool_off_path_is_found_in_an_install_directory_and_named_whole() {
        let env = env_of(&[("HOME", "/Users/u")]);
        let install = install_dirs(Os::Apple, &env);
        assert!(install.contains(&PathBuf::from("/Users/u/.local/bin")));
        assert!(install.contains(&PathBuf::from("/opt/homebrew/bin")));
        let there = |p: &Path| p == Path::new("/opt/homebrew/bin/codex");
        let path = [PathBuf::from("/usr/bin"), PathBuf::from("/bin")];
        let found = locate(CliTool::Codex, "", &path, &install, &there).unwrap();
        assert!(!found.on_path);
        assert_eq!(found.command().as_deref(), Some("/opt/homebrew/bin/codex"));
    }

    /// `PATH` wins over an install directory holding another copy: the
    /// profile without a `command` plays that one.
    #[test]
    fn path_wins_over_an_install_directory() {
        let path = [PathBuf::from("/usr/local/bin")];
        let install = [PathBuf::from("/home/u/.opencode/bin")];
        let found = locate(CliTool::Opencode, "", &path, &install, &|_| true).unwrap();
        assert_eq!(found.program, PathBuf::from("/usr/local/bin/opencode"));
        assert!(found.on_path);
    }

    /// A tool that is nowhere is not offered, and a file this user may not
    /// run is not a program.
    #[test]
    fn a_tool_that_is_nowhere_or_not_runnable_is_not_found() {
        let path = [PathBuf::from("/usr/bin")];
        let install = [PathBuf::from("/home/u/.local/bin")];
        assert_eq!(
            locate(CliTool::Junie, "", &path, &install, &|_| false),
            None
        );
    }

    /// Windows names its programs with a suffix, as the bridge looks for
    /// them, and keeps its user's tools under the profile and `%APPDATA%`.
    #[test]
    fn windows_looks_for_the_suffixed_name_under_the_profile() {
        let env = env_of(&[
            ("USERPROFILE", r"C:\Users\u"),
            ("APPDATA", r"C:\Users\u\AppData\Roaming"),
        ]);
        assert_eq!(file_name(CliTool::Agy, ".exe"), "agy.exe");
        let install = install_dirs(Os::Windows, &env);
        // Whole paths only, as this system reads them: on a unix host a
        // drive path is not absolute and is dropped, on Windows it stays.
        assert!(install.iter().all(|dir| dir.is_absolute()));
        if cfg!(windows) {
            assert!(install.contains(&PathBuf::from(r"C:\Users\u\AppData\Roaming\npm")));
        }
    }

    /// No home, no user directories: only the machine's own are looked in.
    #[test]
    fn without_a_home_only_the_machines_directories_are_searched() {
        let install = install_dirs(Os::Other, &|_| None);
        assert!(install.contains(&PathBuf::from("/usr/local/bin")));
        assert!(install.iter().all(|dir| !dir.starts_with("/home/u")));
        assert!(install_dirs(Os::Android, &|_| None).is_empty());
    }

    #[test]
    fn a_version_is_read_from_what_each_tool_prints() {
        assert_eq!(
            parse_version("2.1.34 (Claude Code)\n").as_deref(),
            Some("2.1.34")
        );
        assert_eq!(parse_version("codex-cli 0.46.0").as_deref(), Some("0.46.0"));
        assert_eq!(parse_version("v1.5.18\n").as_deref(), Some("1.5.18"));
        assert_eq!(
            parse_version("opencode version: 0.15.8-beta+3").as_deref(),
            Some("0.15.8-beta+3")
        );
        assert_eq!(
            parse_version("Junie 26.10.27,").as_deref(),
            Some("26.10.27")
        );
    }

    /// Output that names no version draws none: never an error page, a
    /// number without a dot, or a word of any length.
    #[test]
    fn output_without_a_version_gives_none() {
        assert_eq!(parse_version(""), None);
        assert_eq!(parse_version("error: unknown option --version"), None);
        assert_eq!(parse_version("build 20261204"), None);
        assert_eq!(
            parse_version("1.2.3.4.5.6.7.8.9.10.11.12.13.14.15.16"),
            None
        );
        // Only the first lines are a version line.
        assert_eq!(parse_version("a\nb\nc\nd\n9.9.9"), None);
    }
}
