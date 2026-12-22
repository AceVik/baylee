//! Read-only deck history. Only counts from the selected version leave this module.

use std::collections::VecDeque;
use std::fs::File;
use std::io::{BufRead, BufReader, ErrorKind};
use std::path::Path;

use anyhow::{Context as _, Result, bail, ensure};
use baylee_account::ranked::Format;
use baylee_seat::deckbuild::{check::Rows, file, history};
use serde::Serialize;

const WINDOW: usize = 20;

#[derive(Debug, Default, Serialize, serde::Deserialize)]
pub(super) struct Feedback {
    version: Option<u32>,
    games: usize,
    wins: usize,
    draws: usize,
    losses: usize,
    known_turns: usize,
    losses_by_turn_six: usize,
}

impl Feedback {
    /// A reason to try a cheap answer in simulation. The result alone cannot
    /// establish whether the deck, the pilot or the matchup caused a loss.
    pub(super) fn early_pressure(&self) -> bool {
        self.known_turns >= 5 && self.losses_by_turn_six > self.games / 2
    }
}

pub(super) fn load(shelf: &Path, format: Format) -> Result<(Rows, Feedback)> {
    let mut versions = history::versions(shelf, format);
    let version = versions.pop().context("no recorded deck for this format")?;
    ensure!(
        version.number > 0 && versions.last().is_none_or(|v| v.number != version.number),
        "invalid or ambiguous deck version"
    );
    let record = version
        .read_record()
        .map_err(|_| anyhow::anyhow!("invalid deck record"))?;
    let rows =
        file::load(&version.deck, format).map_err(|_| anyhow::anyhow!("invalid deck file"))?;
    ensure!(
        record.version == version.number
            && record.format == format.as_str()
            && record.made.replace(['-', ':'], "") == version.stamp
            && record.name == rows.name,
        "the deck and its version record disagree"
    );
    let games = history::format_dir(shelf, format).join(history::GAMES);
    Ok((rows, feedback(&games, version.number)?))
}

fn feedback(path: &Path, version: u32) -> Result<Feedback> {
    let mut summary = Feedback {
        version: Some(version),
        ..Feedback::default()
    };
    let log = match File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(summary),
        Err(e) => return Err(e).context("opening deck chronicle"),
    };
    // history::games skips unreadable lines. Here an incomplete window must
    // fail instead of silently shifting the sample towards older results.
    let mut recent = VecDeque::with_capacity(WINDOW);
    for (i, line) in BufReader::new(log).lines().enumerate() {
        let line = line.context("reading deck chronicle")?;
        let game: history::Game = serde_json::from_str(&line)
            .map_err(|_| anyhow::anyhow!("invalid deck chronicle line {}", i + 1))?;
        let won = match game.result.as_str() {
            "won" => Some(true),
            "lost" => Some(false),
            "draw" => None,
            "unrated" => continue,
            _ => bail!("unknown result in deck chronicle line {}", i + 1),
        };
        if game.version != version {
            continue;
        }
        if recent.len() == WINDOW {
            recent.pop_front();
        }
        recent.push_back((won, game.turns));
    }
    summary.games = recent.len();
    for (won, turns) in recent {
        summary.known_turns += usize::from(turns.is_some_and(|t| t > 0));
        match won {
            Some(true) => summary.wins += 1,
            Some(false) => {
                summary.losses += 1;
                summary.losses_by_turn_six += usize::from(matches!(turns, Some(1..=6)));
            }
            None => summary.draws += 1,
        }
    }
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FORMAT: Format = Format::Standard;

    fn save(dir: &Path, name: &str) -> history::Version {
        let mut record = history::Record {
            made: "2026-12-22T10:00:00Z".into(),
            name: name.into(),
            ..history::Record::default()
        };
        let text =
            format!("# baylee deck export v1\n# name: {name}\n# format: standard\n60 Forest\n");
        history::save(dir, FORMAT, &text, &mut record).unwrap()
    }

    fn play(dir: &Path, version: u32, result: &str, turns: Option<u32>) {
        let game = history::Game {
            at: "2026-12-22T10:30:00Z".into(),
            version,
            result: result.into(),
            turns,
            opponent: Some("private label".into()),
            note: Some("private note".into()),
            ..history::Game::default()
        };
        history::record_game(dir, FORMAT, &game).unwrap();
    }

    #[test]
    fn filters_before_limiting_and_only_reports_counts() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path();
        save(path, "First");
        save(path, "Second");
        assert_eq!(load(path, FORMAT).unwrap().1.games, 0);
        play(path, 2, "won", Some(5));
        for _ in 0..19 {
            play(path, 2, "lost", Some(6));
            play(path, 1, "won", Some(2));
            play(path, 2, "unrated", None);
        }
        play(path, 2, "draw", None);
        let (rows, report) = load(path, FORMAT).unwrap();
        assert_eq!(rows.name, "Second");
        assert!(report.early_pressure());
        assert_eq!(
            serde_json::to_value(report).unwrap(),
            serde_json::json!({
                "version": 2, "games": 20, "wins": 0, "draws": 1, "losses": 19,
                "known_turns": 19, "losses_by_turn_six": 19
            })
        );
    }

    #[test]
    fn early_pressure_needs_evidence_and_a_strict_majority() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path();
        save(path, "Test");
        for _ in 0..3 {
            play(path, 1, "lost", Some(6));
        }
        play(path, 1, "won", Some(3));
        assert!(!load(path, FORMAT).unwrap().1.early_pressure());
        play(path, 1, "lost", Some(7));
        assert!(load(path, FORMAT).unwrap().1.early_pressure());
        play(path, 1, "lost", None);
        assert!(!load(path, FORMAT).unwrap().1.early_pressure());
    }

    #[test]
    fn rejects_bad_records_and_malformed_games_without_echoing_them() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path();
        let first = save(path, "First");
        let second = save(path, "Second");
        let original = std::fs::read(&second.record).unwrap();
        std::fs::copy(first.record, &second.record).unwrap();
        assert!(load(path, FORMAT).is_err());
        std::fs::write(second.record, original).unwrap();
        play(path, 2, "unknown", Some(1));
        assert!(load(path, FORMAT).is_err());
        let games = history::format_dir(path, FORMAT).join(history::GAMES);
        std::fs::write(games, "{\"version\":\"private label\"}").unwrap();
        let error = load(path, FORMAT).unwrap_err();
        assert!(!format!("{error:#}").contains("private"));
    }
}
