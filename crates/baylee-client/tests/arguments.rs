//! The program itself, started with arguments that are no game: it says what it has to
//! say and ends, and nothing of the player's was opened, read or written on the way.
//! Which arguments those are is `src/started/arguments.rs`' own tests.
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// A player's profile of its own: a home and every folder the client could look in,
/// none of which exists yet.
struct Profile(PathBuf);

impl Profile {
    fn new(tag: &str) -> Self {
        let root = std::env::temp_dir().join(format!("baylee-args-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("a folder for the test");
        Self(root)
    }

    /// Runs the client here. There is no display to open a window on, so that a client
    /// that tried would fail by it.
    fn client(&self, args: &[&str]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_baylee-client"));
        command.args(args).env_clear().stdin(Stdio::null());
        for (name, folder) in [
            ("HOME", "home"),
            ("USERPROFILE", "home"),
            ("APPDATA", "home/roaming"),
            ("LOCALAPPDATA", "home/local"),
            ("XDG_CONFIG_HOME", "config"),
            ("XDG_CACHE_HOME", "cache"),
            ("XDG_DATA_HOME", "data"),
            ("XDG_STATE_HOME", "state"),
        ] {
            command.env(name, self.0.join(folder));
        }
        #[cfg(windows)]
        if let Some(root) = std::env::var_os("SystemRoot") {
            command.env("SystemRoot", root);
        }
        command
            .current_dir(&self.0)
            .output()
            .expect("the client ran")
    }

    fn is_untouched(&self) -> bool {
        is_empty(&self.0)
    }
}

impl Drop for Profile {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn is_empty(folder: &Path) -> bool {
    std::fs::read_dir(folder)
        .expect("the folder")
        .next()
        .is_none()
}

fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).expect("text")
}

#[test]
fn a_question_is_answered_and_opens_nothing() {
    let profile = Profile::new("question");
    for args in [&["--help"][..], &["-h"], &["--console", "--help"]] {
        let answer = profile.client(args);
        assert_eq!(answer.status.code(), Some(0), "{args:?}: {answer:?}");
        let words = text(&answer.stdout);
        assert!(words.contains("Usage: baylee-client"), "{words}");
        assert!(words.contains("--version"), "{words}");
        assert_eq!(text(&answer.stderr), "", "{args:?}");
    }
    for args in [&["--version"][..], &["-V"]] {
        let answer = profile.client(args);
        assert_eq!(answer.status.code(), Some(0), "{args:?}: {answer:?}");
        let expected = format!("baylee-client {}", env!("CARGO_PKG_VERSION"));
        let words = text(&answer.stdout);
        assert!(words.starts_with(&expected), "{words}");
        assert_eq!(words.lines().count(), 1, "{words}");
        assert_eq!(text(&answer.stderr), "", "{args:?}");
    }
    assert!(profile.is_untouched());
}

#[test]
fn an_unknown_argument_is_named_on_one_line_and_opens_nothing() {
    let profile = Profile::new("unknown");
    for args in [
        &["--nope"][..],
        &["--console", "--nope"],
        &["--nope", "baylee://open"],
        &["--check-local-engine", "--nope"],
    ] {
        let answer = profile.client(args);
        assert_eq!(answer.status.code(), Some(2), "{args:?}: {answer:?}");
        assert_eq!(text(&answer.stdout), "", "{args:?}");
        let words = text(&answer.stderr);
        assert_eq!(words.lines().count(), 1, "{words}");
        let named = args.iter().find(|arg| **arg != "--console").unwrap();
        assert!(words.contains(named), "{words}");
    }
    assert!(profile.is_untouched());
}
