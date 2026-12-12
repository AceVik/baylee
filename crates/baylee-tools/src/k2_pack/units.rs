//! The round's blocks, their deals and the order the packs take them in.

use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead as _, BufReader};
use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result, bail, ensure};
use serde::Deserialize;
use serde_json::Value;

use super::split::sha256_hex;

/// One filed block of `k2-collect`.
#[derive(Clone, Debug)]
pub struct Block {
    pub id: String,
    pub format: String,
    pub opponent: String,
    pub mode: String,
    pub seats: u64,
    /// `records/` of the block: `games.jsonl`, `run.json`, `worker-*.json`, `records/*.gz`.
    pub run: PathBuf,
}

/// The fields of a `games.jsonl` row this program reads.
#[derive(Deserialize)]
struct Row {
    seed: Option<u64>,
    len: u64,
    #[serde(default)]
    capped: bool,
    #[serde(default = "yes")]
    complete: bool,
    outcome: Value,
}

fn yes() -> bool {
    true
}

/// A deal of one block: its games (both focal seats) as lines of `games.jsonl`.
#[derive(Clone, Debug)]
pub struct Unit {
    pub block: usize,
    pub seed: u64,
    /// `(byte offset, length)` of each game's line.
    pub lines: Vec<(u64, u64)>,
    /// Sum of the games' record lengths: the size proxy.
    pub record_bytes: u64,
}

/// What was left out before conversion, by reason.
#[derive(Debug, Default, Clone)]
pub struct Skipped(pub BTreeMap<String, u64>);

/// The block folders below `records` that are done (`manifest.json` there).
///
/// # Errors
/// An unreadable folder or manifest.
pub fn blocks(records: &Path, only: &[String]) -> Result<Vec<Block>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(records).with_context(|| records.display().to_string())? {
        let dir = entry?.path();
        let manifest = dir.join("manifest.json");
        if !manifest.is_file() {
            continue;
        }
        let m: Value = serde_json::from_slice(&fs::read(&manifest)?)
            .with_context(|| manifest.display().to_string())?;
        let b = &m["block"];
        let text = |key: &str| -> Result<String> {
            Ok(b[key]
                .as_str()
                .with_context(|| format!("{}: block.{key}", manifest.display()))?
                .to_owned())
        };
        let block = Block {
            id: text("id")?,
            format: text("format")?,
            opponent: text("opponent")?,
            mode: text("mode")?,
            seats: b["seats"].as_u64().context("block.seats")?,
            run: dir.join("records"),
        };
        ensure!(
            dir.file_name().is_some_and(|n| n == block.id.as_str()),
            "{}: block id {} differs from its folder",
            dir.display(),
            block.id
        );
        ensure!(
            block.run.join("games.jsonl").is_file() && block.run.join("records").is_dir(),
            "{}: records are missing (pull the block again)",
            block.id
        );
        if only.is_empty() || only.contains(&block.id) {
            found.push(block);
        }
    }
    found.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(found)
}

/// The deals of every block with their games; games that cannot carry a
/// value target (answer cap, unfinished) are counted and left out.
///
/// # Errors
/// An unreadable `games.jsonl`.
pub fn units(blocks: &[Block]) -> Result<(Vec<Unit>, Skipped)> {
    let mut all = Vec::new();
    let mut skipped = Skipped::default();
    for (number, block) in blocks.iter().enumerate() {
        let path = block.run.join("games.jsonl");
        let mut reader = BufReader::new(fs::File::open(&path)?);
        let mut deals: BTreeMap<u64, Unit> = BTreeMap::new();
        let (mut offset, mut line) = (0_u64, String::new());
        loop {
            line.clear();
            let n = reader.read_line(&mut line)? as u64;
            if n == 0 {
                break;
            }
            let start = offset;
            offset += n;
            if line.trim().is_empty() {
                continue;
            }
            let row: Row = serde_json::from_str(&line)
                .with_context(|| format!("{}: line at byte {start}", path.display()))?;
            let kind = row.outcome["kind"].as_str().unwrap_or("none");
            let reason = if row.capped || kind == "answer_cap" {
                Some("answer_cap")
            } else if !row.complete {
                Some("incomplete")
            } else if kind == "strict_abort" {
                Some("strict_abort")
            } else if !matches!(kind, "won" | "draw" | "team_won") {
                Some("other_outcome")
            } else {
                None
            };
            if let Some(reason) = reason {
                *skipped
                    .0
                    .entry(format!("{}:{reason}", block.format))
                    .or_insert(0) += 1;
                continue;
            }
            let seed = row
                .seed
                .with_context(|| format!("{}: a game without a deal seed", block.id))?;
            let unit = deals.entry(seed).or_insert_with(|| Unit {
                block: number,
                seed,
                lines: Vec::new(),
                record_bytes: 0,
            });
            unit.lines.push((start, n));
            unit.record_bytes += row.len;
        }
        all.extend(deals.into_values());
    }
    Ok((all, skipped))
}

