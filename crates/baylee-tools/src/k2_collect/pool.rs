//! The deck pool of a collection and what it must never seat.
//!
//! A pool is built per format from deck manifests (the live decks, the
//! repository's implemented decks): only decks of the `train` split, none that
//! holds a held-out card, none unreadable on this build, and none that is
//! identical to, or shares at least [`NEAR`] of its distinct cards with, a deck
//! of the blocklist. The blocklist is every deck the manifests keep out of
//! `train` (test, val, ...), the decks a play gate's `eval.json` lists
//! (`accepted_deck_keys`) and any extra deck file. The overlap rule is the
//! trainer's own (`baylee_train::decksplit::Excluded`, as the Mana harvest uses it).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result, bail, ensure};
use baylee_train::decksplit::{Cards, Excluded, NEAR, cards_of};
use baylee_train::housedeck::HouseDeck;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// Seeds no collection may use: the H2 / terra12 play gate (`first-seed 97960001`
/// with its deal offsets, a wide margin) and a range reserved for the K2 gates.
/// The plan names no K2 gate seed yet; `98_000_001..=98_100_000` is reserved here.
pub const BLOCKED_SEEDS: &[(u64, u64)] = &[
    (97_960_001, 97_990_000),
    (98_000_001, 98_100_000),
    // the play gate of RL generation 1 (`plan::G1_GATE_SEEDS`)
    (98_200_001, 98_300_000),
    // the statistics gate of terra12b (`gate-play`)
    (98_300_001, 98_400_000),
];

/// One deck manifest of a pool.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PoolSpec {
    /// The manifest file.
    pub manifest: PathBuf,
    /// What its relative deck paths are relative to.
    pub root: PathBuf,
    /// `live` (the instances' and Terra's decks) or `repo` (implemented decks).
    pub role: String,
}

/// What a plan adds to the built-in blocklist.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlocklistSpec {
    /// Play-gate `eval.json` files: their decks and their seed span are blocked.
    #[serde(default)]
    pub gate_evals: Vec<PathBuf>,
    /// Further deck files that are blocked.
    #[serde(default)]
    pub extra_decks: Vec<PathBuf>,
    /// Further blocked seed ranges `[first, last]`.
    #[serde(default)]
    pub seed_ranges: Vec<(u64, u64)>,
}

/// One deck of a manifest.
#[derive(Clone, Debug)]
struct Entry {
    id: String,
    path: PathBuf,
    split: String,
    format: String,
    role: String,
    held_out: bool,
}

fn read_entries(spec: &PoolSpec) -> Result<Vec<Entry>> {
    let manifest: Value = serde_json::from_slice(
        &std::fs::read(&spec.manifest)
            .with_context(|| format!("reading {}", spec.manifest.display()))?,
    )
    .with_context(|| format!("parsing {}", spec.manifest.display()))?;
    let decks = manifest["decks"]
        .as_array()
        .with_context(|| format!("{} has no decks", spec.manifest.display()))?;
    Ok(decks
        .iter()
        .filter_map(|d| {
            Some(Entry {
                id: d["id"].as_str()?.to_owned(),
                path: spec.root.join(d["path"].as_str()?),
                split: d["split"].as_str().unwrap_or("?").to_owned(),
                format: d["format"].as_str().unwrap_or("?").to_owned(),
                role: spec.role.clone(),
                held_out: d["contains_held_out_cards"].as_bool() == Some(true),
            })
        })
        .collect())
}

fn cards_at(id: &str, path: &Path) -> Result<Cards> {
    let text =
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    Ok(cards_of(&HouseDeck::parse_any(id, &text)?))
}

/// What may not be seated or drawn.
pub struct Blocklist {
    excluded: Excluded,
    /// Decks of the blocklist are refused; off when the decks are shared with the gates by design.
    enforce_decks: bool,
    seeds: Vec<(u64, u64)>,
    /// The sources, for the dry run.
    pub report: Value,
}

