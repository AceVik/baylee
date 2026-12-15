//! The v3 reading of a payment situation (`mana4-shard-v3`): each payment is
//! continued through the resolution of the spell
//! (`baylee_train::mana4::resolve`) and the mana the seat has left there
//! replaces the taps in the walk vector. See `baylee_mana_net::shape3`.
use std::collections::BTreeMap;
use std::time::Instant;

use baylee_ai::mana::{amounts_after, static_left};
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_engine::choice::LegalActions;
use baylee_gamehost::Session;
use baylee_train::mana4::{
    self, Answers, Exploration, Features, Node, Resolved, Stopped, TapKind, resolve,
};
use baylee_view::PlayerView;

use super::situation::{Asked, input_after};
use super::stats::Stats;

/// The v3 labels of one situation, for the payments in order and then the planner's.
pub(super) struct Labels {
    /// What the class tokens carry: the amount after the resolution.
    pub amounts: Vec<u8>,
    /// What each candidate (payments, then the planner) adds to its row.
    pub after: Vec<mana4::After>,
    /// Whether the row falls back to the pre-resolution vector.
    pub fallback: bool,
    /// The vectors the labels read: the v2 ones with the mana left in place of
    /// the taps (as v2 on a fallback row), payments then the planner.
    pub vectors: Vec<Vec<i32>>,
}

/// Index of the taps in a vector of [`Asked`]: the second last component.
const fn taps_at(vector: &[i32]) -> usize {
    vector.len() - 2
}

/// Reads the v3 labels. `None` where every payment taps the same
/// permanents (nothing to compare and no fork made), unless a row is wanted
/// anyway (`want_trivial`).
#[allow(
    clippy::too_many_arguments,
    reason = "One situation's read-only pieces"
)]
pub(super) fn read(
    session: &Session,
    view: &PlayerView,
    legal: &LegalActions,
    card: ObjectId,
    answers: Answers,
    walk: &Exploration,
    asked: &Asked,
    payments: &[&Node],
    planner: &Node,
    vectors: &[Vec<i32>],
    planner_vector: &[i32],
    seed: u64,
    want_trivial: bool,
    stats: &mut Stats,
) -> Option<Labels> {
    let player = PlayerId::new(view.decision_player.unwrap_or(view.seat).get());
    let nodes: Vec<&Node> = payments.iter().copied().chain([planner]).collect();
    // Payments that tap the same permanents by the same abilities are one
    // continuation (their colour answers do not change what is left); a land
    // tapped for its restricted mana is not the same as tapped for its other.
    let key = |node: &Node| -> Vec<(usize, TapKind)> {
        let mut taps: Vec<(usize, TapKind)> = node
            .actions
            .iter()
            .filter_map(TapKind::of_action)
            .filter_map(|(id, tap)| walk.class_of(id).map(|class| (class, tap)))
            .collect();
        taps.sort();
        taps
    };
    let mut distinct: Vec<Vec<(usize, TapKind)>> = Vec::new();
    for node in &nodes {
        let key = key(node);
        if !distinct.contains(&key) {
            distinct.push(key);
        }
    }
    if distinct.len() < 2 && !want_trivial {
        stats.bump("v3_one_payment");
        return None;
    }
    let started = Instant::now();
    let mut resolved: BTreeMap<Vec<(usize, TapKind)>, Result<Resolved, Stopped>> = BTreeMap::new();
    for node in &nodes {
        resolved.entry(key(node)).or_insert_with(|| {
            resolve(
                session,
                player,
                seed,
                &node.actions,
                card,
                &walk.classes,
                answers,
            )
        });
    }
    stats.sum("v3_resolve_seconds", started.elapsed().as_secs_f64());
    stats.sum_count("v3_resolve_forks", resolved.len());
    let mut fallback = false;
    for result in resolved.values() {
        match result {
            Ok(done) => {
                stats.sum_count("v3_unread_members", done.unread as usize);
                if done.unread > 0 {
                    stats.bump("v3_unread_class_rows");
                }
            }
            Err(why) => {
                fallback = true;
                stats.bump(&format!("v3_stop {}", why.name()));
            }
        }
    }
    let amounts = amounts_after(view, &walk.classes, card);
    let statics = input_after(
        view,
        legal,
        card,
        asked,
        walk,
        Features::ALL,
        &amounts,
        &nodes,
    );
    let after: Vec<mana4::After> = nodes
        .iter()
        .zip(&statics)
        .map(|(node, &static_pay)| mana4::After {
            static_left: static_left(&walk.classes, &amounts, &node.used),
            static_pay,
            walk_left: resolved[&key(node)]
                .as_ref()
                .ok()
                .map(|done| done.mana_left),
            riders: resolved[&key(node)].as_ref().map_or(0, |done| done.riders),
            future: resolved[&key(node)].as_ref().map_or(0, |done| done.future),
        })
        .collect();
    let vectors: Vec<Vec<i32>> = vectors
        .iter()
        .map(Vec::as_slice)
        .chain([planner_vector])
        .zip(&after)
        .map(|(vector, after)| {
            let mut vector = vector.to_vec();
            if let (false, Some(left)) = (fallback, after.walk_left) {
                let at = taps_at(&vector);
                vector[at] = left;
            }
            vector.push(if fallback { 0 } else { i32::from(after.riders) });
            vector.push(if fallback {
                0
            } else {
                after.future.clamp(0, 255)
            });
            vector
        })
        .collect();
    stats.bump(if fallback {
        "v3_rows_fallback"
    } else {
        "v3_rows_resolved"
    });
    Some(Labels {
        amounts,
        after,
        fallback,
        vectors,
    })
}

