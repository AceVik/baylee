//! A Windows that a test plays: a list of rules, networks, and somebody who answers its
//! questions. It does what the words for `netsh` say, so wrong words make wrong rules.

use crate::{CANCELLED, Ran, System};
use std::collections::VecDeque;
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// What becomes of one question of Windows'.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// Yes, and it is done.
    Yes,
    /// No, or the question was closed: Windows says the same to both.
    No,
    /// Yes, but `netsh` is not started, for another reason.
    NeverStarts,
    /// Yes, but `netsh` says that it failed.
    Fails,
    /// Yes, but `netsh` does not come to an end.
    Hangs,
    /// Yes, and `netsh` says that it is done, but nothing changed.
    ChangesNothing,
}

/// The address of the network this Windows is on.
pub const HOME: Ipv4Addr = Ipv4Addr::new(192, 168, 1, 20);

/// The played Windows. Its copies are one.
#[derive(Clone, Debug)]
pub struct Windows(Arc<Mutex<State>>);

/// All of it, for a test to change.
#[derive(Debug)]
pub struct State {
    /// The rules, or `None`: it does not show them.
    pub rules: Option<Vec<String>>,
    /// Whether it lets nobody in.
    pub shut: bool,
    /// Its networks, and which are private.
    pub networks: Option<Vec<(Ipv4Addr, bool)>>,
    /// The answers to its next questions. Without one it is a no.
    pub answers: VecDeque<Answer>,
    /// What it was asked to do.
    pub asked: Vec<String>,
}

impl Windows {
    /// One with other people's rules and none of ours, on one private network.
    #[must_use]
    pub fn new(answers: impl IntoIterator<Item = Answer>) -> Self {
        let other = "v2.32|Action=Allow|Active=TRUE|Dir=In|Protocol=17|LPort=5353|Name=mDNS|";
        Self(Arc::new(Mutex::new(State {
            rules: Some(vec![other.to_owned()]),
            shut: false,
            networks: Some(vec![(HOME, true)]),
            answers: answers.into_iter().collect(),
            asked: Vec::new(),
        })))
    }

    /// Everything about it. Not to be held across a question.
    pub fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// How many questions it asked.
    #[must_use]
    pub fn questions(&self) -> usize {
        self.state().asked.len()
    }

    /// Its own question about a program that listens was closed: it makes a rule
    /// against that program for each of the two protocols.
    pub fn own_question_closed(&self, program: &Path) {
        let program = program.display().to_string().to_lowercase();
        let rule = |protocol| {
            format!(
                "v2.32|Action=Block|Active=TRUE|Dir=In|Protocol={protocol}|Profile=Private|\
                 App={program}|Name=baylee-party.exe|Desc=baylee-party.exe|Defer=User|"
            )
        };
        let mut state = self.state();
        let rules = state.rules.get_or_insert_default();
        rules.extend([rule(6), rule(17)]);
    }
}

/// Where the party's program is in a test: a whole path on every system.
#[must_use]
pub fn program() -> PathBuf {
    std::env::temp_dir().join("Mira").join("baylee-party.exe")
}

impl System for Windows {
    fn rules(&self) -> Option<Vec<String>> {
        self.state().rules.clone()
    }

    fn shut(&self) -> bool {
        self.state().shut
    }

    fn networks(&self) -> Option<Vec<(Ipv4Addr, bool)>> {
        self.state().networks.clone()
    }

    fn netsh(&self, words: &str) -> Ran {
        let mut state = self.state();
        state.asked.push(words.to_owned());
        match state.answers.pop_front() {
            Some(Answer::Yes) => match changed(state.rules.get_or_insert_default(), words) {
                Some(()) => Ran::Ended(0),
                None => Ran::Ended(1),
            },
            Some(Answer::No) | None => Ran::Never(CANCELLED),
            // Access denied.
            Some(Answer::NeverStarts) => Ran::Never(5),
            Some(Answer::Fails) => Ran::Ended(1),
            Some(Answer::Hangs) => Ran::Late,
            Some(Answer::ChangesNothing) => Ran::Ended(0),
        }
    }
}

/// Does what the words say, or says `None` like `netsh` does with its code: words it
/// does not know, or no rule to delete.
fn changed(rules: &mut Vec<String>, words: &str) -> Option<()> {
    let words = words.strip_prefix("advfirewall firewall ")?;
    if let Some(words) = words.strip_prefix("add rule ") {
        rules.push(added(&pairs(words)?)?);
        return Some(());
    }
    let words = pairs(words.strip_prefix("delete rule ")?)?;
    let mut name = None;
    let mut program = None;
    for (word, value) in words {
        match word.as_str() {
            "name" => name = Some(format!("|Name={value}|")),
            "program" => program = Some(format!("|App={}|", value.to_lowercase())),
            "dir" if value == "in" => {}
            _ => return None,
        }
    }
    let name = name?;
    let named = |rule: &String| name == "|Name=all|" || rule.contains(&name);
    let of = |rule: &String| program.as_ref().is_none_or(|one| rule.contains(one));
    let before = rules.len();
    rules.retain(|rule| !(named(rule) && of(rule)));
    (rules.len() < before).then_some(())
}

/// A new rule as Windows keeps it.
fn added(words: &[(String, String)]) -> Option<String> {
    let field = |(word, value): &(String, String)| {
        Some(match (word.as_str(), value.as_str()) {
            ("name", name) => format!("Name={name}|"),
            ("dir", "in") => "Dir=In|".to_owned(),
            ("action", "allow") => "Action=Allow|".to_owned(),
            ("action", "block") => "Action=Block|".to_owned(),
            ("protocol", "TCP") => "Protocol=6|".to_owned(),
            ("localport", port) => format!("LPort={port}|"),
            ("remoteip", "localsubnet") => "RA4=LocalSubnet|RA6=LocalSubnet|".to_owned(),
            ("profile", "private") => "Profile=Private|".to_owned(),
            _ => return None,
        })
    };
    let fields: String = words.iter().map(field).collect::<Option<_>>()?;
    Some(format!("v2.32|Active=TRUE|{fields}"))
}

/// `word=value` one behind the other, a value with spaces in quotes.
fn pairs(mut words: &str) -> Option<Vec<(String, String)>> {
    let mut all = Vec::new();
    while !words.is_empty() {
        let (word, rest) = words.split_once('=')?;
        let (value, rest) = match rest.strip_prefix('"') {
            Some(rest) => rest.split_once('"')?,
            None => rest.split_at(rest.find(' ').unwrap_or(rest.len())),
        };
        all.push((word.to_owned(), value.to_owned()));
        words = rest.trim_start();
    }
    Some(all)
}
