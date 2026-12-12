//! The H2 (terra12) weight plan: who piloted each seat of a converted game, and how much each
//! game's policy weight is scaled.
//!
//! Inputs are the per-format conversions of the live language-model games (`convert4 --live-bc`,
//! encoder 11). A frame carries policy weight only when its seat was a language model, so the
//! weights themselves stay as the converter wrote them. The plan adds, per game:
//!
//! * the pilot class of each seat (index into the checkpoint's class list; `unknown` is the one
//!   after the last listed class), read from the ready marker's `seated_pilots`;
//! * a scale: the new live-instance decks times [`Params::new_deck_factor`] (only when they stay
//!   below [`Params::new_deck_cap`] of the weight sum, else 1), then one factor per format so the
//!   formats hold their share of the weight sum. The weight sum of the whole set stays as it was.
//!
//! The report names every share, so nothing is measured by hand.
use anyhow::{Context, Result, bail, ensure};
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Per game: its split, pilots, decks and the train-frame policy weight of each seat.
#[derive(Clone, Debug, Default)]
pub struct GameFacts {
    /// The marker's `deal.format`, lower case (`standard`, `highlander`, `commander`).
    pub format: String,
    /// Whether the converter put the game into `train` (else `val`).
    pub train: bool,
    /// The marker's `seated_pilots`.
    pub pilots: Vec<String>,
    /// The marker's `seated_decks`.
    pub decks: Vec<String>,
    /// Sum of `loss_weight` per seat over the game's frames of its own split.
    pub seat_weight: Vec<f64>,
    /// Number of frames with a positive `loss_weight` per seat (its weighted decisions).
    pub seat_decisions: Vec<u64>,
    /// The record file the game came from (the marker's `source_shard` file name).
    pub source_file: String,
    /// The marker's `game_type` (`with_llm`, `with_human`, `pure_ai`); empty on older markers.
    pub game_type: String,
    /// The marker's `seat_outcome_classes` (`win`, `draw`, `loss`); empty on older markers.
    pub outcomes: Vec<String>,
}

/// The rules of the plan.
#[derive(Clone, Debug)]
pub struct Params {
    /// Share of the weight sum per source name; must sum to 1.
    pub shares: BTreeMap<String, f64>,
    /// Deck keys of the new live-instance decks.
    pub new_decks: BTreeSet<String>,
    /// Weight factor of a game that seats one of them.
    pub new_deck_factor: f64,
    /// The new decks' share of the weight sum must stay below this, else the factor is 1.
    pub new_deck_cap: f64,
}

/// One game's line of the plan.
#[derive(Clone, Debug, Serialize)]
pub struct GamePlan {
    /// `train` or `val`.
    pub split: &'static str,
    /// Multiplies every `loss_weight` of the game.
    pub scale: f64,
    /// Class index of each seat.
    pub pilots: Vec<usize>,
}

/// What the plan says about itself.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Report {
    /// Train weight sum per source before scaling.
    pub raw_weight: BTreeMap<String, f64>,
    /// Share of each source before scaling.
    pub raw_share: BTreeMap<String, f64>,
    /// Share of each source after scaling (the requested one).
    pub final_share: BTreeMap<String, f64>,
    /// Games seating a new deck, per source.
    pub new_deck_games: BTreeMap<String, usize>,
    /// New decks' share of the scaled weight sum (0 when none is identifiable).
    pub new_deck_share: f64,
    /// The factor applied to games with new decks (1 when none or when the share was too big).
    pub new_deck_factor_used: f64,
    /// New decks' share had the factor been applied, for the log.
    pub new_deck_share_if_applied: f64,
    /// Scaled train weight per source and pilot class name.
    pub class_weight: BTreeMap<String, BTreeMap<String, f64>>,
    /// Raw train weight on seats whose class is not a listed model: the class of a seat is the one
    /// it decided most often, so a seat that mixed minds can carry weight under `unknown`.
    pub weight_on_unknown_class: BTreeMap<String, f64>,
    /// Marker classes of the form `llm:...` the class list does not name.
    pub unlisted_llm_classes: BTreeMap<String, usize>,
    /// Listed classes that no weighted seat has.
    pub classes_without_weight: Vec<String>,
}

