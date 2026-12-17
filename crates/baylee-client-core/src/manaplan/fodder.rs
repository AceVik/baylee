//! A source whose cost taps another permanent, and the plan that must leave
//! it one.
//!
//! Urza, Lord High Artificer prints "Tap an untapped artifact you control:
//! Add `{U}`", and Springleaf Drum "`{T}`, Tap an untapped creature you
//! control: Add one mana of any color". The permanent such a cost taps
//! cannot also be tapped for its own mana, and a tapped one cannot pay the
//! cost at all (CR 118.3). The matcher counts one tap a permanent and never
//! saw the second permanent behind Urza's: with Underground River, Mox Opal
//! and Urza untapped and every other artifact tapped, the seat was offered
//! Hullbreacher (`{2}{U}`) tapping all three, which the table refuses at
//! Urza's tap, because the Mox that alone could pay it was tapped for its
//! own mana a step before (report 01a23254). Two mana stood on that board.
//!
//! So a source carries the permanents its cost may tap ([`Fodder`]), and a
//! plan is answered only where each step that taps another permanent can be
//! given one of its own that no other step taps ([`fed`]): a matching of
//! Kuhn's, as the rest of this module's. A plan that cannot be fed is planned
//! again without one of the steps in the way, the cost-tapping source or a
//! permanent it wanted, the fewest left out first, and a board where every
//! way fails plans nothing. Island, Sol Ring and Urza still pay `{U}{U}`:
//! Urza taps the Ring, which the plan leaves alone.
//!
//! A step that taps another permanent is sent after every other step of its
//! plan, so the question its cost asks ("which artifact") is asked once the
//! plan's own taps are made, and lists only what the plan left untapped. A
//! plan through a converter keeps its order, which is the order the chain
//! must be paid in.
//!
//! Who fills in the field decides who plans this way. The seat's readers do
//! (`baylee_ai::seat_mana_sources`, `baylee_ai::mana_sources`), and through
//! `baylee_ai::plan_for_spell` so do the trained AI's menu (`netplay4`) and
//! the challenge solver; the house's reading leaves it empty and plans as
//! it was frozen; the client reads no mana ability whose cost asks a
//! question itself (`manasources::read_mana_ability`) and adds the seat's
//! reading of the permanents it has no source for (`manasources::add_taps_that_ask`), so
//! Urza is one of its sources and plans as the seat's do.

use std::collections::VecDeque;

use baylee_core::ids::ObjectId;

use super::{Plan, Source};

/// The most plans tried with steps left out, before the board is read as
/// paying nothing. A cost-tapping source is rare and two on one board rarer,
/// so the first or second retry answers nearly every board that has one.
const MOST_RETRIES: usize = 16;

/// The other permanent a source's activation taps as its cost.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Fodder {
    /// The untapped permanents the cost may tap, as the reader saw them. The
    /// source itself is never one of them, which under-counts an artifact
    /// Urza could tap for its own `{U}` (the module's third rule).
    pub candidates: Vec<ObjectId>,
    /// Whether the activation taps the source as well (`{T}` beside it:
    /// Springleaf Drum). Urza's does not, so a plan may tap Urza for
    /// something else: nothing else of Urza's is a mana ability, and a
    /// creature tapped for Springleaf Drum's cost is no source either way.
    pub taps_self: bool,
}

/// `planner`'s plan over `sources`, where every step whose cost taps another
/// permanent has one of its own: see the module header. Without such a
/// source it is `planner`'s answer and nothing more.
pub(super) fn fed(sources: &[Source], planner: impl Fn(&[Source]) -> Option<Plan>) -> Option<Plan> {
    if sources.iter().all(|source| source.fodder.is_none()) {
        return planner(sources);
    }
    let mut seen: Vec<Vec<ObjectId>> = vec![Vec::new()];
    let mut queue: VecDeque<Vec<ObjectId>> = VecDeque::from([Vec::new()]);
    let mut tried = 0_usize;
    while let Some(left_out) = queue.pop_front() {
        if tried == MOST_RETRIES {
            break;
        }
        tried += 1;
        let kept: Vec<Source> = sources
            .iter()
            .filter(|source| !left_out.contains(&source.id))
            .cloned()
            .collect();
        let Some(found) = planner(&kept) else {
            continue;
        };
        let Some(in_the_way) = unfed(&found, &kept) else {
            return Some(fed_last(found, &kept));
        };
        for id in in_the_way {
            let mut next = left_out.clone();
            next.push(id);
            next.sort_unstable();
            if !seen.contains(&next) {
                seen.push(next.clone());
                queue.push_back(next);
            }
        }
    }
    None
}

/// The source of `sources` a step of a plan was taken from.
fn source_of<'s>(sources: &'s [Source], step: &super::Step) -> Option<&'s Source> {
    sources
        .iter()
        .find(|source| source.id == step.source && source.tap == step.tap)
}