impl Blocklist {
    /// The blocklist of `specs` (every manifest of every format) and `extra`.
    ///
    /// # Errors
    /// A gate `eval.json` naming a deck no manifest holds, or an unreadable gate file.
    pub fn build(specs: &[PoolSpec], extra: &BlocklistSpec) -> Result<Self> {
        let mut entries = Vec::new();
        for spec in specs {
            entries.extend(read_entries(spec)?);
        }
        let mut lists: Vec<Cards> = Vec::new();
        let mut by_split: BTreeMap<String, u64> = BTreeMap::new();
        let mut unreadable = 0_u64;
        for e in entries.iter().filter(|e| e.split != "train") {
            match cards_at(&e.id, &e.path) {
                Ok(c) => {
                    lists.push(c);
                    *by_split.entry(e.split.clone()).or_default() += 1;
                }
                Err(_) => unreadable += 1,
            }
        }
        let mut seeds: Vec<(u64, u64)> = BLOCKED_SEEDS
            .iter()
            .chain(&extra.seed_ranges)
            .copied()
            .collect();
        let mut gate_keys = BTreeSet::new();
        for path in &extra.gate_evals {
            let eval: Value = serde_json::from_slice(
                &std::fs::read(path).with_context(|| format!("reading {}", path.display()))?,
            )?;
            let keys = eval["accepted_deck_keys"]
                .as_array()
                .with_context(|| format!("{} lists no accepted_deck_keys", path.display()))?;
            for key in keys.iter().filter_map(Value::as_str) {
                let Some(e) = entries.iter().find(|e| e.id == key) else {
                    bail!(
                        "gate deck {key} of {} is in none of the pool manifests",
                        path.display()
                    );
                };
                lists.push(cards_at(key, &e.path)?);
                gate_keys.insert(key.to_owned());
            }
            if let Some(first) = eval["first_seed"].as_u64() {
                let offset = eval["deal_offset"].as_u64().unwrap_or(0);
                let deals = eval["deals"].as_u64().unwrap_or(0);
                seeds.push((first + offset, first + offset + deals));
            }
        }
        seeds.sort_unstable();
        seeds.dedup();
        for path in &extra.extra_decks {
            lists.push(cards_at(&path.display().to_string(), path)?);
        }
        ensure!(
            !lists.is_empty(),
            "the blocklist is empty: no pool manifest keeps a deck out of train"
        );
        let report = json!({
            "decks": lists.len(), "by_split": by_split, "unreadable_non_train": unreadable,
            "gate_deck_keys": gate_keys.len(), "gate_evals": extra.gate_evals,
            "extra_decks": extra.extra_decks.len(), "seed_ranges": seeds, "near": NEAR,
        });
        Ok(Self {
            excluded: Excluded::from_lists(lists),
            enforce_decks: true,
            seeds,
            report,
        })
    }

    /// Whether the deck with these cards is identical to or near a blocked deck.
    #[must_use]
    pub fn would_hit(&self, cards: &[u32]) -> bool {
        self.excluded.hits(cards)
    }

    /// [`Self::would_hit`], where decks are enforced.
    #[must_use]
    pub fn hits(&self, cards: &[u32]) -> bool {
        self.enforce_decks && self.would_hit(cards)
    }

    /// The gates seat the live and implemented decks by design (owner, 12 Dec): decks that
    /// overlap the gate decks stay in the pool and are only counted. Seeds stay blocked.
    #[must_use]
    pub fn decks_shared_by_design(mut self) -> Self {
        self.enforce_decks = false;
        self.report["decks_enforced"] = json!(false);
        self.report["held_out"] = json!("deals and seeds of the gates, not their decks");
        self
    }