/// Whether `a` dominates `b` (the census's own reading of a vector).
fn dominates(a: &[i32], b: &[i32]) -> bool {
    a.iter().zip(b).all(|(x, y)| x >= y) && a.iter().zip(b).any(|(x, y)| x > y)
}

/// Per vector: whether another dominates it.
pub(super) fn dominated_flags(vectors: &[Vec<i32>]) -> Vec<bool> {
    vectors
        .iter()
        .map(|own| vectors.iter().any(|other| dominates(other, own)))
        .collect()
}

/// Distinct vectors no other dominates.
pub(super) fn front_size(vectors: &[Vec<i32>]) -> usize {
    let flags = dominated_flags(vectors);
    let mut front: Vec<&Vec<i32>> = vectors
        .iter()
        .zip(&flags)
        .filter(|&(_, &dominated)| !dominated)
        .map(|(vector, _)| vector)
        .collect();
    front.sort();
    front.dedup();
    front.len()
}

/// Tallies how the v3 reading differs from v2 on one situation: whether the
/// set of undominated payments changed, and whether payments that could not
/// be told apart can now.
pub(super) fn compare(stats: &mut Stats, v2: &[Vec<i32>], labels: &Labels) {
    if labels.fallback {
        return;
    }
    let (flags2, flags3) = (dominated_flags(v2), dominated_flags(&labels.vectors));
    let (front2, front3) = (front_size(v2), front_size(&labels.vectors));
    stats.bump("v3cmp_resolved_rows");
    if flags2 != flags3 {
        stats.bump("v3cmp_front_changed");
    }
    if front2 > 1 {
        stats.bump("v3cmp_v2_incomparable");
        if front3 < front2 {
            stats.bump("v3cmp_newly_comparable");
        }
    }
    if front3 > front2 {
        stats.bump("v3cmp_newly_incomparable");
    }
    let distinct = |vectors: &[Vec<i32>]| {
        let mut all: Vec<&Vec<i32>> = vectors.iter().collect();
        all.sort();
        all.dedup();
        all.len()
    };
    if distinct(v2) < 2 && distinct(&labels.vectors) >= 2 {
        stats.bump("v3cmp_v2_trivial_v3_not");
    }
    if flags2.iter().any(|&d| d) {
        stats.bump("v3cmp_v2_open");
    }
    if flags3.iter().any(|&d| d) {
        stats.bump("v3cmp_v3_open");
    }
    // Which component decides: the flags change when it is left out.
    let width = labels.vectors.first().map_or(0, Vec::len);
    if width >= 4 {
        for (name, at) in [
            ("mana_left", width - 4),
            ("riders", width - 2),
            ("mana_later", width - 1),
        ] {
            let without: Vec<Vec<i32>> = labels
                .vectors
                .iter()
                .map(|vector| {
                    let mut vector = vector.clone();
                    vector.remove(at);
                    vector
                })
                .collect();
            if dominated_flags(&without) != flags3 {
                stats.bump(&format!("v3cmp_decided_by_{name}"));
            }
        }
    }
    if front2 > 1 && front3 > 1 {
        stats.bump("v3cmp_still_incomparable");
    }
}
