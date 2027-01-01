//! What the staging machine runs, and how the last push ended.
use super::{hosts::Hosts, push::DEPLOYER, push::Steps};
use anyhow::Result;
use std::time::{SystemTime, UNIX_EPOCH};

/// What became of a push on the machine.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Outcome {
    Desktop(String),
    /// `/info` names the commit, built clean.
    Answers,
    /// It is staged and waits; the deployer's own words.
    Waits(String),
    /// It is deployed, but `/info` does not name it.
    Silent,
    /// It did not get that far: the reason.
    Stopped(String),
}

impl Outcome {
    /// Whether the push did all it could.
    pub(super) fn good(&self) -> bool {
        matches!(self, Self::Answers | Self::Waits(_) | Self::Desktop(_))
    }

    pub(super) fn says(&self, commit: &str) -> String {
        let commit = &commit[..10.min(commit.len())];
        match self {
            Self::Desktop(summary) => format!("{commit} desktop: {summary}"),
            Self::Answers => format!("{commit} runs on the staging machine"),
            Self::Waits(why) => format!(
                "{commit} is on the staging machine and not live yet: {why}. Its timer goes on by itself (`cargo dev staging status`)"
            ),
            Self::Silent => format!(
                "{commit} is installed, but the gateway does not answer with it (on the machine: journalctl -u baylee-gateway)"
            ),
            Self::Stopped(why) => format!("{commit} is not deployed: {why}"),
        }
    }
}

/// The value after `name:` in `baylee-deploy status`.
fn field<'a>(status: &'a str, name: &str) -> &'a str {
    status
        .lines()
        .find_map(|line| line.strip_prefix(name)?.strip_prefix(':'))
        .map_or("", str::trim)
}

/// How things stand after a `stage` of `commit` that did not fail and said
/// `said`.
pub(super) fn outcome(status: &str, commit: &str, said: &[String]) -> Outcome {
    if field(status, "deployed") != commit {
        return Outcome::Waits(last_word(said));
    }
    if field(status, "running") == format!("{commit} clean") {
        Outcome::Answers
    } else {
        Outcome::Silent
    }
}

/// The last thing the deployer said, which is why it stopped or waits.
pub(super) fn last_word(said: &[String]) -> String {
    said.last()
        .map_or("it does not say why", |line| {
            line.trim_start_matches("baylee-deploy: ")
        })
        .to_owned()
}

/// Where a push is noted on the builder.
pub(super) fn note(dir: &str) -> String {
    format!("{dir}/last-push")
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// The note: when, and then what `status` shows.
pub(super) fn record(commit: &str, subject: &str, outcome: &Outcome, steps: &Steps) -> String {
    format!(
        "{}\n{commit} {subject}\n{}\n{}",
        now(),
        outcome.says(commit),
        steps.table()
    )
}

/// A note as `status` prints it, `now` seconds since 1970.
fn shown(note: &str, now: u64) -> String {
    let Some((at, rest)) = note.split_once('\n') else {
        return "last push: none".into();
    };
    let ago = now.saturating_sub(at.trim().parse().unwrap_or(now)) / 60;
    let ago = match ago {
        0..120 => format!("{ago} min"),
        120..2880 => format!("{} h", ago / 60),
        _ => format!("{} days", ago / 1440),
    };
    format!("last push, {ago} ago:\n{}", rest.trim_end())
}

/// `cargo dev staging status`.
pub fn status(hosts: &Hosts) -> Result<i32> {
    let machine = hosts.machine.ask(&[DEPLOYER, "status"])?;
    println!(
        "{}",
        machine.unwrap_or_else(|| format!("the staging machine has no {DEPLOYER} yet"))
    );
    println!();
    let last = hosts.builder.ask(&["cat", &note(&hosts.build_dir)])?;
    println!("{}", shown(&last.unwrap_or_default(), now()));
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const C: &str = "aaaaaaaaaa0123456789aaaaaaaaaa0123456789";

    fn status(deployed: &str, running: &str) -> String {
        format!("deployed: {deployed}\nstaged:   -\nrunning:  {running}\nrelease:  -\n")
    }

    #[test]
    fn a_push_ended_when_its_own_commit_answers_clean() {
        let said = [
            "baylee-deploy: fetched".to_owned(),
            "baylee-deploy: waiting for aaaaaaaaaa: 2 game(s) running here, 0 waiting".to_owned(),
        ];
        let of = |deployed: &str, running: &str| outcome(&status(deployed, running), C, &said);
        assert_eq!(of(C, &format!("{C} clean")), Outcome::Answers);
        for silent in ["-", &format!("{C} dirty"), "bbb clean"] {
            assert_eq!(of(C, silent), Outcome::Silent, "{silent}");
        }
        let waits =
            Outcome::Waits("waiting for aaaaaaaaaa: 2 game(s) running here, 0 waiting".into());
        assert_eq!(of("-", "-"), waits);
        // The version before answers: that is not this push.
        assert_eq!(of("bbb", "bbb clean"), waits);
        assert!(waits.says(C).contains("2 game(s)"));
    }

    #[test]
    fn the_last_push_is_shown_with_its_age() {
        let mut steps = Steps::default();
        let note = record(C, "Fix a card", &Outcome::Answers, &steps);
        let at: u64 = note.lines().next().unwrap().parse().unwrap();
        assert!(shown(&note, at + 300).starts_with(&format!(
            "last push, 5 min ago:\n{C} Fix a card\naaaaaaaaaa runs on"
        )));
        assert!(shown(&note, at + 3 * 3600).starts_with("last push, 3 h ago"));
        assert!(shown(&note, at + 3 * 86400).starts_with("last push, 3 days ago"));
        assert_eq!(shown("", 5), "last push: none");
        steps = Steps::default();
        assert_eq!(steps.table(), "");
    }
}