    /// A blocklist of the given card lists with the built-in seed ranges.
    #[cfg(test)]
    #[must_use]
    pub fn for_tests(lists: Vec<Cards>) -> Self {
        Self {
            excluded: Excluded::from_lists(lists),
            enforce_decks: true,
            seeds: BLOCKED_SEEDS.to_vec(),
            report: json!({}),
        }
    }

    /// The decks held.
    #[must_use]
    pub fn len(&self) -> usize {
        self.excluded.len()
    }

    /// The first blocked range that `first..=last` touches.
    #[must_use]
    pub fn seed_hit(&self, first: u64, last: u64) -> Option<(u64, u64)> {
        self.seeds
            .iter()
            .copied()
            .find(|&(a, b)| first <= b && a <= last)
    }

    /// Fails when `first..=last` touches a blocked seed range.
    ///
    /// # Errors
    /// The range and the blocked range it touches.
    pub fn check_seeds(&self, what: &str, first: u64, last: u64) -> Result<()> {
        if let Some((a, b)) = self.seed_hit(first, last) {
            bail!("{what}: seeds {first}..={last} touch the blocked gate range {a}..={b}");
        }
        Ok(())
    }

    /// Fails when a run's own deck list (`run.json` `decks[]{cards}`, every deck
    /// the run built) holds a blocked deck.
    ///
    /// # Errors
    /// The first deck of the run that is blocked.
    pub fn audit_run(&self, run_json: &Value) -> Result<usize> {
        let mut n = 0;
        for deck in run_json["decks"].as_array().into_iter().flatten() {
            let mut cards: Cards = deck["cards"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_u64)
                .map(|c| u32::try_from(c).unwrap_or(u32::MAX))
                .collect();
            cards.sort_unstable();
            n += 1;
            ensure!(
                !self.hits(&cards),
                "the run seated blocked deck {}",
                deck["key"].as_str().unwrap_or("?")
            );
        }
        Ok(n)
    }
}

/// The pool of one format.
#[derive(Debug)]
pub struct Pool {
    /// The derived manifest eval4 reads (`train` split only).
    pub manifest: PathBuf,
    /// Deck id to whole weight for `--deck-weights`.
    pub weights: PathBuf,
    /// sha256 of the derived manifest.
    pub sha256: String,
    /// Decks in the pool.
    pub decks: usize,
    /// Counts and reasons, for the dry run and the block manifests.
    pub report: Value,
}

