//! H2 play gate: two nets on the same deals, paired.
//!
//! Reads `games.jsonl` rows of `eval4 --record-out` runs (one per net, any number of chunk files
//! each) and pairs the nets' games by deal index `i`. A game is a win when the outcome is `won`
//! by the focal seat; every other end (loss, draw, abort) counts as a non-win and is reported.
use anyhow::{Context, Result, bail, ensure};
use serde::Serialize;
use serde_json::Value;
use std::{collections::BTreeMap, path::Path};

/// One net's games: deal index to (won, ended normally).
pub type Games = BTreeMap<u64, (bool, bool)>;

/// The paired comparison of a candidate with a reference.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Pairing {
    /// Deals both nets played.
    pub deals: usize,
    /// Deals only one net has (not compared).
    pub unpaired: usize,
    /// Candidate wins over the paired deals.
    pub candidate_wins: usize,
    /// Reference wins over the paired deals.
    pub reference_wins: usize,
    /// Deals the candidate won and the reference did not.
    pub better: usize,
    /// Deals the reference won and the candidate did not.
    pub worse: usize,
    /// Candidate minus reference win rate in points.
    pub points: f64,
    /// `(better - worse) / sqrt(better + worse)`.
    pub z: f64,
    /// Games of the candidate that did not end `won` or `lost` normally, over the paired deals.
    pub candidate_abnormal: usize,
    /// The same for the reference.
    pub reference_abnormal: usize,
}

/// Read the games of every `games.jsonl` in `files`.
///
/// # Errors
/// An unreadable row, or a deal index two rows share.
pub fn read_games(files: &[impl AsRef<Path>]) -> Result<Games> {
    let mut games = Games::new();
    for file in files {
        let text = std::fs::read_to_string(file.as_ref())
            .with_context(|| file.as_ref().display().to_string())?;
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            let row: Value = serde_json::from_str(line)?;
            let index = row["i"].as_u64().context("row without i")?;
            let kind = row["outcome"]["kind"].as_str().unwrap_or("");
            let won = kind == "won" && row["outcome"]["seat"] == row["focal_seat"];
            let normal = matches!(kind, "won" | "lost" | "draw") && row["complete"] != false;
            ensure!(games.insert(index, (won, normal)).is_none(), "deal {index} twice");
        }
    }
    Ok(games)
}

/// Pair `candidate` with `reference`.
#[must_use]
pub fn pair(candidate: &Games, reference: &Games) -> Pairing {
    let mut p = Pairing {
        deals: 0,
        unpaired: 0,
        candidate_wins: 0,
        reference_wins: 0,
        better: 0,
        worse: 0,
        points: 0.0,
        z: 0.0,
        candidate_abnormal: 0,
        reference_abnormal: 0,
    };
    for (index, (won, normal)) in candidate {
        let Some((ref_won, ref_normal)) = reference.get(index) else {
            p.unpaired += 1;
            continue;
        };
        p.deals += 1;
        p.candidate_wins += usize::from(*won);
        p.reference_wins += usize::from(*ref_won);
        p.better += usize::from(*won && !ref_won);
        p.worse += usize::from(*ref_won && !won);
        p.candidate_abnormal += usize::from(!normal);
        p.reference_abnormal += usize::from(!ref_normal);
    }
    p.unpaired += reference.keys().filter(|i| !candidate.contains_key(i)).count();
    if p.deals > 0 {
        p.points = 100.0 * (p.better as f64 - p.worse as f64) / p.deals as f64;
    }
    let discordant = (p.better + p.worse) as f64;
    if discordant > 0.0 {
        p.z = (p.better as f64 - p.worse as f64) / discordant.sqrt();
    }
    p
}

/// Games of every chunk directory below `root` (`root/c*/games.jsonl`).
///
/// # Errors
/// No chunk, or an unreadable one.
pub fn chunk_files(root: &Path) -> Result<Vec<std::path::PathBuf>> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(root).with_context(|| root.display().to_string())? {
        let path = entry?.path().join("games.jsonl");
        if path.is_file() {
            files.push(path);
        }
    }
    if files.is_empty() {
        bail!("no chunk with games.jsonl below {}", root.display());
    }
    files.sort();
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn games(rows: &[(u64, bool, bool)]) -> Games {
        rows.iter().map(|(i, won, normal)| (*i, (*won, *normal))).collect()
    }

    #[test]
    fn pairs_by_deal_and_counts_discordant_deals() {
        let candidate = games(&[(0, true, true), (1, true, true), (2, false, true), (3, true, true), (9, true, true)]);
        let reference = games(&[(0, true, true), (1, false, true), (2, true, true), (3, false, false), (7, false, true)]);
        let p = pair(&candidate, &reference);
        assert_eq!((p.deals, p.unpaired), (4, 2));
        assert_eq!((p.candidate_wins, p.reference_wins), (3, 2));
        assert_eq!((p.better, p.worse), (2, 1));
        assert!((p.points - 25.0).abs() < 1e-12);
        assert!((p.z - 1.0 / 3f64.sqrt()).abs() < 1e-12);
        assert_eq!((p.candidate_abnormal, p.reference_abnormal), (0, 1));
    }

    #[test]
    fn no_discordant_deal_gives_zero() {
        let a = games(&[(0, true, true), (1, false, true)]);
        let p = pair(&a, &a);
        assert_eq!((p.better, p.worse, p.points, p.z), (0, 0, 0.0, 0.0));
    }

    #[test]
    fn a_game_is_won_only_by_the_focal_seat() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("games.jsonl");
        std::fs::write(
            &file,
            concat!(
                "{\"i\":0,\"focal_seat\":0,\"outcome\":{\"kind\":\"won\",\"seat\":0},\"complete\":true}\n",
                "{\"i\":1,\"focal_seat\":0,\"outcome\":{\"kind\":\"won\",\"seat\":1},\"complete\":true}\n",
                "{\"i\":2,\"focal_seat\":1,\"outcome\":{\"kind\":\"aborted\"},\"complete\":false}\n"
            ),
        )
        .unwrap();
        let games = read_games(&[file.clone()]).unwrap();
        assert_eq!(games[&0], (true, true));
        assert_eq!(games[&1], (false, true));
        assert_eq!(games[&2], (false, false));
        assert!(read_games(&[file.clone(), file]).is_err());
    }
}
