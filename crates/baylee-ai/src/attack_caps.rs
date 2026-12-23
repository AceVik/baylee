//! "No more than N creatures can attack you / this planeswalker each combat"
//! and "no more than N creatures can attack each combat" (CR 508.1c), kept by
//! the house AI.
//!
//! The question names who may attack and what each may attack; how many may do
//! it together it does not. The engine refuses a declaration with too many, so
//! what the AI chose is brought under the caps before it answers.

use baylee_cards_dsl::{AbilityDef, Condition, Filter, Modifier, StaticAbility, StaticRule};
use baylee_core::ids::{Defender, ObjectId};
use baylee_core::types::TypeSet;
use baylee_engine::choice::AttackLimit;
use baylee_view::{PlayerView, PublicObject};

/// The caps the permanents in `view` print.
struct Caps {
    together: usize,
    at: Vec<(Defender, usize)>,
}

fn holds(
    agent: &crate::HeuristicAgent,
    view: &PlayerView,
    source: &PublicObject,
    said: &StaticAbility,
) -> bool {
    match said.condition {
        // Whatever cannot be read off the table is taken to hold: too few
        // attackers are a legal answer.
        Some(Condition::SourceMatches(filter)) => names(agent, view, source, filter, source),
        _ => true,
    }
}

fn names(
    agent: &crate::HeuristicAgent,
    view: &PlayerView,
    source: &PublicObject,
    filter: &Filter,
    object: &PublicObject,
) -> bool {
    let zone = baylee_cards_dsl::ZoneRef::Battlefield;
    agent.filter_matches(filter, view, object, zone, Some(source.id)) != Some(false)
}

fn caps_in_view(agent: &crate::HeuristicAgent, view: &PlayerView) -> Caps {
    let mut caps = Caps {
        together: usize::MAX,
        at: Vec::new(),
    };
    let working = view.battlefield.iter().filter(|perm| {
        !perm.status.is_phased_out()
            && !perm.status.has_no_abilities()
            && !perm.status.is_face_down()
    });
    for source in working {
        for ability in crate::activate::printed_list(source) {
            let AbilityDef::Static(said) = ability else {
                continue;
            };
            let rule = match said.modifier {
                Modifier::GrantStatic { modifier, .. } => *modifier,
                other => other,
            };
            match rule {
                Modifier::MaxAttackersPerCombat(n) if holds(agent, view, source, said) => {
                    caps.together = caps.together.min(usize::from(n));
                }
                Modifier::Rule(StaticRule::YouAreAttackedByAtMost(n))
                    if holds(agent, view, source, said) =>
                {
                    caps.at
                        .push((Defender::Player(source.controller), usize::from(n)));
                }
                Modifier::Rule(StaticRule::AttackedByAtMost(n))
                    if holds(agent, view, source, said) =>
                {
                    let named = view.battlefield.iter().filter(|perm| {
                        perm.types.contains(TypeSet::PLANESWALKER)
                            && names(agent, view, source, &said.filter, perm)
                    });
                    caps.at.extend(
                        named.map(|perm| (Defender::Planeswalker(perm.id), usize::from(n))),
                    );
                }
                _ => {}
            }
        }
    }
    caps
}

/// `chosen` with no more attackers than the caps in play allow: what must
/// attack stays first, at another defender where its own is full; what else is
/// too many stays home.
pub(crate) fn keep(
    agent: &crate::HeuristicAgent,
    view: &PlayerView,
    chosen: Vec<(ObjectId, Defender)>,
    required: &[ObjectId],
    limits: &[AttackLimit],
    defenders: &[Defender],
) -> Vec<(ObjectId, Defender)> {
    if chosen.len() < 2 {
        return chosen;
    }
    let caps = caps_in_view(agent, view);
    if caps.at.is_empty() && caps.together >= chosen.len() {
        return chosen;
    }
    let (first, rest): (Vec<_>, Vec<_>) = chosen
        .into_iter()
        .partition(|(creature, _)| required.contains(creature));
    let must = first.len();
    let mut kept: Vec<(ObjectId, Defender)> = Vec::new();
    for (at, (creature, wanted)) in first.into_iter().chain(rest).enumerate() {
        if kept.len() >= caps.together {
            break;
        }
        let open = |defender: Defender| {
            let there = kept.iter().filter(|(_, d)| *d == defender).count();
            caps.at
                .iter()
                .all(|&(capped, count)| capped != defender || there < count)
        };
        let place = if open(wanted) {
            Some(wanted)
        } else if at < must {
            limits
                .iter()
                .find(|limit| limit.creature == creature)
                .map_or(defenders, |limit| limit.defenders.as_slice())
                .iter()
                .copied()
                .find(|&d| open(d))
        } else {
            None
        };
        kept.extend(place.map(|defender| (creature, defender)));
    }
    kept
}
