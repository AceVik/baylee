//! The room as the plan sees it, and what this client knows beside it.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_client_core::lobby::Support;
use baylee_client_core::roomplan::{Facts, Kind, Offered};
use std::collections::BTreeMap;

/// The room the host is in.
pub(super) fn table(state: &LobbyState) -> Option<Table> {
    let game = host_game(state)?;
    let mut table = Table::of(game, state.offline.is_some());
    for (chair, seat) in table.chairs.iter_mut().zip(&game.seats) {
        // Only this client knows of a model it is about to seat.
        if chair.kind == Kind::Nobody && state.llm.planned(seat.seat).is_some() {
            chair.kind = Kind::Model;
        }
        // PLATFORM(browser, mobile): a companion pairs on a desktop only.
        #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
        {
            chair.paired = u8::try_from(seat.seat)
                .is_ok_and(|at| state.online_mcp.chair(&game.id, at).is_some());
        }
        if seat.unmanned() {
            chair.decks = Some(aidecks::given(state, game, seat.seat)).filter(|decks| {
                // A set this client cannot name in full stays unknown.
                decks.len() == state.lobby.chair_decks(&game.id, seat.seat).len()
                    && state.lobby.several_decks() == Support::Yes
            });
        }
    }
    Some(table)
}

/// The decks, ban lists and models that can be named here.
pub(super) fn facts(state: &LobbyState) -> Facts {
    let Some(game) = host_game(state) else {
        return Facts::default();
    };
    let lang = state.lobby.lang();
    let mut any = game.clone();
    any.setup.format = baylee_core::preset::TableFormat::Mixed;
    let offered = |deck: &baylee_client_core::lobby::DeckSummary, own| Offered {
        id: deck.id.clone(),
        name: deck.name.clone(),
        own,
        fits: [
            aidecks::refusal(game, deck, lang).is_none(),
            aidecks::refusal(&any, deck, lang).is_none(),
        ],
    };
    let own = state.lobby.decks();
    let mut decks: Vec<Offered> = own.iter().map(|deck| offered(deck, true)).collect();
    for deck in &state.lobby.library().house {
        if !own.iter().any(|own| own.id == deck.id) {
            decks.push(offered(&aidecks::shared(state, deck), false));
        }
    }
    let db = state.lobby.builder();
    let lists = if state.can_use_banlists() {
        db.lists()
            .iter()
            .map(|row| (row.id.clone(), db.list_name(row, lang)))
            .collect()
    } else {
        Vec::new()
    };
    let models = if state.offline.is_some() {
        Vec::new()
    } else {
        state
            .lobby
            .hosted_offer(crate::lobby::parts::local_offset())
            .into_iter()
            .filter(|row| row.available)
            .map(|row| (row.id, row.words))
            .collect()
    };
    Facts {
        decks,
        lists,
        models,
        cards: BTreeMap::new(),
        most: if state.lobby.several_decks() == Support::No {
            1
        } else {
            state.lobby.most_decks()
        },
        seed: 0,
    }
}

/// The card names of an answer as this client's own cards spell them: the
/// ones it knows as permanents, looked up like a name typed by hand.
pub(super) fn cards(state: &LobbyState, steps: &Steps) -> BTreeMap<String, String> {
    use baylee_client_core::lobby::room::StartChange;
    steps
        .steps
        .iter()
        .filter_map(|step| match step {
            Step::Start { cards, .. } => Some(cards),
            _ => None,
        })
        .flatten()
        .filter_map(
            |name| match state.lobby.starting_names(std::slice::from_ref(name))? {
                StartChange::Add(mut found) => Some((name.clone(), found.pop()?)),
                _ => None,
            },
        )
        .collect()
}

/// Where the choice among decks starts: anywhere, it decides no game.
pub(super) fn seed() -> u64 {
    use std::hash::{BuildHasher, RandomState};
    RandomState::new().hash_one(0u8)
}

/// How much is known, so that more of it is noticed without reading it all.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Known([usize; 5]);

impl Known {
    pub(super) fn of(state: &LobbyState) -> Self {
        Self([
            state.lobby.decks().len(),
            state.lobby.library().house.len(),
            state.lobby.builder().lists().len(),
            state.lobby.hosted_offer(0).len(),
            usize::from(state.lobby.several_decks() == Support::Yes) * state.lobby.most_decks(),
        ])
    }
}

/// What was asked for in this room already, one thing after the other.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Reads {
    pool: bool,
    lists: bool,
    decks: bool,
    models: bool,
}

/// The next thing to read before anything can be named: the cards, the ban
/// lists, the server's decks and its models. Each once a room.
pub(super) fn read(state: &mut LobbyState) -> Option<LobbyRequest> {
    if state.lobby.busy() {
        return None;
    }
    let reads = &mut state.room_steps.reads;
    if !std::mem::replace(&mut reads.pool, true) {
        return state.lobby.pool_for_the_table();
    }
    if !std::mem::replace(&mut reads.lists, true) && state.can_use_banlists() {
        return state
            .lobby
            .builder()
            .lists()
            .is_empty()
            .then_some(LobbyRequest::ListBanlists);
    }
    let reads = &mut state.room_steps.reads;
    if !std::mem::replace(&mut reads.decks, true) {
        let library = state.lobby.library();
        if library.house.is_empty() && !library.loading && state.offline.is_none() {
            return state.lobby.browse_house();
        }
        return None;
    }
    let reads = &mut state.room_steps.reads;
    if !std::mem::replace(&mut reads.models, true)
        && state.offline.is_none()
        && !state.lobby.hosted_listed()
    {
        return state.lobby.list_hosted();
    }
    None
}
