//! Static payability against the engine walk, on the same candidates
//! (`MANA-V2-DECISION` P2): how often the pure function of
//! `baylee_mana_net::options` gives another answer than the walk's
//! `pays_card`, `pays_ability` and `pays_both`.
use serde_json::{Value, json};

use super::stats::Stats;

/// Parts compared: the vector's parts up to the permanents. Taps and priced
/// are given to both sides and cannot differ.
const COMPARED: usize = 6;
/// Disagreements kept in words.
const EXAMPLE_CAP: usize = 40;

fn dominates(a: &[i32], b: &[i32]) -> bool {
    a.iter().zip(b).all(|(x, y)| x >= y) && a.iter().zip(b).any(|(x, y)| x > y)
}

/// Counts one situation's candidates. `walk` and `stat` hold one vector per
/// candidate in the same layout; `part_of` says which part a component is.
/// `describe` words a disagreement for a reader.
pub(super) fn tally(
    stats: &mut Stats,
    names: &[&str],
    part_of: &dyn Fn(usize) -> usize,
    walk: &[Vec<i32>],
    stat: &[Vec<i32>],
    describe: &dyn Fn(usize, usize, i32, i32) -> String,
) {
    stats.bump("agree_situations");
    let mut any = false;
    let mut parts = [false; COMPARED];
    for (at, (w, s)) in walk.iter().zip(stat).enumerate() {
        stats.bump("agree_cands");
        let mut cand = false;
        for (index, (&w, &s)) in w.iter().zip(s).enumerate() {
            let part = part_of(index);
            if part >= COMPARED {
                continue;
            }
            stats.bump(&format!("agree_bits_{}", names[part]));
            if w != s {
                cand = true;
                parts[part] = true;
                stats.bump(&format!("agree_diff_{}", names[part]));
                stats.bump(&format!(
                    "agree_{}_{}",
                    if s > w { "over" } else { "under" },
                    names[part]
                ));
                if stats.disagreements.len() < EXAMPLE_CAP {
                    let text = describe(at, index, w, s);
                    let key = text.split(';').next().unwrap_or_default().to_owned();
                    if !stats.disagreements.iter().any(|seen| seen.starts_with(&key)) {
                        stats.disagreements.push(text);
                    }
                }
            }
        }
        if cand {
            stats.bump("agree_cands_diff");
            any = true;
        }
    }
    if any {
        stats.bump("agree_situations_diff");
    }
    for (part, &differs) in parts.iter().enumerate() {
        if differs {
            stats.bump(&format!("agree_situations_diff_{}", names[part]));
        }
    }
    for (at, w) in walk.iter().enumerate() {
        let walk_dom = walk.iter().any(|o| dominates(o, w));
        let stat_dom = stat.iter().any(|o| dominates(o, &stat[at]));
        stats.bump("agree_dominance_cands");
        if walk_dom {
            stats.bump("agree_walk_dominated");
            if !stat_dom {
                stats.bump("agree_walk_dominated_not_static");
            }
        }
        if stat_dom {
            stats.bump("agree_static_dominated");
            if !walk_dom {
                stats.bump("agree_static_dominated_not_walk");
            }
        }
    }
}

fn percentile(sorted: &[u32], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "An index below the length"
    )]
    let at = (((sorted.len() - 1) as f64) * p).round() as usize;
    f64::from(sorted[at]) / 1_000.0
}

fn timing(samples: &[u32]) -> Value {
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    json!({"situations": sorted.len(),
        "p50_us": percentile(&sorted, 0.5), "p90_us": percentile(&sorted, 0.9),
        "p99_us": percentile(&sorted, 0.99), "p999_us": percentile(&sorted, 0.999),
        "max_us": sorted.last().map_or(0.0, |&n| f64::from(n) / 1_000.0)})
}

/// The report of the counters [`tally`] kept.
#[allow(clippy::cast_precision_loss, reason = "Counts far below 2^52")]
pub(super) fn report(stats: &Stats, names: &[&str]) -> Value {
    let count = |name: &str| stats.counts.get(name).copied().unwrap_or(0);
    let share = |part: u64, whole: u64| {
        if whole == 0 {
            Value::Null
        } else {
            json!(part as f64 / whole as f64)
        }
    };
    let per_part: serde_json::Map<String, Value> = names
        .iter()
        .take(COMPARED)
        .map(|name| {
            let bits = count(&format!("agree_bits_{name}"));
            let diff = count(&format!("agree_diff_{name}"));
            (
                (*name).to_owned(),
                json!({"compared": bits, "disagree": diff,
                    "agreement": share(bits - diff, bits),
                    "static_over_walk": count(&format!("agree_over_{name}")),
                    "static_under_walk": count(&format!("agree_under_{name}")),
                    "situations_with_disagreement": count(&format!("agree_situations_diff_{name}"))}),
            )
        })
        .collect();
    let situations = count("agree_situations");
    let cands = count("agree_cands");
    json!({
        "situations": situations,
        "situations_with_any_disagreement": count("agree_situations_diff"),
        "share_situations_with_disagreement":
            share(count("agree_situations_diff"), situations),
        "candidates": cands,
        "candidates_with_any_disagreement": count("agree_cands_diff"),
        "share_candidates_with_disagreement": share(count("agree_cands_diff"), cands),
        "parts": per_part,
        "walk_dominated": count("agree_walk_dominated"),
        "walk_dominated_not_statically_dominated": count("agree_walk_dominated_not_static"),
        "share_walk_dominated_not_static":
            share(count("agree_walk_dominated_not_static"), count("agree_walk_dominated")),
        "static_dominated": count("agree_static_dominated"),
        "static_dominated_not_walk_dominated": count("agree_static_dominated_not_walk"),
        "share_static_dominated_not_walk":
            share(count("agree_static_dominated_not_walk"), count("agree_static_dominated")),
        "situations_with_unread_class": count("agree_unread"),
        "static_path_timing_full": timing(&stats.static_ns),
        "static_path_timing_core": timing(&stats.core_ns),
        "disagreements": stats.disagreements,
    })
}
