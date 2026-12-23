//! `Effect::SearchAndReveal`: a search whose finds stay where they are, so
//! that the instructions after it can say who chooses among them.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary
use super::*;
use baylee_cards_dsl::{SearchCount, SearchDistinct};

/// The cards found so far.
#[derive(Clone, Debug)]
pub struct Selection {
    /// The search as begun, or as an opponent took it over.
    pub(super) operation: Box<AwaitingOp>,
    /// Every card that may be found.
    candidates: Vec<ObjectId>,
    count: SearchCount,
    distinct: SearchDistinct,
    reveal: bool,
    /// Whether cards of a stated quality are looked for (CR 701.23b).
    stated: bool,
    prompt: ChoicePrompt,
    found: Vec<ObjectId>,
}

impl Selection {
    pub(super) fn fingerprint(&self) -> u64 {
        crate::state::structural_fingerprint(&(
            self.operation.search_fingerprint(),
            &self.candidates,
            self.count,
            self.distinct,
            self.reveal,
            self.stated,
            self.prompt,
            &self.found,
        ))
    }

    fn player(&self) -> PlayerId {
        match &*self.operation {
            AwaitingOp::SearchLibrary { receiver, .. } => *receiver,
            AwaitingOp::SearchTakeover { agent, .. } => *agent,
            _ => unreachable!("an ordinary search continuation"),
        }
    }
}

/// What follows an answer.
pub(super) enum Step {
    /// Another card is asked for.
    Ask(Pending),
    /// The search was not its own controller's any more.
    TakenOver(Flow),
    /// The finds are known.
    Found,
}

/// What two cards found together may not share.
pub(super) fn trait_of(
    state: &GameState,
    distinct: SearchDistinct,
    card: ObjectId,
) -> Option<(Option<baylee_core::ids::NameRef>, i32)> {
    let card = state.object(card)?.characteristics();
    match distinct {
        SearchDistinct::Nothing => None,
        SearchDistinct::Names => Some((Some(card.name), 0)),
        SearchDistinct::Powers => Some((None, i32::from(card.power.unwrap_or(0)))),
        SearchDistinct::ManaValues => {
            Some((None, i32::try_from(card.mana_value()).unwrap_or(i32::MAX)))
        }
    }
}

#[allow(clippy::too_many_arguments)] // the effect's own fields
pub(super) fn begin(
    state: &mut GameState,
    res: &mut Resolution,
    library: PlayerRel,
    graveyard: bool,
    filter: &'static baylee_cards_dsl::Filter,
    count: SearchCount,
    distinct: SearchDistinct,
    reveal: bool,
) -> Option<Pending> {
    let you = res.controller;
    let library = players_of(library, state, you, res).first().copied()?;
    let find = &baylee_cards_dsl::Find::HAND;
    let question = if graveyard {
        search::begin_mixed_search(state, res, filter, find, false)
    } else {
        search::begin_search(
            state,
            res,
            search::Search {
                library,
                searcher: you,
                filter,
                bound: None,
                finds: core::slice::from_ref(find),
                count: Some(count.most()),
                distinct_names: false,
                split: None,
                optional: true,
            },
        )
    }?;
    let Pending::ChooseCards {
        options, prompt, ..
    } = question
    else {
        unreachable!("a library search asks for cards");
    };
    let selection = Selection {
        operation: Box::new(res.awaiting.take().expect("search continuation")),
        candidates: options,
        count,
        distinct,
        reveal,
        stated: distinct != SearchDistinct::Nothing
            || !matches!(filter, baylee_cards_dsl::Filter::Any),
        prompt,
        found: Vec::new(),
    };
    let (options, min, max) = offer(state, &selection);
    let player = selection.player();
    res.awaiting = Some(AwaitingOp::SearchRevealed(Box::new(selection)));
    Some(Pending::ChooseCards {
        player,
        options,
        min,
        max,
        prompt,
        total: None,
    })
}

/// The cards that go with those found, and how many of them may and must be
/// named at once. Where two of them exclude each other they are asked for one
/// by one, so that no answer can hold both.
fn offer(state: &GameState, selection: &Selection) -> (Vec<ObjectId>, u8, u8) {
    let distinct = selection.distinct;
    let taken: Vec<_> = selection
        .found
        .iter()
        .map(|&card| trait_of(state, distinct, card))
        .collect();
    let mut kinds = Vec::new();
    let options: Vec<ObjectId> = selection
        .candidates
        .iter()
        .copied()
        .filter(|card| !selection.found.contains(card))
        .filter(|&card| {
            let kind = trait_of(state, distinct, card);
            let fits = kind.is_none() || !taken.contains(&kind);
            if fits && (kind.is_none() || !kinds.contains(&kind)) {
                kinds.push(kind);
            }
            fits
        })
        .collect();
    let wanted = usize::from(selection.count.most()).saturating_sub(selection.found.len());
    let most = wanted.min(kinds.len());
    if matches!(selection.count, SearchCount::Exactly(_)) && kinds.len() < wanted {
        // Fewer than that many is none, and there are not that many.
        return (Vec::new(), 0, 0);
    }
    let at_once = if kinds.len() < options.len() {
        most.min(1)
    } else {
        most
    };
    let at_once = u8::try_from(at_once).unwrap_or(u8::MAX);
    let min = if matches!(selection.count, SearchCount::Of(_)) && !selection.stated {
        at_once
    } else {
        0
    };
    (options, min, at_once)
}

pub(super) fn resume(
    state: &mut GameState,
    res: &mut Resolution,
    mut selection: Selection,
    chosen: &[ObjectId],
) -> Step {
    let wanted = usize::from(selection.count.most());
    // Named one by one because two of them exclude each other, or one of
    // "exactly two" so far: neither is the end of the search.
    let one_by_one =
        offer(state, &selection).2 == 1 && wanted.saturating_sub(selection.found.len()) > 1;
    let exactly = matches!(selection.count, SearchCount::Exactly(_));
    selection.found.extend_from_slice(chosen);
    if !chosen.is_empty() && selection.found.len() < wanted && (one_by_one || exactly) {
        let (options, min, max) = offer(state, &selection);
        if max > 0 {
            let player = selection.player();
            let prompt = selection.prompt;
            res.awaiting = Some(AwaitingOp::SearchRevealed(Box::new(selection)));
            return Step::Ask(Pending::ChooseCards {
                player,
                options,
                min,
                max,
                prompt,
                total: None,
            });
        }
    }
    if exactly && selection.found.len() < wanted {
        selection.found.clear();
    }
    if matches!(&*selection.operation, AwaitingOp::SearchTakeover { .. }) {
        res.awaiting = Some(*selection.operation);
        return Step::TakenOver(super::resume::resume_inner(state, res, &selection.found));
    }
    if !selection.found.is_empty() {
        if selection.reveal {
            let player = selection.player();
            state.journal.record(GameEvent::Revealed {
                player,
                cards: selection.found.clone(),
            });
        }
        res.subject.note_captured_ids(&selection.found);
    }
    Step::Found
}