/// The units in the order the packs take them: a hash of the deal, so every
/// pack is a mixture of the round (formats, opponents, modes) and a rerun
/// gets the same packs.
#[must_use]
pub fn shuffled(mut units: Vec<Unit>, blocks: &[Block], order_seed: u64) -> Vec<Unit> {
    units.sort_by_cached_key(|u| {
        sha256_hex(&format!(
            "k2-pack-order|{order_seed}|{}|{}",
            blocks[u.block].id, u.seed
        ))
    });
    units
}

/// `format/seatsN`: what the bytes-per-record ratio is measured per.
#[must_use]
pub fn stratum(block: &Block) -> String {
    format!("{}/s{}", block.format, block.seats)
}

/// Bytes of frames per byte of record, per stratum (`ratios.json`).
pub type Ratios = BTreeMap<String, f64>;

/// # Errors
/// An unreadable file.
pub fn read_ratios(path: &Path) -> Result<Ratios> {
    let v: Value = serde_json::from_slice(&fs::read(path)?)?;
    let table = v["ratios"].as_object().context("ratios.json: ratios")?;
    table
        .iter()
        .map(|(k, v)| Ok((k.clone(), v.as_f64().context("ratio")?)))
        .collect()
}

/// The estimated pack bytes of a unit.
///
/// # Errors
/// A stratum without a ratio.
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
pub fn estimate(unit: &Unit, blocks: &[Block], ratios: &Ratios) -> Result<u64> {
    let key = stratum(&blocks[unit.block]);
    let ratio = ratios
        .get(&key)
        .with_context(|| format!("no ratio for {key}: run build --calibrate"))?;
    Ok((unit.record_bytes as f64 * ratio) as u64)
}

/// Where the pack that starts at unit `start` ends: at the first unit that
/// brings it to `target` estimated bytes; a rest below half a target joins it.
#[must_use]
pub fn next_end(sizes: &[u64], start: usize, target: u64) -> usize {
    let mut bytes = 0;
    let mut end = start;
    while end < sizes.len() {
        bytes += sizes[end];
        end += 1;
        if bytes >= target {
            break;
        }
    }
    let rest: u64 = sizes[end..].iter().sum();
    if rest < target / 2 { sizes.len() } else { end }
}

/// The estimated bytes of every unit.
///
/// # Errors
/// A unit whose stratum has no ratio.
pub fn sizes(units: &[Unit], blocks: &[Block], ratios: &Ratios) -> Result<Vec<u64>> {
    units.iter().map(|u| estimate(u, blocks, ratios)).collect()
}

/// The packs as ranges of the ordered units, as far as the sizes alone decide
/// them (a pack whose hold-out is too thin takes more units at build time).
///
/// # Errors
/// A zero target.
pub fn partition(sizes: &[u64], target: u64) -> Result<Vec<std::ops::Range<usize>>> {
    ensure!(target > 0, "--target-bytes is positive");
    let mut packs = Vec::new();
    let mut start = 0;
    while start < sizes.len() {
        let end = next_end(sizes, start, target);
        packs.push(start..end);
        start = end;
    }
    Ok(packs)
}