/// The plan: a line per game and the report.
#[derive(Clone, Debug, Default)]
pub struct Plan {
    /// `source -> game id -> line`.
    pub games: BTreeMap<String, BTreeMap<u32, GamePlan>>,
    /// The numbers.
    pub report: Report,
}

/// Class index of a marker's pilot class: the listed `llm:` classes first, `unknown` after them.
pub fn class_index(classes: &[String], marker: &str) -> usize {
    classes
        .iter()
        .position(|class| class == marker)
        .unwrap_or(classes.len())
}

/// `games` grouped by format, the sources of [`plan`].
pub fn group_by_format(
    games: BTreeMap<u32, GameFacts>,
) -> BTreeMap<String, BTreeMap<u32, GameFacts>> {
    let mut grouped: BTreeMap<String, BTreeMap<u32, GameFacts>> = BTreeMap::new();
    for (id, facts) in games {
        grouped.entry(facts.format.clone()).or_default().insert(id, facts);
    }
    grouped
}

impl Plan {
    /// The lines of all sources by game id (ids are unique across a conversion).
    ///
    /// # Errors
    /// An id two sources both hold.
    pub fn flat(&self) -> Result<BTreeMap<u32, &GamePlan>> {
        let mut all = BTreeMap::new();
        for lines in self.games.values() {
            for (id, line) in lines {
                ensure!(all.insert(*id, line).is_none(), "game id {id} is in two formats");
            }
        }
        Ok(all)
    }
}