/// `None` when each step of `plan` that taps another permanent can be given
/// one the plan does not tap, each its own; else the permanents in the way
/// of a step that cannot: that step's own, and each it could have tapped
/// that another step taps.
fn unfed(plan: &Plan, sources: &[Source]) -> Option<Vec<ObjectId>> {
    let feeding: Vec<(ObjectId, &Fodder)> = plan
        .steps
        .iter()
        .filter_map(|step| {
            let fodder = source_of(sources, step)?.fodder.as_ref()?;
            Some((step.source, fodder))
        })
        .collect();
    if feeding.is_empty() {
        return None;
    }
    // What the plan taps: every step's permanent, but a cost-tapping one
    // whose activation leaves it untapped.
    let tapped: Vec<ObjectId> = plan
        .steps
        .iter()
        .filter(|step| {
            source_of(sources, step)
                .and_then(|source| source.fodder.as_ref())
                .is_none_or(|fodder| fodder.taps_self)
        })
        .map(|step| step.source)
        .collect();
    let mut holder: Vec<(ObjectId, usize)> = Vec::new();
    let mut in_the_way: Vec<ObjectId> = Vec::new();
    for at in 0..feeding.len() {
        let mut visited: Vec<ObjectId> = Vec::new();
        if give(at, &feeding, &tapped, &mut holder, &mut visited) {
            continue;
        }
        let (id, fodder) = feeding[at];
        for blocked in std::iter::once(id).chain(
            fodder
                .candidates
                .iter()
                .copied()
                .filter(|candidate| tapped.contains(candidate)),
        ) {
            if !in_the_way.contains(&blocked) {
                in_the_way.push(blocked);
            }
        }
    }
    (!in_the_way.is_empty()).then_some(in_the_way)
}

/// Kuhn's augmenting step: gives feeding step `at` a permanent of its own,
/// moving an earlier step to another where that frees one.
fn give(
    at: usize,
    feeding: &[(ObjectId, &Fodder)],
    tapped: &[ObjectId],
    holder: &mut Vec<(ObjectId, usize)>,
    visited: &mut Vec<ObjectId>,
) -> bool {
    for &candidate in &feeding[at].1.candidates {
        if tapped.contains(&candidate) || visited.contains(&candidate) {
            continue;
        }
        visited.push(candidate);
        let held = holder
            .iter()
            .position(|&(permanent, _)| permanent == candidate);
        let free = match held {
            None => true,
            Some(slot) => {
                let other = holder[slot].1;
                give(other, feeding, tapped, holder, visited)
            }
        };
        if free {
            match holder
                .iter_mut()
                .find(|(permanent, _)| *permanent == candidate)
            {
                Some(slot) => slot.1 = at,
                None => holder.push((candidate, at)),
            }
            return true;
        }
    }
    false
}

/// `plan` with its cost-tapping steps last, unless a converter's chain
/// orders it.
fn fed_last(mut plan: Plan, sources: &[Source]) -> Plan {
    let chained = plan.steps.iter().any(|step| {
        sources.iter().any(|source| {
            source.id == step.source
                && source
                    .converter
                    .as_ref()
                    .is_some_and(|converter| converter.tap == step.tap)
        })
    });
    if !chained {
        let feeds = |step: &super::Step| {
            source_of(sources, step).is_some_and(|source| source.fodder.is_some())
        };
        // A stable sort: the other steps keep their order, and so do these.
        plan.steps.sort_by_key(feeds);
    }
    plan
}

#[cfg(test)]
mod tests {
    use super::super::{Source, Tap, plan};
    use super::Fodder;
    use baylee_core::ids::ObjectId;
    use baylee_core::mana::{ManaColor, ManaCost};
    use baylee_view::ManaPoolView;

    const URZA: ObjectId = ObjectId::new(1, 0);
    const MOX: ObjectId = ObjectId::new(2, 0);
    const RIVER: ObjectId = ObjectId::new(3, 0);
    const CONSTRUCT: ObjectId = ObjectId::new(4, 0);

    /// Urza's "Tap an untapped artifact you control: Add {U}", with the
    /// artifacts it may tap.
    fn urza(candidates: &[ObjectId]) -> Source {
        Source {
            priced: true,
            fodder: Some(Fodder {
                candidates: candidates.to_vec(),
                taps_self: false,
            }),
            ..Source::fixed(URZA, Tap::Ability(1), ManaColor::Blue)
        }
    }

    fn board(candidates: &[ObjectId]) -> Vec<Source> {
        vec![
            urza(candidates),
            Source::fixed(MOX, Tap::Ability(0), ManaColor::Blue),
            Source::fixed(RIVER, Tap::Intrinsic, ManaColor::Blue),
        ]
    }

    /// The Mox is the only artifact Urza could tap, so the Mox and Urza are
    /// one mana between them: `{2}{U}` is out of reach, `{1}{U}` is not.
    #[test]
    fn urza_and_its_only_artifact_are_one_mana() {
        let pool = ManaPoolView::default();
        assert_eq!(
            plan(&ManaCost::parse("{2}{U}"), &pool, &board(&[MOX])),
            None
        );
        let found = plan(&ManaCost::parse("{1}{U}"), &pool, &board(&[MOX]))
            .expect("two of the three pay {1}{U}");
        assert_eq!(found.taps(), 2);
        assert!(
            !(found.steps.iter().any(|s| s.source == URZA)
                && found.steps.iter().any(|s| s.source == MOX)),
            "never Urza and the Mox together: {found:?}"
        );
    }

    /// A Construct the plan does not tap is Urza's, so three mana stand,
    /// and Urza's tap is sent last.
    #[test]
    fn an_untapped_construct_feeds_urza_and_urza_taps_last() {
        let found = plan(
            &ManaCost::parse("{2}{U}"),
            &ManaPoolView::default(),
            &board(&[MOX, CONSTRUCT]),
        )
        .expect("River, Mox and Urza tapping the Construct");
        assert_eq!(found.taps(), 3);
        assert_eq!(found.steps.last().map(|s| s.source), Some(URZA));
    }

    /// A source with nothing to tap for its cost is no mana at all.
    #[test]
    fn urza_with_nothing_to_tap_makes_nothing() {
        let sources = vec![urza(&[])];
        assert_eq!(
            plan(&ManaCost::parse("{U}"), &ManaPoolView::default(), &sources),
            None
        );
    }
}