/// Builds the pool of `format` (`constructed`, `highlander` or `commander`, the
/// manifests' own names) into `dir`.
///
/// # Errors
/// Unreadable manifests or an output that cannot be written, or a pool of less than two decks.
#[allow(clippy::cast_precision_loss, reason = "deck counts are tiny")]
pub fn build_pool(
    format: &str,
    specs: &[PoolSpec],
    live_weight: u64,
    gen_ratio_pct: u64,
    blocklist: &Blocklist,
    dir: &Path,
) -> Result<Pool> {
    let mut seen: BTreeMap<Cards, String> = BTreeMap::new();
    let mut shared = 0_u64;
    let (
        mut total,
        mut not_train,
        mut other_format,
        mut held_out,
        mut unreadable,
        mut duplicate,
        mut near,
    ) = (0_u64, 0_u64, 0_u64, 0_u64, 0_u64, 0_u64, 0_u64);
    let mut by_role: BTreeMap<String, u64> = BTreeMap::new();
    let mut kept: Vec<Entry> = Vec::new();
    for spec in specs {
        for e in read_entries(spec)? {
            total += 1;
            if e.split != "train" {
                not_train += 1;
            } else if e.format != format {
                other_format += 1;
            } else if e.held_out {
                held_out += 1;
            } else if let Ok(cards) = cards_at(&e.id, &e.path) {
                shared += u64::from(blocklist.would_hit(&cards) && !blocklist.hits(&cards));
                if blocklist.hits(&cards) {
                    near += 1;
                } else if let std::collections::btree_map::Entry::Vacant(v) = seen.entry(cards) {
                    v.insert(e.id.clone());
                    *by_role.entry(e.role.clone()).or_default() += 1;
                    kept.push(e);
                } else {
                    duplicate += 1;
                }
            } else {
                unreadable += 1;
            }
        }
    }
    ensure!(
        kept.len() >= 2,
        "the {format} pool holds {} decks after the exclusions",
        kept.len()
    );
    let ids: BTreeSet<&str> = kept.iter().map(|e| e.id.as_str()).collect();
    ensure!(
        ids.len() == kept.len(),
        "the {format} pool holds a deck id twice"
    );
    std::fs::create_dir_all(dir)?;
    let abs = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_owned());
    let decks: Vec<Value> = kept
        .iter()
        .map(|e| json!({"id": e.id, "path": abs(&e.path), "split": "train", "format": e.format, "role": e.role}))
        .collect();
    // Live decks keep their plan weight against an implemented deck (`live_weight` times its weight). Generated against implemented decks: the draw
    // share of all generated decks is `gen_ratio_pct` percent of that of all implemented ones.
    let count = |role: &str| kept.iter().filter(|e| e.role == role).count() as f64;
    let (repo_n, gen_n) = (count("repo"), count("generated"));
    let (w_repo, w_gen) = if repo_n == 0.0 || gen_n == 0.0 {
        (1, 1)
    } else {
        let q = gen_ratio_pct as f64 / 100.0 * repo_n / gen_n;
        if q >= 1.0 {
            (1, q.round() as u64)
        } else {
            ((1.0 / q).round().max(1.0) as u64, 1)
        }
    };
    let weight_of = |role: &str| match role {
        "live" => live_weight * w_repo,
        "generated" => w_gen,
        _ => w_repo,
    };
    let weights: BTreeMap<&str, u64> = kept
        .iter()
        .map(|e| (e.id.as_str(), weight_of(&e.role)))
        .collect();
    let draw_total =
        |role: &str| kept.iter().filter(|e| e.role == role).count() as u64 * weight_of(role);
    let manifest = dir.join(format!("{format}.manifest.json"));
    let text = serde_json::to_string_pretty(&json!({"k2_pool": format, "decks": decks}))?;
    std::fs::write(&manifest, &text)?;
    let weights_path = dir.join(format!("{format}.weights.json"));
    std::fs::write(&weights_path, serde_json::to_string_pretty(&weights)?)?;
    let report = json!({
        "format": format, "decks_in_manifests": total, "kept": kept.len(), "kept_by_role": by_role,
        "dropped": {"not_train": not_train, "other_format": other_format, "held_out_cards": held_out,
                    "unreadable": unreadable, "identical_to_kept": duplicate, "blocklist_identical_or_near": near},
        "kept_though_shared_with_gate_decks": shared,
        "live_weight": live_weight,
        "weights": {"live": live_weight, "repo": w_repo, "generated": w_gen},
        "draw_weight_total": {"live": draw_total("live"), "repo": draw_total("repo"), "generated": draw_total("generated")},
    });
    Ok(Pool {
        manifest,
        weights: weights_path,
        sha256: baylee_sha(text.as_bytes()),
        decks: kept.len(),
        report,
    })
}

/// First deck seed of the generated decks of K2. The Mana harvests used deck
/// seeds below 600,000 (b1 211, t 301-305, c 1211-24215, d 100211+, e 200211+,
/// f 300211-400211+1000 per round); the games of the gates and of round 0 use
/// seeds below 110,000,000. Seeds from here on belong to this generator alone.
pub const GEN_DECK_SEED: u64 = 700_000_001;

