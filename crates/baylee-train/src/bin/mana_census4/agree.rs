//! Static payability against the engine walk, on the same candidates
//! (`MANA-V2-DECISION` P2, P2c): how often the pure function of
//! `baylee_mana_net::options` gives another answer than the walk's
//! `pays_card`, `pays_ability` and `pays_both`, for several sets of richer
//! input fields (`Features`), and which field closes which disagreement.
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
/// `describe` words a disagreement for a reader. The counters are named
/// `{prefix}...`.
#[allow(
    clippy::too_many_arguments,
    reason = "One situation's read-only pieces"
)]
pub(super) fn tally(
    stats: &mut Stats,
    prefix: &str,
    names: &[&str],
    part_of: &dyn Fn(usize) -> usize,
    walk: &[Vec<i32>],
    stat: &[Vec<i32>],
    describe: Option<&dyn Fn(usize, usize, i32, i32) -> String>,
) {
    let key = |name: &str| format!("{prefix}{name}");
    stats.bump(&key("situations"));
    let mut any = false;
    let mut parts = [false; COMPARED];
    for (at, (w, s)) in walk.iter().zip(stat).enumerate() {
        stats.bump(&key("cands"));
        let mut cand = false;
        for (index, (&w, &s)) in w.iter().zip(s).enumerate() {
            let part = part_of(index);
            if part >= COMPARED {
                continue;
            }
            stats.bump(&key(&format!("bits_{}", names[part])));
            if w != s {
                cand = true;
                parts[part] = true;
                stats.bump(&key(&format!("diff_{}", names[part])));
                stats.bump(&key(&format!(
                    "{}_{}",
                    if s > w { "over" } else { "under" },
                    names[part]
                )));
                if let Some(describe) = describe
                    && stats.disagreements.len() < EXAMPLE_CAP
                {
                    let text = describe(at, index, w, s);
                    let head = text.split(';').next().unwrap_or_default().to_owned();
                    if !stats
                        .disagreements
                        .iter()
                        .any(|seen| seen.starts_with(&head))
                    {
                        stats.disagreements.push(text);
                    }
                }
            }
        }
        if cand {
            stats.bump(&key("cands_diff"));
            any = true;
        }
    }
    if any {
        stats.bump(&key("situations_diff"));
    }
    for (part, &differs) in parts.iter().enumerate() {
        if differs {
            stats.bump(&key(&format!("situations_diff_{}", names[part])));
        }
    }
    for (at, w) in walk.iter().enumerate() {
        let walk_dom = walk.iter().any(|o| dominates(o, w));
        let stat_dom = stat.iter().any(|o| dominates(o, &stat[at]));
        stats.bump(&key("dominance_cands"));
        if walk_dom {
            stats.bump(&key("walk_dominated"));
            if !stat_dom {
                stats.bump(&key("walk_dominated_not_static"));
            }
        }
        if stat_dom {
            stats.bump(&key("static_dominated"));
            if !walk_dom {
                stats.bump(&key("static_dominated_not_walk"));
            }
        }
    }
}