/// The plan for `sources` (`name -> game id -> facts`).
///
/// # Errors
/// Shares that do not sum to 1, a source without share or train weight, a seat without a pilot
/// entry that carries weight.
pub fn plan(
    sources: &BTreeMap<String, BTreeMap<u32, GameFacts>>,
    classes: &[String],
    params: &Params,
) -> Result<Plan> {
    ensure!(
        (params.shares.values().sum::<f64>() - 1.0).abs() < 1e-9,
        "format shares must sum to 1"
    );
    ensure!(
        classes.iter().collect::<BTreeSet<_>>().len() == classes.len(),
        "a class is listed twice"
    );
    let mut report = Report::default();
    let is_new = |facts: &GameFacts| facts.decks.iter().any(|d| params.new_decks.contains(d));
    // Raw and new-deck-boosted train weight per source.
    let mut raw = BTreeMap::new();
    let mut raw_new = BTreeMap::new();
    for (name, games) in sources {
        ensure!(params.shares.contains_key(name), "no share for source {name}");
        let (mut total, mut new) = (0.0, 0.0);
        for facts in games.values().filter(|g| g.train) {
            let weight: f64 = facts.seat_weight.iter().sum();
            total += weight;
            if is_new(facts) {
                new += weight;
            }
        }
        ensure!(total > 0.0, "source {name} has no train weight");
        raw.insert(name.clone(), total);
        raw_new.insert(name.clone(), new);
    }
    let total: f64 = raw.values().sum();
    // The factor of the new decks: the share they would take once boosted and the formats re-shared.
    let share_with = |factor: f64| -> f64 {
        let boosted: BTreeMap<_, _> = raw
            .iter()
            .map(|(n, w)| (n.clone(), w + (factor - 1.0) * raw_new[n]))
            .collect();
        params
            .shares
            .iter()
            .map(|(n, share)| share * (factor * raw_new[n]) / boosted[n])
            .sum()
    };
    report.new_deck_share_if_applied = share_with(params.new_deck_factor);
    let factor = if raw_new.values().sum::<f64>() > 0.0
        && report.new_deck_share_if_applied < params.new_deck_cap
    {
        params.new_deck_factor
    } else {
        1.0
    };
    report.new_deck_factor_used = factor;
    let mut out = Plan::default();
    for (name, games) in sources {
        let boosted = raw[name] + (factor - 1.0) * raw_new[name];
        let format_scale = params.shares[name] * total / boosted;
        report.raw_weight.insert(name.clone(), raw[name]);
        report.raw_share.insert(name.clone(), raw[name] / total);
        report.final_share.insert(name.clone(), params.shares[name]);
        let mut lines = BTreeMap::new();
        let mut class_weight: BTreeMap<String, f64> = BTreeMap::new();
        let mut unknown_weight = 0.0;
        let mut new_games = 0;
        for (&id, facts) in games {
            let boosted_game = is_new(facts);
            new_games += usize::from(boosted_game);
            let scale = format_scale * if boosted_game { factor } else { 1.0 };
            let mut pilots = Vec::with_capacity(facts.pilots.len());
            for (seat, marker) in facts.pilots.iter().enumerate() {
                let index = class_index(classes, marker);
                if index == classes.len() && marker.starts_with("llm:") {
                    *report.unlisted_llm_classes.entry(marker.clone()).or_default() += 1;
                }
                pilots.push(index);
                let weight = facts.seat_weight.get(seat).copied().unwrap_or(0.0);
                if facts.train && weight > 0.0 {
                    let name_of = classes.get(index).map_or("unknown", String::as_str);
                    *class_weight.entry(name_of.to_owned()).or_default() += weight * scale;
                    if index == classes.len() {
                        unknown_weight += weight;
                    }
                }
            }
            if facts.seat_weight.len() > facts.pilots.len()
                && facts.seat_weight[facts.pilots.len()..].iter().any(|w| *w > 0.0)
            {
                bail!("game {id} of {name}: weight on a seat the marker has no pilot for");
            }
            lines.insert(
                id,
                GamePlan {
                    split: if facts.train { "train" } else { "val" },
                    scale,
                    pilots,
                },
            );
        }
        report.new_deck_games.insert(name.clone(), new_games);
        report.weight_on_unknown_class.insert(name.clone(), unknown_weight);
        report.class_weight.insert(name.clone(), class_weight);
        out.games.insert(name.clone(), lines);
    }
    let scaled_new: f64 = sources
        .iter()
        .map(|(name, games)| {
            games
                .iter()
                .filter(|(_, g)| g.train && is_new(g))
                .map(|(id, g)| g.seat_weight.iter().sum::<f64>() * out.games[name][id].scale)
                .sum::<f64>()
        })
        .sum();
    report.new_deck_share = scaled_new / total;
    report.classes_without_weight = classes
        .iter()
        .filter(|class| {
            !report
                .class_weight
                .values()
                .any(|per| per.get(*class).is_some_and(|w| *w > 0.0))
        })
        .cloned()
        .collect();
    out.report = report;
    Ok(out)
}

/// One converted source: the ready markers and the per-seat weight of each shard's frames.
///
/// # Errors
/// An unreadable marker or shard, or a marker without pilots.
pub fn read_source(root: &Path, threads: usize) -> Result<BTreeMap<u32, GameFacts>> {
    let meta: Value = serde_json::from_slice(&std::fs::read(root.join("meta.json"))?)?;
    let mut work: Vec<(bool, String)> = Vec::new();
    for (key, train) in [("train_shards", true), ("val_shards", false)] {
        for name in meta[key].as_array().context(key.to_owned())? {
            work.push((train, name.as_str().context("shard name")?.to_owned()));
        }
    }
    let results = std::sync::Mutex::new(BTreeMap::new());
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| -> Result<()> {
        let handles: Vec<_> = (0..threads.max(1))
            .map(|_| {
                scope.spawn(|| -> Result<()> {
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some((train, name)) = work.get(i) else {
                            return Ok(());
                        };
                        let dir = root.join(if *train { "train" } else { "val" });
                        let facts = read_game(root, &dir.join(name), *train)
                            .with_context(|| format!("shard {name}"))?;
                        let (id, facts) = facts;
                        results.lock().expect("no panic holds the lock").insert(id, facts);
                    }
                })
            })
            .collect();
        for handle in handles {
            handle.join().map_err(|_| anyhow::anyhow!("reader panicked"))??;
        }
        Ok(())
    })?;
    Ok(results.into_inner().expect("scope joined"))
}

