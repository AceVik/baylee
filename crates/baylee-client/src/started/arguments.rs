//! What the client was started with, as a pure function over the arguments.
//!
//! Until 24.12.2026 an argument the client did not know was passed over and the game
//! started, with the player's own profile: `--help` opened a window. So what is known is
//! written down here in one place, and everything else is refused by name
//! (`docs/client/start.md` §"What the client can be started with").
//!
//! A platform may add an argument of its own, and nobody would see why the game did not
//! start. Those are passed over ([`of_the_platform`]).

use baylee_client::console::CONSOLE_ARG;
use baylee_client::lobby::auto_login::AUTO_LOGIN_ENV_ARG;
use baylee_client::{cosmetic_frames, portraits, social};
use baylee_client_core::resume::RESUME_ARG;
use baylee_update::question::{self, Question};
use baylee_update::{link, relaunch};
use std::ffi::{OsStr, OsString};

/// Alone, makes this process check that the local engine beside it is its own.
pub(super) const CHECK_LOCAL_ENGINE: &str = "--check-local-engine";
/// First, makes this process an agent's seat over MCP.
pub(super) const MCP_SEAT: &str = "--mcp-seat";
/// First, makes this process the development harness's MCP server.
pub(super) const MCP_DEV: &str = "--mcp-dev";

/// What a refused argument is cut to, in characters.
const MOST_NAMED: usize = 80;

/// What `--help` prints.
pub(super) const HELP: &str = "\
Baylee, an unofficial fan-made card game client.

Usage: baylee-client [ARGUMENTS] [LINK]

  LINK                     a baylee:// link from baylee.app
  --console                open a console with the log (Windows)
  --auto-login-env <FILE>  sign in with the account in this .env file
  --staging                play on Baylee's staging servers, where releases are
                           tried; its accounts, decks and settings are its own
  --mcp-seat <PAIRING_ID>  serve a seat to an agent over MCP; opens no window
  -h, --help               print this and exit
  -V, --version            print the version and exit";

/// What a start turns out to be.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Asked {
    /// A game, or one of the client's helpers.
    Start,
    /// A question to answer instead.
    Answer(Question),
    /// An argument the client does not know, as it can be shown.
    Refuse(String),
}

/// Reads a program's arguments, without its own name and without the switch of a
/// staging client, which `started` takes out before (`baylee_update::staging`). One that
/// stands behind a link is left here, and refused.
pub(super) fn read(args: &[OsString]) -> Asked {
    if let Some(question) = question::among(args) {
        return Asked::Answer(question);
    }
    if is_a_helper(args) {
        return Asked::Start;
    }
    let mut rest = args.iter().peekable();
    while let Some(arg) = rest.next() {
        let text = arg.to_str();
        if text == Some(AUTO_LOGIN_ENV_ARG) {
            // Its file, or nothing: the sign-in says so itself.
            rest.next();
        } else if text.is_some_and(of_the_platform) {
            // Cocoa's defaults come in pairs, `-NSName value`.
            if text.is_some_and(is_a_cocoa_default) {
                rest.next_if(|value| !value.as_encoded_bytes().starts_with(b"-"));
            }
        } else if !(text.is_some_and(is_known) || link::among(std::slice::from_ref(arg)).is_some())
        {
            return Asked::Refuse(named(arg));
        }
    }
    Asked::Start
}

/// This executable started again as one of its own helpers, or by an agent. The first
/// argument says which, and what follows it belongs to that helper, which ends by itself
/// and never falls through into the game. A flag that would fall through is not one here.
fn is_a_helper(args: &[OsString]) -> bool {
    match args.first().and_then(|first| first.to_str()) {
        Some(CHECK_LOCAL_ENGINE) => args.len() == 1,
        Some(MCP_DEV) => cfg!(feature = "dev-control"),
        Some(relaunch::FLAG) => args.len() == 2 && relaunch::asked(args).is_some(),
        Some(first) => [
            MCP_SEAT,
            portraits::helper::FLAG,
            cosmetic_frames::FLAG,
            social::PICTURE_FLAG,
            social::VIDEO_FLAG,
        ]
        .contains(&first),
        None => false,
    }
}

/// An argument of the game itself that stands alone.
fn is_known(text: &str) -> bool {
    text == CONSOLE_ARG
        || text == RESUME_ARG
        || text
            .strip_prefix(AUTO_LOGIN_ENV_ARG)
            .is_some_and(|rest| rest.starts_with('='))
}