/// Writes `count` generated decks of `shape` (`constructed`, `highlander` or
/// `commander`) as deck files below `dir/<shape>/` and the manifest
/// `dir/<shape>.manifest.json` (split `train`, role `generated`). The pool is
/// the trainer's own (`deckgen`, the working cards less the held-out ones); a
/// deck's seed is `seed * 1_000_003 + attempt`, as `selfplay --deck-seed` does.
///
/// # Errors
/// An unknown shape, an unreadable checkout or an unwritable directory.
pub fn generate_decks(
    root: &Path,
    dir: &Path,
    shape: &str,
    count: usize,
    seed: u64,
) -> Result<PathBuf> {
    use baylee_cards::formats::Shape;
    use baylee_train::deckgen::{self, Archetype};
    use baylee_train::working::Working;
    let shape_enum = match shape {
        "constructed" => Shape::Constructed,
        "highlander" => Shape::Highlander,
        "commander" => Shape::Commander,
        other => bail!("shape {other:?}"),
    };
    let working = Working::scan(root).with_context(|| format!("scanning {}", root.display()))?;
    let held = deckgen::held_out(&working, 20);
    let pool = deckgen::pool_for_working(&working, &held);
    let tag = &shape[..3];
    let files = dir.join(shape);
    std::fs::create_dir_all(&files)?;
    let mut decks = Vec::new();
    let mut attempt = 0_u64;
    while decks.len() < count && attempt < count as u64 * 8 {
        let n = decks.len();
        let archetype = Archetype::ALL[n % Archetype::ALL.len()];
        let s = seed.wrapping_mul(1_000_003).wrapping_add(attempt);
        attempt += 1;
        let Ok(g) = deckgen::generate(&pool, shape_enum, archetype, s) else {
            continue;
        };
        let id = format!("k2gen-{tag}-{n:05}");
        let path = files.join(format!("{id}.txt"));
        std::fs::write(&path, g.text())?;
        decks.push(json!({"id": id, "path": std::fs::canonicalize(&path)?, "split": "train", "format": shape,
            "role": "generated", "archetype": archetype.name(), "deck_seed": s}));
    }
    ensure!(
        decks.len() == count,
        "generated {} of {count} {shape} decks",
        decks.len()
    );
    let manifest = dir.join(format!("{shape}.manifest.json"));
    std::fs::write(
        &manifest,
        serde_json::to_string_pretty(
            &json!({"k2_generated": shape, "deck_seed_base": seed, "decks": decks}),
        )?,
    )?;
    Ok(manifest)
}

/// Lower-case hex of `bytes`.
#[must_use]
pub fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes.iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