/// Which field closes each disagreeing bit of the base reading. `base` and
/// `all` are the static vectors of the two ends, `singles[i]` the one with
/// field `i` alone; `walk` is the reference. `class` words the kind of a
/// component: its part and whether it is a card, ability or pair bit.
#[allow(
    clippy::too_many_arguments,
    reason = "The vectors of every reading, each its own slice"
)]
pub(super) fn attribute(
    stats: &mut Stats,
    fields: &[&str],
    names: &[&str],
    part_of: &dyn Fn(usize) -> usize,
    walk: &[Vec<i32>],
    base: &[Vec<i32>],
    singles: &[Vec<Vec<i32>>],
    all: &[Vec<i32>],
) {
    for (c, w) in walk.iter().enumerate() {
        for (index, &w) in w.iter().enumerate() {
            let part = part_of(index);
            if part >= COMPARED || part == 3 {
                continue;
            }
            let (b, a) = (base[c][index], all[c][index]);
            let part = names[part];
            if w == b {
                if w != a {
                    stats.bump(&format!("cause_{part}_broken_by_features"));
                }
                continue;
            }
            stats.bump(&format!("cause_{part}_total"));
            let fixes: Vec<&str> = singles
                .iter()
                .zip(fields)
                .filter(|(single, _)| single[c][index] == w)
                .map(|(_, name)| *name)
                .collect();
            let cause = if w == a {
                match fixes.as_slice() {
                    [one] => (*one).to_owned(),
                    [] => "only_in_combination".to_owned(),
                    _ => "several_fields".to_owned(),
                }
            } else if fixes.is_empty() {
                "residual".to_owned()
            } else {
                "residual_after_some_field".to_owned()
            };
            stats.bump(&format!("cause_{part}_{cause}"));
            stats.bump(&format!("cause_any_{cause}"));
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

/// The counters of one reading of the static input, as a report.
#[allow(clippy::cast_precision_loss, reason = "Counts far below 2^52")]
fn summary(stats: &Stats, prefix: &str, names: &[&str]) -> Value {
    let count = |name: &str| {
        stats
            .counts
            .get(&format!("{prefix}{name}"))
            .copied()
            .unwrap_or(0)
    };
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
            let bits = count(&format!("bits_{name}"));
            let diff = count(&format!("diff_{name}"));
            (
                (*name).to_owned(),
                json!({"compared": bits, "disagree": diff,
                    "agreement": share(bits - diff, bits),
                    "static_over_walk": count(&format!("over_{name}")),
                    "static_under_walk": count(&format!("under_{name}")),
                    "situations_with_disagreement": count(&format!("situations_diff_{name}"))}),
            )
        })
        .collect();
    let situations = count("situations");
    let cands = count("cands");
    json!({
        "situations": situations,
        "situations_with_any_disagreement": count("situations_diff"),
        "share_situations_with_disagreement": share(count("situations_diff"), situations),
        "candidates": cands,
        "candidates_with_any_disagreement": count("cands_diff"),
        "share_candidates_with_disagreement": share(count("cands_diff"), cands),
        "parts": per_part,
        "walk_dominated": count("walk_dominated"),
        "walk_dominated_not_statically_dominated": count("walk_dominated_not_static"),
        "share_walk_dominated_not_static":
            share(count("walk_dominated_not_static"), count("walk_dominated")),
        "static_dominated": count("static_dominated"),
        "static_dominated_not_walk_dominated": count("static_dominated_not_walk"),
        "share_static_dominated_not_walk":
            share(count("static_dominated_not_walk"), count("static_dominated")),
    })
}

/// The report of the counters [`tally`] and [`attribute`] kept: the base
/// reading (P2) at the top, every other reading under `variants`.
pub(super) fn report(stats: &Stats, names: &[&str], variants: &[String]) -> Value {
    let by_variant: serde_json::Map<String, Value> = variants
        .iter()
        .map(|name| (name.clone(), summary(stats, &format!("var_{name}_"), names)))
        .collect();
    let causes: serde_json::Map<String, Value> = stats
        .counts
        .iter()
        .filter(|(name, _)| name.starts_with("cause_"))
        .map(|(name, count)| (name.clone(), json!(count)))
        .collect();
    json!({
        "base": summary(stats, "var_base_", names),
        "variants": by_variant,
        "causes_of_base_disagreeing_bits": causes,
        "situations_with_unread_class": stats.counts.get("agree_unread").copied().unwrap_or(0),
        "static_path_timing_full": timing(&stats.static_ns),
        "static_path_timing_core": timing(&stats.core_ns),
        "situation_timing_with_net": timing(&stats.total_ns),
        "runtime_path_timing": timing(&stats.runtime_ns),
        "runtime_planner_timing": timing(&stats.planner_ns),
        "runtime_decision_timing": timing(&stats.decide_ns),
        "disagreements": stats.disagreements,
        "diagnosed_examples": stats.diag_examples,
    })
}