/// The seed ranges no training pack may hold.
///
/// # Errors
/// A file that is not `k2-gate-seeds/1`.
pub fn gate_ranges(path: &Path) -> Result<Vec<(u64, u64)>> {
    let v: Value =
        serde_json::from_slice(&fs::read(path).with_context(|| path.display().to_string())?)?;
    ensure!(
        v["schema"] == "k2-gate-seeds/1",
        "{}: not k2-gate-seeds/1",
        path.display()
    );
    let pair = |value: &Value| -> Result<(u64, u64)> {
        let a = value.as_array().context("a seed range")?;
        match a.as_slice() {
            [lo, hi] => Ok((lo.as_u64().context("lo")?, hi.as_u64().context("hi")?)),
            _ => bail!("a seed range has two numbers"),
        }
    };
    let mut ranges = vec![pair(&v["range"])?];
    if let Some(range) = v["also_blocked"].as_object() {
        for (name, value) in range {
            if value.is_array() {
                ranges.push(pair(value).with_context(|| name.clone())?);
            }
        }
    }
    // The H2 play gate is written as a note object with first-seed text; the
    // cells name every seed they play from, so close the gaps from them too.
    if let Some(cells) = v["cells"].as_array() {
        for cell in cells {
            if let Some(first) = cell["first_seed"].as_u64() {
                ranges.push((first, first + 9_999));
            }
        }
    }
    Ok(ranges)
}

/// The first range `seed` falls in.
#[must_use]
pub fn blocked(seed: u64, ranges: &[(u64, u64)]) -> Option<(u64, u64)> {
    ranges
        .iter()
        .copied()
        .find(|&(lo, hi)| (lo..=hi).contains(&seed))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(format: &str, seats: u64) -> Block {
        Block {
            id: format!("{format}-{seats}"),
            format: format.into(),
            opponent: "expert".into(),
            mode: "argmax".into(),
            seats,
            run: PathBuf::new(),
        }
    }

    fn unit(block: usize, seed: u64, bytes: u64) -> Unit {
        Unit {
            block,
            seed,
            lines: vec![(0, 1)],
            record_bytes: bytes,
        }
    }

    #[test]
    fn packs_are_cut_by_estimated_bytes_and_a_small_rest_joins_the_last() {
        let sizes = vec![100_u64; 10];
        let lens = |target, n: usize| {
            partition(&sizes[..n], target)
                .unwrap()
                .iter()
                .map(std::iter::ExactSizeIterator::len)
                .collect::<Vec<_>>()
        };
        // 2 of 4 is half a pack: it stays a pack of its own.
        assert_eq!(lens(400, 10), [4, 4, 2]);
        // 1 of 3 is below half a pack: it joins the pack before it.
        assert_eq!(lens(300, 10), [3, 3, 4]);
        assert_eq!(lens(300, 7), [3, 4]);
        assert_eq!(next_end(&sizes, 8, 400), 10);
    }

    #[test]
    fn a_stratum_without_a_ratio_is_refused() {
        let blocks = vec![block("commander", 3)];
        let error = estimate(&unit(0, 1, 5), &blocks, &Ratios::new()).unwrap_err();
        assert!(error.to_string().contains("commander/s3"));
    }

    #[test]
    fn the_order_is_fixed_by_the_seed_and_mixes_blocks() {
        let blocks = vec![block("standard", 2), block("highlander", 2)];
        let units: Vec<Unit> = (0..40)
            .map(|n| unit(usize::from(n % 2 == 0), n, 1))
            .collect();
        let a = shuffled(units.clone(), &blocks, 1);
        let b = shuffled(units.clone(), &blocks, 1);
        assert_eq!(
            a.iter().map(|u| u.seed).collect::<Vec<_>>(),
            b.iter().map(|u| u.seed).collect::<Vec<_>>()
        );
        let c = shuffled(units, &blocks, 2);
        assert_ne!(
            a.iter().map(|u| u.seed).collect::<Vec<_>>(),
            c.iter().map(|u| u.seed).collect::<Vec<_>>()
        );
        assert!(a[..10].iter().any(|u| u.block == 0) && a[..10].iter().any(|u| u.block == 1));
    }

    #[test]
    fn gate_seeds_are_blocked_by_range() {
        let ranges = [(98_000_001, 98_100_000), (97_960_001, 97_990_000)];
        assert!(blocked(98_050_000, &ranges).is_some());
        assert!(blocked(97_960_001, &ranges).is_some());
        assert!(blocked(99_200_001, &ranges).is_none());
    }
}