/// Hex sha256 of `bytes`.
#[must_use]
pub fn baylee_sha(bytes: &[u8]) -> String {
    use sha2::{Digest as _, Sha256};
    hex(&Sha256::digest(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_train::working::repo_root;

    fn write(dir: &Path, name: &str, text: &str) -> PathBuf {
        let p = dir.join(name);
        std::fs::write(&p, text).unwrap();
        p
    }

    /// The text of a repository house deck with its first `drop` card rows removed.
    fn deck_text(file: &str, drop: usize) -> String {
        let text = std::fs::read_to_string(repo_root().join("data/decks").join(file)).unwrap();
        let mut dropped = 0;
        text.lines()
            .filter(|l| {
                let row = !l.starts_with('[')
                    && !l.starts_with('#')
                    && l.trim().starts_with(|c: char| c.is_ascii_digit());
                if row && dropped < drop {
                    dropped += 1;
                    return false;
                }
                true
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// A test deck (victory) and a gate deck (kenrith) are blocked; copies of them, a near copy and
    /// the same cards under another id are dropped from the pool; a stranger (breya) stays.
    #[test]
    fn blocked_decks_and_their_near_copies_leave_the_pool() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        let victory = write(d, "victory.txt", &deck_text("victory.txt", 0));
        let near_victory = write(d, "victory-near.txt", &deck_text("victory.txt", 1));
        let breya = write(d, "breya.txt", &deck_text("breya.txt", 0));
        let maik = write(d, "maik.txt", &deck_text("maik.txt", 0));
        let kenrith = write(d, "kenrith.txt", &deck_text("kenrith.txt", 0));
        let kenrith_copy = write(d, "kenrith-copy.txt", &deck_text("kenrith.txt", 0));
        let entry = |id: &str, p: &Path, split: &str| json!({"id": id, "path": p, "split": split, "format": "commander"});
        let manifest = write(
            d,
            "m.json",
            &json!({"decks": [
                entry("test/victory", &victory, "test"),
                entry("train/victory-near", &near_victory, "train"),
                entry("train/breya", &breya, "train"),
                entry("train/maik", &maik, "train"),
                entry("train/kenrith-copy", &kenrith_copy, "train"),
                entry("gate/kenrith", &kenrith, "train"),
            ]})
            .to_string(),
        );
        let eval = write(d, "eval.json", &json!({"accepted_deck_keys": ["gate/kenrith"], "first_seed": 97_960_001, "deal_offset": 0, "deals": 256}).to_string());
        let specs = [PoolSpec {
            manifest,
            root: d.to_owned(),
            role: "repo".into(),
        }];
        let bl = Blocklist::build(
            &specs,
            &BlocklistSpec {
                gate_evals: vec![eval],
                ..BlocklistSpec::default()
            },
        )
        .unwrap();
        assert_eq!(bl.len(), 2);
        let pool = build_pool("commander", &specs, 3, 100, &bl, &d.join("pool")).unwrap();
        let kept: Value = serde_json::from_slice(&std::fs::read(&pool.manifest).unwrap()).unwrap();
        let ids: Vec<&str> = kept["decks"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["id"].as_str().unwrap())
            .collect();
        assert_eq!(ids, ["train/breya", "train/maik"], "{}", pool.report);
        assert_eq!(pool.report["dropped"]["blocklist_identical_or_near"], 3);
        assert_eq!(pool.decks, 2);
    }

    /// Live decks keep their weight; generated and implemented decks are drawn in the asked ratio.
    #[test]
    fn generated_and_implemented_decks_are_drawn_in_the_asked_ratio() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        let entry = |id: &str, file: &str, split: &str| {
            let p = write(d, &format!("{id}.txt"), &deck_text(file, 0));
            json!({"id": id, "path": p, "split": split, "format": "commander"})
        };
        let m =
            |name: &str, decks: Vec<Value>| write(d, name, &json!({"decks": decks}).to_string());
        let specs = [
            PoolSpec {
                manifest: m(
                    "live.json",
                    vec![
                        entry("l1", "weltenbaum.txt", "train"),
                        entry("t1", "victory.txt", "test"),
                    ],
                ),
                root: d.to_owned(),
                role: "live".into(),
            },
            PoolSpec {
                manifest: m(
                    "repo.json",
                    vec![
                        entry("r1", "allytifact.txt", "train"),
                        entry("r2", "breya.txt", "train"),
                        entry("r3", "maik.txt", "train"),
                    ],
                ),
                root: d.to_owned(),
                role: "repo".into(),
            },
            PoolSpec {
                manifest: m("gen.json", vec![entry("g1", "tayam.txt", "train")]),
                root: d.to_owned(),
                role: "generated".into(),
            },
        ];
        let bl = Blocklist::build(&specs, &BlocklistSpec::default()).unwrap();
        let pool = build_pool("commander", &specs, 4, 100, &bl, &d.join("p")).unwrap();
        let w: Value = serde_json::from_slice(&std::fs::read(&pool.weights).unwrap()).unwrap();
        assert_eq!(
            w,
            json!({"l1": 4, "r1": 1, "r2": 1, "r3": 1, "g1": 3}),
            "{}",
            pool.report
        );
        let half = build_pool("commander", &specs, 4, 50, &bl, &d.join("p2")).unwrap();
        assert_eq!(half.report["weights"]["generated"], 2);
    }

    /// By design the gates' decks stay in the pool: near and identical copies are kept and counted,
    /// the seeds stay blocked.
    #[test]
    fn decks_shared_with_the_gate_by_design_stay_in_the_pool() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        let entry = |id: &str, file: &str, split: &str| {
            let p = write(d, &format!("{id}.txt"), &deck_text(file, 0));
            json!({"id": id, "path": p, "split": split, "format": "commander"})
        };
        let manifest = write(
            d,
            "m.json",
            &json!({"decks": [entry("gate-v", "victory.txt", "test"), entry("train-v-copy", "victory.txt", "train"), entry("train-b", "breya.txt", "train")]}).to_string(),
        );
        let specs = [PoolSpec {
            manifest,
            root: d.to_owned(),
            role: "live".into(),
        }];
        let bl = Blocklist::build(&specs, &BlocklistSpec::default())
            .unwrap()
            .decks_shared_by_design();
        let pool = build_pool("commander", &specs, 3, 100, &bl, &d.join("p")).unwrap();
        assert_eq!(pool.decks, 2, "{}", pool.report);
        assert_eq!(pool.report["kept_though_shared_with_gate_decks"], 1);
        assert!(bl.check_seeds("b", 97_962_000, 97_962_100).is_err());
        let copy = cards_at("c", &d.join("train-v-copy.txt")).unwrap();
        assert!(
            bl.audit_run(&json!({"decks": [{"key": "c", "cards": copy}]}))
                .is_ok()
        );
    }

    #[test]
    fn an_unknown_gate_deck_and_a_blocked_seed_range_are_refused() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        let victory = write(d, "victory.txt", &deck_text("victory.txt", 0));
        let manifest = write(d, "m.json", &json!({"decks": [{"id": "t/v", "path": victory, "split": "test", "format": "commander"}]}).to_string());
        let specs = [PoolSpec {
            manifest,
            root: d.to_owned(),
            role: "repo".into(),
        }];
        let eval = write(
            d,
            "eval.json",
            &json!({"accepted_deck_keys": ["nope"]}).to_string(),
        );
        assert!(
            Blocklist::build(
                &specs,
                &BlocklistSpec {
                    gate_evals: vec![eval],
                    ..BlocklistSpec::default()
                }
            )
            .is_err()
        );
        let bl = Blocklist::build(&specs, &BlocklistSpec::default()).unwrap();
        assert!(bl.check_seeds("b", 97_962_000, 97_962_100).is_err());
        assert!(bl.check_seeds("b", 98_050_000, 98_060_000).is_err());
        assert!(bl.check_seeds("b", 99_200_001, 99_300_000).is_ok());
        assert!(bl.check_seeds("b", 97_000_000, 97_960_000).is_ok());
        assert!(bl.check_seeds("b", 97_960_000, 97_960_001).is_err());
    }

    /// A run's own deck list is audited: the blocked deck among its decks fails the block.
    #[test]
    fn a_run_that_built_a_blocked_deck_fails_its_audit() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        let victory = write(d, "victory.txt", &deck_text("victory.txt", 0));
        let manifest = write(d, "m.json", &json!({"decks": [{"id": "t/v", "path": victory, "split": "test", "format": "commander"}]}).to_string());
        let specs = [PoolSpec {
            manifest,
            root: d.to_owned(),
            role: "repo".into(),
        }];
        let bl = Blocklist::build(&specs, &BlocklistSpec::default()).unwrap();
        let blocked = cards_at("v", &victory).unwrap();
        let ok = json!({"decks": [{"key": "g1", "cards": [1, 2, 3]}]});
        assert_eq!(bl.audit_run(&ok).unwrap(), 1);
        let bad =
            json!({"decks": [{"key": "g1", "cards": [1, 2, 3]}, {"key": "g2", "cards": blocked}]});
        assert!(bl.audit_run(&bad).unwrap_err().to_string().contains("g2"));
    }
}
