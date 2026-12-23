//! Time travel (CR 701.56a): for each permanent you control with a time
//! counter on it and each suspended card you own in exile with one, you may
//! add a time counter or remove one.
//!
//! Two questions, neither of which has to be answered with anything: what
//! gets one more, then which of the others lose one. Both are choices about
//! public objects, so nothing is learned between them, and no counter moves
//! before the last answer. The card whose last one went is cast by the
//! journal's own reader (CR 702.62a), as it is after any other effect.
use super::{AwaitingOp, ChoicePrompt, GameState, ObjectId, Pending, Resolution};
use baylee_cards_dsl::CounterKind;
use baylee_core::ids::DamageSourceRef;

/// A time travel waiting on its next answer.
#[derive(Clone, Hash, Debug)]
pub struct Journey {
    /// Everything it is about, and what of it has not been asked about yet
    /// in this round of questions.
    objects: Vec<DamageSourceRef>,
    next: usize,
    /// Those that get a counter, and those that lose one.
    onward: Vec<DamageSourceRef>,
    back: Vec<DamageSourceRef>,
    /// Whether the questions are about losing one.
    removing: bool,
}

pub(super) fn start(state: &mut GameState, res: &mut Resolution) -> Option<Pending> {
    let you = res.controller;
    let mut objects: Vec<ObjectId> = state
        .battlefield_seen()
        .filter(|&id| state.object(id).is_some_and(|o| o.controller == you))
        .collect();
    objects.extend(
        state
            .zones
            .list(crate::zone::ZoneLocation::Exile(you))
            .iter()
            .copied()
            .filter(|&id| has_suspend(state, id)),
    );
    let objects = objects
        .into_iter()
        .filter(|&id| {
            state
                .object(id)
                .is_some_and(|o| o.counters.get(CounterKind::Time) > 0)
        })
        .filter_map(|id| state.source_identity(id))
        .collect();
    let journey = Journey {
        objects,
        next: 0,
        onward: Vec::new(),
        back: Vec::new(),
        removing: false,
    };
    advance(state, res, journey)
}

/// Whether a card in exile has suspend, printed on its face or given to it
/// (CR 702.62b). A face-down card shows none (CR 708.2).
fn has_suspend(state: &GameState, id: ObjectId) -> bool {
    state.object(id).is_some_and(|o| {
        o.riders.contains(&crate::object::Rider::Suspend)
            || (!o.status.contains(crate::object::Status::FACE_DOWN)
                && o.abilities(state.bases.as_ref())
                    .iter()
                    .any(|a| matches!(a, baylee_cards_dsl::AbilityDef::Suspend { .. })))
    })
}

/// The next answer, on [`AwaitingOp::TimeTravel`].
pub(super) fn resume(
    state: &mut GameState,
    res: &mut Resolution,
    mut journey: Journey,
    chosen: &[ObjectId],
) -> Option<Pending> {
    let end = page_end(&journey);
    let picked = journey.objects[journey.next..end]
        .iter()
        .filter(|r| chosen.contains(&r.object))
        .copied();
    if journey.removing {
        journey.back.extend(picked);
    } else {
        journey.onward.extend(picked);
    }
    journey.next = end;
    advance(state, res, journey)
}

fn page_end(journey: &Journey) -> usize {
    (journey.next + usize::from(u8::MAX)).min(journey.objects.len())
}

fn advance(state: &mut GameState, res: &mut Resolution, mut journey: Journey) -> Option<Pending> {
    if journey.next >= journey.objects.len() && !journey.removing {
        let onward = std::mem::take(&mut journey.onward);
        journey.objects.retain(|r| !onward.contains(r));
        journey.onward = onward;
        journey.next = 0;
        journey.removing = true;
    }
    if journey.next < journey.objects.len() {
        let options: Vec<ObjectId> = journey.objects[journey.next..page_end(&journey)]
            .iter()
            .map(|r| r.object)
            .collect();
        let max = u8::try_from(options.len()).expect("bounded choice page");
        let prompt = if journey.removing {
            ChoicePrompt::CostRemoveCounter
        } else {
            ChoicePrompt::TappedForCounters {
                kind: CounterKind::Time,
            }
        };
        res.awaiting = Some(AwaitingOp::TimeTravel(Box::new(journey)));
        return Some(Pending::ChooseCards {
            player: res.controller,
            options,
            min: 0,
            max,
            prompt,
            total: None,
        });
    }
    let you = res.controller;
    let still = |state: &GameState, r: DamageSourceRef| {
        state
            .object(r.object)
            .is_some_and(|o| o.version == r.version)
    };
    for r in journey.onward {
        if still(state, r) {
            crate::replacement::put_counters_by(state, you, r.object, CounterKind::Time, 1);
        }
    }
    for r in journey.back {
        if still(state, r) {
            crate::replacement::remove_counters_by(
                state,
                r.object,
                CounterKind::Time,
                1,
                Some(you),
            );
        }
    }
    None
}
