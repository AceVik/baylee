//! What a person at a terminal asks of the program instead of starting a game:
//! `--help` and `--version`.
//!
//! Only the client itself answers: it knows its own arguments and its own version. The
//! launcher in a package is never replaced (`docs/releasing.md` §"Desktop launcher and
//! recovery") and may be older than the client it starts, so it passes the question to
//! that client ([`crate::launch::ask`]) and says nothing of its own.

use std::ffi::OsString;

/// The exit status of a client that did not start because of an argument it does not
/// know. The launcher hands it on.
pub const REFUSED: u8 = 2;

/// A question a start can be instead of a start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Question {
    /// `--help`, `-h`.
    Help,
    /// `--version`, `-V`.
    Version,
}

impl Question {
    /// The argument that asks it.
    #[must_use]
    pub const fn argument(self) -> &'static str {
        match self {
            Self::Help => "--help",
            Self::Version => "--version",
        }
    }
}

/// The first question among a program's arguments, wherever it stands: whoever asks for
/// help wants no game, whatever else they typed.
#[must_use]
pub fn among(args: &[OsString]) -> Option<Question> {
    args.iter().find_map(|arg| match arg.to_str()? {
        "--help" | "-h" => Some(Question::Help),
        "--version" | "-V" => Some(Question::Version),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(list: &[&str]) -> Option<Question> {
        among(&list.iter().map(OsString::from).collect::<Vec<_>>())
    }

    #[test]
    fn a_question_is_found_wherever_it_stands_and_only_when_exact() {
        for (list, question) in [
            (&["--help"][..], Some(Question::Help)),
            (&["-h"], Some(Question::Help)),
            (&["--version"], Some(Question::Version)),
            (&["-V"], Some(Question::Version)),
            (&["--console", "-V", "--help"], Some(Question::Version)),
            (&[], None),
            (&["-v", "-H", "--helps", "--version=1", "help"], None),
            (&["--resume", "baylee://open"], None),
        ] {
            assert_eq!(asked(list), question, "{list:?}");
        }
    }

    /// The launcher asks the client with the argument the client reads as the question.
    #[test]
    fn a_question_is_passed_on_as_itself() {
        for question in [Question::Help, Question::Version] {
            assert_eq!(asked(&[question.argument()]), Some(question));
        }
    }
}
