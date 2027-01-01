//! A gateway's own log and what went wrong there: `GET /manage/log` and
//! `GET /manage/errors`. A gateway from before the questions answers `404`.

use serde::Deserialize;

/// How grave a line of the log is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    /// Something failed.
    Error,
    /// Look at it.
    Warn,
    /// Said in passing; also a word of a gateway newer than this client.
    #[default]
    #[serde(other)]
    Info,
}

impl Level {
    /// Every level, the least first.
    pub const ALL: [Self; 3] = [Self::Info, Self::Warn, Self::Error];

    /// The question's word for it.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warn => "warn",
            Self::Info => "info",
        }
    }
}

/// `GET /manage/log`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Log {
    /// Ask for lines after this cursor to follow without gaps.
    pub cursor: Option<i64>,
    /// A page of it, the newest first.
    pub lines: Vec<LogLine>,
    /// What to ask for to go on; none at the end.
    pub next: Option<i64>,
    /// Since when every line is there, and not warnings and errors alone.
    pub whole_since: Option<String>,
}

/// A line.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct LogLine {
    /// Exclusive cursor in Unix microseconds.
    pub cursor: i64,
    /// The blotted words before the fields.
    pub message: String,
    /// Blotted fields.
    pub values: std::collections::BTreeMap<String, String>,
    /// When it was written.
    pub at: String,
    /// How grave it is.
    pub level: Level,
    /// Which part of the program said it.
    pub part: String,
    /// What.
    pub said: String,
}

/// The days `GET /manage/errors` counts.
pub const ERROR_DAYS: [u16; 3] = [1, 7, 30];

/// `GET /manage/errors`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Errors {
    /// How many days back it goes.
    pub days: u16,
    /// When the first step began.
    pub from: String,
    /// How long a step is, in seconds.
    pub step_secs: u32,
    /// How many there are.
    pub steps: usize,
    /// What went wrong, the most frequent first.
    pub kinds: Vec<Fault>,
}

/// What a kind of error is one of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FaultKind {
    /// A request the gateway answered with an error of its own.
    Request,
    /// A warning of its log.
    Warn,
    /// An error of its log; also a word of a gateway newer than this client.
    #[default]
    #[serde(other)]
    Error,
}

/// A kind of error, and how often it came.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Fault {
    /// What it is one of.
    pub kind: FaultKind,
    /// The request's method and route, or the part of the program.
    pub place: String,
    /// The status a request was answered with.
    pub status: Option<u16>,
    /// The words that are the same each time, with `…` for each value.
    pub text: String,
    /// How often it came.
    pub times: u64,
    /// When for the first time.
    pub first_at: String,
    /// When last.
    pub last_at: String,
    /// In which builds.
    pub builds: Vec<String>,
    /// How often in each step.
    pub line: Vec<u64>,
}

impl Fault {
    /// It in one line.
    #[must_use]
    pub fn said(&self) -> String {
        said(&self.place, self.status, &self.text)
    }

    /// The words its lines in the log have in common; none where it has none
    /// there.
    #[must_use]
    pub fn sought(&self) -> Option<String> {
        if self.kind == FaultKind::Request {
            return None;
        }
        let words = self.text.split('…').map(str::trim);
        let longest = words.max_by_key(|words| words.chars().count())?;
        let words = if longest.is_empty() {
            &self.place
        } else {
            longest
        };
        Some(words.chars().take(MAX_FIND).collect())
    }
}

/// How long a search of the log may be, in characters.
pub const MAX_FIND: usize = 100;

/// What every part of the gateway's own name begins with.
const OURS: &str = "baylee_";

/// A part of the gateway without the name all of them share.
pub(crate) fn short(part: &str) -> &str {
    let own = part.strip_prefix(OURS);
    own.map_or(part, |own| own.split_once("::").map_or(own, |(_, of)| of))
}

/// A kind of error in one line: a request with what it was answered, anything
/// else behind the part that said it. The value a route takes is as much `…` as
/// any other.
pub(crate) fn said(place: &str, status: Option<u16>, text: &str) -> String {
    let Some(status) = status.map(|status| status.to_string()) else {
        return match short(place) {
            "" => text.to_owned(),
            place => format!("{place}: {text}"),
        };
    };
    let parts = place.split('/').map(|part| {
        if part.starts_with('{') && part.ends_with('}') {
            "…"
        } else {
            part
        }
    });
    let place = parts.collect::<Vec<_>>().join("/");
    [place.as_str(), &status, text]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kind_of_error_leads_to_its_lines() {
        let of = |kind, text: &str| Fault {
            kind,
            place: "baylee_gateway::keep".into(),
            text: text.into(),
            ..Fault::default()
        };
        let sought = |kind, text| of(kind, text).sought();
        assert_eq!(
            sought(FaultKind::Warn, "game … was not resumed").as_deref(),
            Some("was not resumed")
        );
        assert_eq!(
            sought(FaultKind::Error, "…").as_deref(),
            Some("baylee_gateway::keep")
        );
        assert_eq!(sought(FaultKind::Request, "no engine"), None);
        let request = Fault {
            place: "POST /lobby/games".into(),
            status: Some(503),
            ..of(FaultKind::Request, "no engine")
        };
        assert_eq!(request.said(), "POST /lobby/games 503 no engine");
        assert_eq!(
            said("GET /a/{id}/b", Some(500), ""),
            "GET /a/…/b 500",
            "a route's value is one too"
        );
        let line = of(FaultKind::Warn, "game … took … ms");
        assert_eq!(line.said(), "keep: game … took … ms");
    }

    #[test]
    fn a_word_of_a_newer_gateway_does_not_cost_the_answer() {
        let line: LogLine = serde_json::from_str(r#"{"level": "fatal"}"#).expect("read");
        assert_eq!(line.level, Level::Info);
        let fault: Fault = serde_json::from_str(r#"{"kind": "panic"}"#).expect("read");
        assert_eq!(fault.kind, FaultKind::Error);
    }
}