fn read_game(root: &Path, shard: &Path, train: bool) -> Result<(u32, GameFacts)> {
    let mut seat_weight: Vec<f64> = Vec::new();
    let mut seat_decisions: Vec<u64> = Vec::new();
    let mut game = None;
    crate::trajectory::read_shard(shard, |frame| {
        let id = u32::try_from(frame["game_id"].as_u64().context("game_id")?)?;
        ensure!(*game.get_or_insert(id) == id, "a shard holds two games");
        let seat = usize::try_from(frame["seat"].as_u64().context("seat")?)?;
        if seat_weight.len() <= seat {
            seat_weight.resize(seat + 1, 0.0);
            seat_decisions.resize(seat + 1, 0);
        }
        let weight = frame["loss_weight"].as_f64().context("loss_weight")?;
        seat_weight[seat] += weight;
        seat_decisions[seat] += u64::from(weight > 0.0);
        Ok(())
    })?;
    let id = game.context("empty shard")?;
    let marker: Value = serde_json::from_slice(&std::fs::read(
        root.join("ready").join(format!("game-{id:06}.json")),
    )?)?;
    let strings = |key: &str| -> Result<Vec<String>> {
        marker[key]
            .as_array()
            .with_context(|| format!("marker of game {id} has no {key}"))?
            .iter()
            .map(|v| Ok(v.as_str().context(key.to_owned())?.to_owned()))
            .collect()
    };
    let pilots = strings("seated_pilots")?;
    let decks = marker["seated_decks"]
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect())
        .unwrap_or_default();
    let format = marker["deal"]["format"]
        .as_str()
        .with_context(|| format!("marker of game {id} has no deal.format"))?
        .to_lowercase();
    ensure!(
        marker["split"].as_str() == Some(if train { "train" } else { "val" }),
        "marker of game {id} names another split"
    );
    seat_weight.resize(seat_weight.len().max(pilots.len()), 0.0);
    seat_decisions.resize(seat_weight.len(), 0);
    let source_file = marker["source_shard"]
        .as_str()
        .and_then(|p| p.rsplit('/').next())
        .unwrap_or_default()
        .to_owned();
    let game_type = marker["game_type"].as_str().unwrap_or_default().to_owned();
    let outcomes = marker["seat_outcome_classes"]
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect())
        .unwrap_or_default();
    Ok((id, GameFacts { format, train, pilots, decks, seat_weight, seat_decisions, source_file, game_type, outcomes }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(train: bool, pilots: &[&str], decks: &[&str], weights: &[f64]) -> GameFacts {
        GameFacts {
            format: String::new(),
            train,
            pilots: pilots.iter().map(|s| (*s).to_owned()).collect(),
            decks: decks.iter().map(|s| (*s).to_owned()).collect(),
            seat_weight: weights.to_vec(),
            ..GameFacts::default()
        }
    }

    fn classes() -> Vec<String> {
        vec!["llm:a@low".into(), "llm:b@".into()]
    }

    fn params(new: &[&str]) -> Params {
        Params {
            shares: [("s", 0.5), ("h", 0.25), ("c", 0.25)]
                .into_iter()
                .map(|(n, w)| (n.to_owned(), w))
                .collect(),
            new_decks: new.iter().map(|s| (*s).to_owned()).collect(),
            new_deck_factor: 4.0,
            new_deck_cap: 0.30,
        }
    }

    fn sources(new_in_s: bool) -> BTreeMap<String, BTreeMap<u32, GameFacts>> {
        let mut s = BTreeMap::new();
        s.insert(
            "s".to_owned(),
            [
                (1, game(true, &["house", "llm:a@low"], &["d1", "d2"], &[0.0, 60.0])),
                (2, game(true, &["llm:b@", "unknown"], &["d3", "d4"], &[20.0, 0.0])),
                (3, game(false, &["llm:a@low", "house"], &["d1", "d2"], &[9.0, 0.0])),
            ]
            .into_iter()
            .collect(),
        );
        s.insert("h".to_owned(), [(1, game(true, &["llm:x@high", "house"], &["d5", "d6"], &[10.0, 0.0]))].into_iter().collect());
        s.insert("c".to_owned(), [(1, game(true, &["unknown", "llm:a@low"], &["d7", if new_in_s { "d1" } else { "d8" }], &[0.0, 10.0]))].into_iter().collect());
        s
    }

    #[test]
    fn formats_hold_their_share_and_the_total_stays() {
        let plan = plan(&sources(false), &classes(), &params(&[])).unwrap();
        let r = &plan.report;
        assert!((r.raw_share["s"] - 80.0 / 100.0).abs() < 1e-12);
        // Standard: 80 -> 50 of 100; highlander 10 -> 25; commander 10 -> 25.
        assert!((plan.games["s"][&1].scale - 50.0 / 80.0).abs() < 1e-12);
        assert!((plan.games["h"][&1].scale - 2.5).abs() < 1e-12);
        assert!((plan.games["c"][&1].scale - 2.5).abs() < 1e-12);
        assert_eq!(r.new_deck_factor_used, 1.0);
        assert_eq!(r.new_deck_share, 0.0);
    }

    #[test]
    fn pilots_are_indices_with_unknown_after_the_list() {
        let plan = plan(&sources(false), &classes(), &params(&[])).unwrap();
        assert_eq!(plan.games["s"][&1].pilots, vec![2, 0]);
        assert_eq!(plan.games["s"][&2].pilots, vec![1, 2]);
        assert_eq!(plan.games["s"][&3].split, "val");
        assert_eq!(plan.report.unlisted_llm_classes["llm:x@high"], 1);
        // Weight on `llm:x@high` falls to unknown and is reported.
        assert!((plan.report.weight_on_unknown_class["h"] - 10.0).abs() < 1e-12);
    }

    #[test]
    fn new_decks_are_boosted_while_they_stay_under_the_cap() {
        // The commander game seats d1: 10 of 100 raw weight.
        let p = plan(&sources(true), &classes(), &params(&["d1"])).unwrap();
        // d1 is also in standard games 1 and 3 (train weight 60 of 80): boosted share is too big.
        assert_eq!(p.report.new_deck_factor_used, 1.0);
        assert!(p.report.new_deck_share_if_applied >= 0.30);
        // Only the commander game is new: 10 -> x4 = 40, the format re-shared to 25 of 100.
        let mut s = sources(false);
        s.get_mut("c").unwrap().get_mut(&1).unwrap().decks = vec!["d7".into(), "dn".into()];
        let p = plan(&s, &classes(), &params(&["dn"])).unwrap();
        assert_eq!(p.report.new_deck_factor_used, 4.0);
        assert!((p.report.new_deck_share - 0.25).abs() < 1e-12);
        assert_eq!(p.report.new_deck_games["c"], 1);
    }

    #[test]
    fn a_boost_that_reaches_the_cap_is_dropped() {
        let mut s = sources(false);
        s.get_mut("c").unwrap().get_mut(&1).unwrap().decks = vec!["dn".into()];
        let mut p = params(&["dn"]);
        p.new_deck_cap = 0.2; // the commander share is 0.25 whatever the factor
        let plan = plan(&s, &classes(), &p).unwrap();
        assert_eq!(plan.report.new_deck_factor_used, 1.0);
        assert!(plan.report.new_deck_share_if_applied >= 0.2);
    }

    #[test]
    fn shares_must_sum_to_one() {
        let mut p = params(&[]);
        p.shares.insert("s".into(), 0.6);
        assert!(plan(&sources(false), &classes(), &p).is_err());
    }
}
