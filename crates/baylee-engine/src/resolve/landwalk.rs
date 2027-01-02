//! Land subtype choices made during resolution, independent of printed words.
use super::{AwaitingOp, Flow, GameState, Pending, Resolution, run, subjects};
use baylee_cards_dsl::{Duration, Filter, KeywordSet, Modifier, TargetSpec};
use baylee_core::{
    generated::subtypes::land,
    ids::{PlayerId, SubtypeId},
    types::SubtypeSet,
};

/// "Choose a nonbasic land type."
pub(super) fn choose_nonbasic_type(res: &mut Resolution, player: PlayerId) -> Pending {
    res.awaiting = Some(AwaitingOp::ChooseNonbasicLandType);
    Pending::ChooseSubtype {
        player,
        options: SubtypeSet::NONBASIC_LANDS.iter().collect(),
    }
}

fn resume_nonbasic_type(state: &mut GameState, res: &mut Resolution, subtype: SubtypeId) -> Flow {
    let since = state.journal.last_seq();
    res.awaiting = None;
    if SubtypeSet::NONBASIC_LANDS.contains(subtype) {
        res.subject.chosen_subtype = Some(subtype);
    }
    super::finish_choice(state, res, since)
}

const LANDWALKS: [(SubtypeId, KeywordSet); 5] = [
    (land::PLAINS, KeywordSet::PLAINSWALK),
    (land::ISLAND, KeywordSet::ISLANDWALK),
    (land::SWAMP, KeywordSet::SWAMPWALK),
    (land::MOUNTAIN, KeywordSet::MOUNTAINWALK),
    (land::FOREST, KeywordSet::FORESTWALK),
];

pub(super) fn choose(
    state: &GameState,
    res: &mut Resolution,
    target: TargetSpec,
    basic_only: bool,
    lands: &'static Filter,
    duration: Duration,
) -> Pending {
    let targets = if target == TargetSpec::ThisObject {
        subjects::source(state, res).into_iter().collect()
    } else {
        super::life::recipients(state, res, res.controller, target)
            .into_iter()
            .filter_map(|target| {
                let crate::event::DamageTarget::Object(id) = target else {
                    return None;
                };
                subjects::target(state, res, id)
            })
            .collect()
    };
    res.awaiting = Some(AwaitingOp::LandwalkChoice {
        targets,
        lands,
        duration,
    });
    Pending::ChooseSubtype {
        player: res.controller,
        options: if basic_only {
            LANDWALKS.iter().map(|(land, _)| *land).collect()
        } else {
            crate::every_type::land(state.rules_revision)
                .iter()
                .collect()
        },
    }
}

/// Resume a resolution-time subtype choice. The engine validates the offered
/// answer.
///
/// # Panics
/// If the suspended resolution asks for no subtype.
#[must_use]
pub fn resume_with_subtype(
    state: &mut GameState,
    res: &mut Resolution,
    subtype: SubtypeId,
) -> Flow {
    if matches!(res.awaiting, Some(AwaitingOp::ChooseBasicLandType)) {
        return super::wave18c::resume_basic_land(state, res, subtype);
    }
    if matches!(res.awaiting, Some(AwaitingOp::ChooseNonbasicLandType)) {
        return resume_nonbasic_type(state, res, subtype);
    }
    if matches!(res.awaiting, Some(AwaitingOp::ChooseCreatureType { .. })) {
        return super::creature_type::resume(state, res, subtype);
    }
    subjects::begin_resume(state, res);
    let Some(AwaitingOp::LandwalkChoice {
        targets,
        lands,
        duration,
    }) = res.awaiting.take()
    else {
        panic!("subtype answer requires a suspended landwalk choice");
    };
    // A word chosen during resolution is not a word in the printed rules
    // (CR 612.1, 612.3), so the source's text substitutions do not change it.
    if crate::every_type::land(state.rules_revision).contains(subtype) {
        let modifier = if matches!(lands, Filter::Any) {
            LANDWALKS.iter().find(|(land, _)| *land == subtype).map_or(
                Modifier::LandwalkOfSubtype { subtype, lands },
                |(_, keyword)| Modifier::AddKeyword(*keyword),
            )
        } else {
            Modifier::LandwalkOfSubtype { subtype, lands }
        };
        for target in targets {
            if !subjects::on_battlefield(state, target) {
                continue;
            }
            let filter = crate::effects::EffectFilter::object(state, target.object);
            if !state.source_duration_holds(duration, res.source, res.controller, filter) {
                continue;
            }
            let timestamp = state.next_timestamp();
            state.effects.register(crate::effects::ContinuousEffect {
                id: baylee_core::ids::EffectId::new(0),
                source: Some(res.source),
                controller: res.controller,
                origin: crate::effects::EffectOrigin::Resolution,
                layer: modifier.layer(),
                timestamp,
                duration,
                filter,
                modifier,
            });
        }
    }
    res.pc += 1;
    let flow = run(state, res);
    subjects::flush(state, res);
    flow
}
