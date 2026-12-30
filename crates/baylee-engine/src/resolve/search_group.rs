//! APNAP library choices with simultaneous placement (CR 101.4a).
#[allow(clippy::wildcard_imports)]
use super::*;

/// Selections remain in their libraries until every participant has decided.
#[derive(Clone, Debug)]
pub struct Selection {
    /// Current ordinary search, including any controlling opponent.
    pub(super) operation: Box<AwaitingOp>,
    players: Vec<PlayerId>,
    next: usize,
    filter: &'static baylee_cards_dsl::Filter,
    find: &'static baylee_cards_dsl::Find,
    found: Vec<(PlayerId, ObjectId, Option<PlayerId>, baylee_cards_dsl::Find)>,
    /// `Effect::PlayersSearch`: up to that many cards each, and who shuffles
    /// in the end. `None` for the search of one card whose shuffle stands
    /// after another instruction.
    several: Option<Several>,
}

/// See [`Selection::several`].
#[derive(Clone, Debug, Hash)]
struct Several {
    count: u8,
    shuffle: Vec<PlayerId>,
}

impl Selection {
    pub(super) fn fingerprint(&self) -> u64 {
        let group = crate::state::structural_fingerprint(&(
            self.operation.search_fingerprint(),
            &self.players,
            self.next,
            self.filter,
            self.find,
            &self.found,
        ));
        self.several.as_ref().map_or(group, |several| {
            crate::state::structural_fingerprint(&(862_u16, group, several))
        })
    }
}

pub(super) fn begin(
    state: &mut GameState,
    res: &mut Resolution,
    filter: &'static baylee_cards_dsl::Filter,
    find: &'static baylee_cards_dsl::Find,
) -> Option<Pending> {
    let count = state.players.len();
    let players = (0..count)
        .map(|offset| state.apnap_player(offset))
        .filter(|&player| !state.has_left(player))
        .collect();
    next(
        state,
        res,
        Selection {
            // Replaced before this state can be suspended or observed.
            operation: Box::new(AwaitingOp::ChooseNumber),
            players,
            next: 0,
            filter,
            find,
            found: Vec::new(),
            several: None,
        },
    )
}

/// [`baylee_cards_dsl::Effect::PlayersSearch`].
pub(super) fn begin_for(
    state: &mut GameState,
    res: &mut Resolution,
    mut players: Vec<PlayerId>,
    filter: &'static baylee_cards_dsl::Filter,
    count: u8,
    find: &'static baylee_cards_dsl::Find,
    shuffle: baylee_cards_dsl::SearchShuffle,
) -> Option<Pending> {
    players.sort_by_key(|&player| crate::battle::sba::apnap_distance(state, player));
    let named = players.clone();
    players.retain(|&player| search::allowed(state, res, player, player));
    let shuffle = match shuffle {
        baylee_cards_dsl::SearchShuffle::Named => named,
        baylee_cards_dsl::SearchShuffle::Searched => players.clone(),
    };
    next(
        state,
        res,
        Selection {
            // Replaced before this state can be suspended or observed.
            operation: Box::new(AwaitingOp::ChooseNumber),
            players,
            next: 0,
            filter,
            find,
            found: Vec::new(),
            several: Some(Several { count, shuffle }),
        },
    )
}

pub(super) fn resume(
    state: &mut GameState,
    res: &mut Resolution,
    mut selection: Selection,
    chosen: &[ObjectId],
) -> Option<Pending> {
    let (library, agent) = match &*selection.operation {
        AwaitingOp::SearchLibrary { library, .. } => (*library, None),
        AwaitingOp::SearchTakeover { library, agent, .. } => (*library, Some(*agent)),
        _ => unreachable!("group holds one ordinary search"),
    };
    let most = usize::from(selection.several.as_ref().map_or(1, |s| s.count));
    for &card in chosen.iter().take(most) {
        let find = search::resolve_find(state, res, library, *selection.find, card);
        selection.found.push((library, card, agent, find));
    }
    next(state, res, selection)
}

fn next(state: &mut GameState, res: &mut Resolution, mut selection: Selection) -> Option<Pending> {
    while let Some(&player) = selection.players.get(selection.next) {
        selection.next += 1;
        let pending = search::begin_search(
            state,
            res,
            search::Search {
                library: player,
                searcher: player,
                filter: selection.filter,
                finds: core::slice::from_ref(selection.find),
                bound: None,
                count: selection.several.as_ref().map(|s| s.count),
                distinct_names: false,
                split: None,
                optional: false,
            },
        );
        if let Some(pending) = pending {
            selection.operation = Box::new(res.awaiting.take().expect("search continuation"));
            res.awaiting = Some(AwaitingOp::SearchGroup(Box::new(selection)));
            return Some(pending);
        }
    }
    for (player, card, agent, find) in selection.found {
        if state.has_left(player)
            || !state
                .object(card)
                .is_some_and(|o| o.zone == crate::zone::Zone::Library && o.owner == player)
        {
            continue;
        }
        state.begin_team_search(player);
        if let Some(agent) = agent.filter(|&agent| !state.has_left(agent)) {
            let _ = state.move_object(
                card,
                ZoneLocation::Exile(agent),
                ZonePosition::Top,
                Cause::Effect,
            );
            if let Some(object) = state.object_mut(card) {
                object
                    .riders
                    .push(crate::object::Rider::PlayableFromExileFor(agent));
            }
            state.finish_team_search(player);
            continue;
        }
        if search::reveals(selection.filter, core::slice::from_ref(selection.find)) {
            state.journal.record(GameEvent::Revealed {
                player,
                cards: vec![card],
            });
        }
        state.entries.set_putter(player);
        if find.tapped && find.dest == SearchDest::Battlefield {
            state.set_tapped(card, true);
        }
        search::put_found_with_link(state, res, player, card, find);
        state.finish_team_search(player);
        if find.dest == SearchDest::Battlefield {
            if let Some((kind, count)) = find.counter {
                crate::entry::put_counters(state, res.controller, card, kind, count);
            }
            if let Some(reference) = crate::entry::battlefield_reference(state, card) {
                res.subject.found.push(reference);
            }
        }
    }
    for player in selection.several.into_iter().flat_map(|s| s.shuffle) {
        if !state.has_left(player) {
            state.shuffle_library(player);
        }
    }
    None
}