/// What a system can pass without anybody having typed it:
///
/// - nothing (`""`), or the placeholder itself, where a desktop entry or a registered
///   command has no link to put in: `baylee.desktop` says `%u`, the setup `"%1"`;
/// - `-psn_0_…`, the process number older versions of macOS give an app opened in Finder;
/// - Cocoa's defaults (`-NSDocumentRevisionsDebugMode YES`, `-AppleLanguages (de)`), as
///   Xcode and `open --args` pass them to every app.
fn of_the_platform(text: &str) -> bool {
    matches!(text, "" | "%u" | "%U" | "%1") || text.starts_with("-psn_") || is_a_cocoa_default(text)
}

fn is_a_cocoa_default(text: &str) -> bool {
    text.starts_with("-NS") || text.starts_with("-Apple")
}

/// An argument as one line shows it: quoted, control characters escaped, cut short, and
/// without what follows a `=`, which can be a secret (a pairing link's is).
fn named(arg: &OsStr) -> String {
    let text = arg.to_string_lossy();
    let (name, value) = text
        .split_once('=')
        .map_or((&*text, ""), |(name, _)| (name, "=…"));
    let mut shown: String = name.chars().take(MOST_NAMED).collect();
    if shown.len() < name.len() {
        shown.push('…');
    }
    shown.push_str(value);
    format!("{shown:?}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(list: &[&str]) -> Asked {
        read(&list.iter().map(OsString::from).collect::<Vec<_>>())
    }

    fn refused(name: &str) -> Asked {
        Asked::Refuse(format!("{name:?}"))
    }

    #[test]
    fn nothing_and_every_argument_of_the_game_start_it() {
        for list in [
            &[][..],
            &["--console"],
            &["--resume"],
            &["--console", "--resume"],
            &["--auto-login-env", "/tmp/qa.env"],
            &["--console", "--auto-login-env", "--odd-name.env"],
            &["--auto-login-env=/tmp/qa.env"],
            // The sign-in refuses these itself.
            &["--auto-login-env"],
            &["--auto-login-env="],
        ] {
            assert_eq!(asked(list), Asked::Start, "{list:?}");
        }
    }

    /// The system starts the client with a link (Windows' registered command, the Linux
    /// desktop entry), in whatever case it was written. Whether the client can read the
    /// link is judged later, and never by refusing to start.
    #[test]
    fn a_link_starts_the_game() {
        for link in [
            "baylee://open",
            "baylee://invite/ABCD-EFGH",
            "baylee://gateway/add?origin=https%3A%2F%2Fexample.org",
            "BAYLEE://Open",
            "baylee:nonsense",
        ] {
            assert_eq!(asked(&[link]), Asked::Start, "{link}");
            assert_eq!(asked(&["--console", link]), Asked::Start, "{link}");
        }
    }

    /// Nobody typed these, so nobody could take them back.
    #[test]
    fn what_a_platform_adds_by_itself_does_not_stop_the_game() {
        for list in [
            &[""][..],
            &["%u"],
            &["%U"],
            &["%1"],
            &["-psn_0_1234567"],
            &["-NSDocumentRevisionsDebugMode", "YES"],
            &["-AppleLanguages", "(de)", "-ApplePersistenceIgnoreState"],
            &["-psn_0_1", "baylee://open"],
        ] {
            assert_eq!(asked(list), Asked::Start, "{list:?}");
        }
        // The value of a default is the one after it, and no argument is one.
        assert_eq!(
            asked(&["-NSQuitAlwaysKeepsWindows", "NO", "--nope"]),
            refused("--nope")
        );
        assert_eq!(asked(&["-AppleLocale", "--nope"]), refused("--nope"));
        assert_eq!(asked(&["-AppleLocale", "de", "nope"]), refused("nope"));
    }

    #[test]
    fn a_question_is_answered_whatever_stands_beside_it() {
        use Question::{Help, Version};
        for (list, question) in [
            (&["--help"][..], Help),
            (&["-h"], Help),
            (&["--version"], Version),
            (&["-V"], Version),
            (&["--console", "--help"], Help),
            (&["--nope", "--version"], Version),
            (&["--resume", "-h"], Help),
            (&["--mcp-seat", "--help"], Help),
        ] {
            assert_eq!(asked(list), Asked::Answer(question), "{list:?}");
        }
    }

    #[test]
    fn anything_else_is_refused_by_name() {
        for name in [
            "--nope",
            "-v",
            "-x",
            "--",
            "-",
            "nope",
            "--consoles",
            "--auto-login-environment",
            "--Resume",
            "C:\\picture.png",
            "https://baylee.app",
        ] {
            assert_eq!(asked(&[name]), refused(name), "{name}");
            assert_eq!(asked(&["--console", name]), refused(name), "{name}");
        }
        assert_eq!(asked(&["--one", "--two"]), refused("--one"), "the first");
    }

    /// The helpers are this executable started again. What the client itself passes to
    /// each is built by the code that passes it.
    #[test]
    fn the_clients_own_helpers_start() {
        assert_eq!(asked(&["--check-local-engine"]), Asked::Start);
        assert_eq!(asked(&["--mcp-seat", "seat.1.2"]), Asked::Start);
        assert_eq!(
            asked(&["--mcp-seat"]),
            Asked::Start,
            "it says what is missing"
        );
        let command = portraits::helper::command().expect("this executable");
        let args: Vec<OsString> = command.get_args().map(OsStr::to_owned).collect();
        assert_eq!(args, [portraits::helper::FLAG]);
        assert_eq!(read(&args), Asked::Start);
        assert_eq!(asked(&[cosmetic_frames::FLAG]), Asked::Start);
        for args in [vec![], vec![RESUME_ARG.into()]] {
            assert_eq!(read(&args), Asked::Start, "what \"Restart now\" starts");
            let again = relaunch::Again::direct("/opt/baylee-client".as_ref(), args);
            let helper = [
                relaunch::FLAG.to_string(),
                serde_json::to_string(&again).unwrap(),
            ];
            assert_eq!(
                read(&helper.map(OsString::from)),
                Asked::Start,
                "and the helper that starts it"
            );
        }
    }

    /// A helper's flag that its dispatch would not take fell through into the game.
    #[test]
    fn a_helpers_flag_in_the_wrong_place_is_refused() {
        for list in [
            &["--check-local-engine", "extra"][..],
            &["--console", "--check-local-engine"],
            &["--console", "--mcp-seat", "seat.1.2"],
            &["--resume", "--picture-frames"],
            &["--resume", "--cosmetic-frames"],
            &["--resume", "--chat-picture"],
            &["--resume", "--chat-video"],
            &["--baylee-relaunch"],
            &["--baylee-relaunch", "not json"],
        ] {
            assert!(matches!(asked(list), Asked::Refuse(_)), "{list:?}");
        }
    }

    #[test]
    fn the_development_server_is_known_only_where_it_is_built() {
        let expected = if cfg!(feature = "dev-control") {
            Asked::Start
        } else {
            refused("--mcp-dev")
        };
        assert_eq!(asked(&["--mcp-dev", "28771"]), expected);
    }

    /// One line, whatever was in it, and no secret on it.
    #[test]
    fn a_refused_argument_is_shown_on_one_line_without_its_value() {
        for (arg, shown) in [
            ("--key=hunter2", "\"--key=…\""),
            ("'baylee://pair?h=a&s=secret'", "\"'baylee://pair?h=…\""),
            ("two\nlines\u{1b}[2J", r#""two\nlines\u{1b}[2J""#),
        ] {
            assert_eq!(asked(&[arg]), Asked::Refuse(shown.into()));
        }
        let Asked::Refuse(long) = asked(&["ä".repeat(4000).as_str()]) else {
            panic!("refused");
        };
        assert_eq!(long.chars().count(), MOST_NAMED + 3, "{long}");
    }

    #[cfg(unix)]
    #[test]
    fn an_argument_that_is_no_text_is_refused() {
        use std::os::unix::ffi::OsStrExt as _;
        let arg = OsStr::from_bytes(b"--\xff\n").to_owned();
        assert_eq!(read(&[arg]), refused("--\u{fffd}\n"));
    }

    /// Every argument the help names is one the client takes.
    #[test]
    fn the_help_names_what_is_known() {
        let flags: Vec<&str> = HELP
            .split_whitespace()
            .map(|word| word.trim_end_matches(','))
            .filter(|word| word.starts_with('-'))
            .collect();
        assert_eq!(flags.len(), 8, "{flags:?}");
        for flag in flags {
            assert!(!matches!(started(&[flag]), Asked::Refuse(_)), "{flag}");
        }
    }

    /// As `started` reads them: the switch of a staging client comes out first.
    fn started(list: &[&str]) -> Asked {
        let mut args: Vec<OsString> = list.iter().map(OsString::from).collect();
        baylee_update::staging::take(&mut args);
        read(&args)
    }

    /// A link cannot turn a start into a staging client's: what stands behind it is
    /// refused, and so is the switch in any other spelling.
    #[test]
    fn staging_is_asked_for_before_a_link_and_in_one_spelling() {
        for list in [
            &["--staging"][..],
            &["--staging", "baylee://open"],
            &["--console", "--staging"],
            &["--staging", "--mcp-seat", "seat.1.2"],
            &["--staging", "--resume"],
        ] {
            assert_eq!(started(list), Asked::Start, "{list:?}");
        }
        assert_eq!(
            started(&["baylee://open", "--staging"]),
            refused("--staging")
        );
        for name in ["--Staging", "-staging", "staging", "--stage"] {
            assert_eq!(started(&[name]), refused(name));
        }
        assert_eq!(
            baylee_client_core::deployment::SWITCH,
            baylee_update::staging::FLAG,
            "the launcher, the client and its seat bridge read one switch"
        );
    }
}
