//! Multi-bucket library search sharing one inspection, shuffle, and takeover.
#[allow(clippy::wildcard_imports)]
use super::*;

/// Gather one distinct card per filter bucket before moving finds together.
#[derive(Clone, Debug)]
pub struct Selection {
    /// Normal placement or Opposition Agent's replacement.
    pub(super) operation: Box<AwaitingOp>,
    inspected: Vec<ObjectId>,
    filters: &'static [&'static baylee_cards_dsl::Filter],
    find: &'static baylee_cards_dsl::Find,
    optional: bool,
    next: usize,
    selected: Vec<(ObjectId, bool)>,
}

impl Selection {
    pub(super) fn fingerprint(&self) -> u64 {
        crate::state::structural_fingerprint(&(
            self.operation.search_fingerprint(),
            &self.inspected,
            self.filters,
            self.find,
            self.optional,
            self.next,
            &self.selected,
        ))
    }
}

pub(super) fn begin(
    state: &mut GameState,
    res: &mut Resolution,
    filters: &'static [&'static baylee_cards_dsl::Filter],
    find: &'static baylee_cards_dsl::Find,
    optional: bool,
) -> Option<Pending> {
    if filters.is_empty() {
        return None;
    }
    let question = search::begin_search(
        state,
        res,
        search::Search {
            library: res.controller,
            searcher: res.controller,
            filter: &baylee_cards_dsl::Filter::Any,
            bound: None,
            finds: core::slice::from_ref(find),
            count: None,
            distinct_names: false,
            split: None,
            optional: true,
        },
    )?;
    let Pending::ChooseCards { .. } = question else {
        unreachable!("library search asks for cards");
    };
    let operation = res.awaiting.take().expect("search continuation");
    let (inspected, player) = match &operation {
        AwaitingOp::SearchLibrary {
            inspected,
            receiver,
            ..
        } => (inspected.clone(), *receiver),
        AwaitingOp::SearchTakeover {
            inspected, agent, ..
        } => (inspected.clone(), *agent),
        _ => unreachable!("ordinary search continuation"),
    };
    let mut selection = Selection {
        operation: Box::new(operation),
        inspected,
        filters,
        find,
        optional,
        next: 0,
        selected: Vec::new(),
    };
    if let Some(pending) = next_pending(state, res, &mut selection) {
        return Some(pending);
    }
    selection.next = selection.filters.len();
    res.awaiting = Some(AwaitingOp::SearchLibraryEach(Box::new(selection)));
    Some(Pending::ChooseCards {
        player,
        options: Vec::new(),
        min: 0,
        max: 0,
        prompt: ChoicePrompt::SearchLibrary,
        total: None,
    })
}

pub(super) fn resume(
    state: &mut GameState,
    res: &mut Resolution,
    mut selection: Selection,
    chosen: &[ObjectId],
) -> Flow {
    if let Some(&card) = chosen.first()
        && let Some(bucket) = selection.next.checked_sub(1)
        && let Some(&filter) = selection.filters.get(bucket)
    {
        let reveal = search::reveals(filter, core::slice::from_ref(selection.find));
        selection.selected.push((card, reveal));
    }
    if let Some(pending) = next_pending(state, res, &mut selection) {
        return Flow::Wait(pending);
    }
    finish(state, res, selection)
}

fn next_pending(
    state: &GameState,
    res: &mut Resolution,
    selection: &mut Selection,
) -> Option<Pending> {
    let player = match &*selection.operation {
        AwaitingOp::SearchLibrary { receiver, .. } => *receiver,
        AwaitingOp::SearchTakeover { agent, .. } => *agent,
        _ => unreachable!("ordinary search continuation"),
    };
    while let Some(&filter) = selection.filters.get(selection.next) {
        selection.next += 1;
        let options: Vec<ObjectId> = selection
            .inspected
            .iter()
            .rev()
            .copied()
            .filter(|&id| {
                !selection.selected.iter().any(|&(picked, _)| picked == id)
                    && search::search_matches(state, res, res.controller, filter, None, id)
            })
            .collect();
        if options.is_empty() {
            continue;
        }
        let min = u8::from(!selection.optional && matches!(filter, baylee_cards_dsl::Filter::Any));
        res.awaiting = Some(AwaitingOp::SearchLibraryEach(Box::new(selection.clone())));
        return Some(Pending::ChooseCards {
            player,
            options,
            min: u32::from(min),
            max: 1,
            prompt: ChoicePrompt::SearchLibrary,
            total: None,
        });
    }
    None
}

fn finish(state: &mut GameState, res: &mut Resolution, selection: Selection) -> Flow {
    let mut operation = *selection.operation;
    if let AwaitingOp::SearchLibrary {
        receiver, reveal, ..
    } = &mut operation
    {
        *reveal = false;
        let revealed: Vec<ObjectId> = selection
            .selected
            .iter()
            .filter_map(|&(card, show)| show.then_some(card))
            .collect();
        if !revealed.is_empty() {
            state.journal.record(GameEvent::Revealed {
                player: *receiver,
                cards: revealed,
            });
        }
    }
    let chosen: Vec<ObjectId> = selection.selected.into_iter().map(|(c, _)| c).collect();
    res.awaiting = Some(operation);
    super::resume::resume_inner(state, res, &chosen)
}
