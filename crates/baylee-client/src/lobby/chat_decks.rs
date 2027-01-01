//! Read private deck rows without changing the open editor or its save revision.
//! Answers belong to this picker. Closing it drops the receiver.
use super::{LobbyEvent, LobbyRequest, LobbyState, http, offline};
use baylee_client_core::lobby::DeckSummary;
use std::sync::{Mutex, mpsc};

#[derive(Debug, Clone)]
pub(crate) struct Rows {
    pub name: String,
    pub format: String,
    pub cards: Vec<String>,
    pub sideboard: Vec<String>,
    pub commanders: Vec<String>,
}

#[derive(Clone, Debug)]
pub(crate) enum Source {
    Device(Rows),
    Central,
    Gateway,
}

#[derive(Debug, Clone)]
pub(crate) struct Item {
    pub info: DeckSummary,
    pub source: Source,
}

#[derive(Debug)]
pub(crate) enum Reply {
    Listed(Vec<Item>),
    Loaded(Rows),
    Saved,
    Failed,
}

#[derive(Debug)]
pub(crate) struct Waiting(Mutex<mpsc::Receiver<Reply>>);

impl Waiting {
    pub fn poll(&mut self) -> Option<Reply> {
        match self
            .0
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .try_recv()
        {
            Ok(reply) => Some(reply),
            Err(mpsc::TryRecvError::Disconnected) => Some(Reply::Failed),
            Err(mpsc::TryRecvError::Empty) => None,
        }
    }
}

fn receive(event: LobbyEvent) -> Reply {
    match event {
        LobbyEvent::DeckLoaded {
            name,
            format,
            cards,
            sideboard,
            commanders,
            ..
        } => Reply::Loaded(Rows {
            name,
            format,
            cards,
            sideboard,
            commanders,
        }),
        LobbyEvent::Decks(list) => Reply::Listed(
            list.into_iter()
                .map(|info| Item {
                    info,
                    source: Source::Gateway,
                })
                .collect(),
        ),
        LobbyEvent::DeckSaved { .. } => Reply::Saved,
        _ => Reply::Failed,
    }
}

fn gateway(state: &LobbyState, request: LobbyRequest, tx: mpsc::SyncSender<Reply>) {
    let Some(token) = state
        .lobby
        .token()
        .filter(|_| !state.gateway.is_empty() && !state.lobby.offline())
    else {
        return;
    };
    let (request, expect) = http::build(&state.gateway, Some(token), &state.lang, request);
    let lang = state.lobby.lang();
    crate::transport::fetch_limited(request, 4 * 1024 * 1024, move |answer| {
        if let Ok(response) = answer
            && response.ok
        {
            let _ = tx.send(receive(http::decode(lang, expect, &response)));
        }
    });
}

pub(crate) fn scope(state: &LobbyState) -> (u64, u64) {
    (state.gateway_epoch, state.deck_epoch())
}

pub(crate) fn refresh(state: &mut LobbyState, mailbox: &super::Mailbox) {
    super::dispatch(state, mailbox, Some(LobbyRequest::ListDecks));
}

pub(crate) fn list(state: &LobbyState) -> (Vec<Item>, Vec<Waiting>) {
    let mut list = offline::chat_decks();
    let central = state.has_central_account();
    if !state.lobby.offline() {
        list.extend(
            state
                .lobby
                .decks()
                .iter()
                .filter(|d| baylee_protocol::social::valid_uuid(&d.id))
                .cloned()
                .map(|info| Item {
                    info,
                    source: if central {
                        Source::Central
                    } else {
                        Source::Gateway
                    },
                }),
        );
    }
    let ask = state.lobby.token().is_some()
        && !state.lobby.offline()
        && (central || state.lobby.decks().is_empty());
    let mut pending = Vec::new();
    if central
        && !state.lobby.offline()
        && state.lobby.decks().is_empty()
        && let Some(handle) = state.central_handle()
    {
        let (tx, rx) = mpsc::sync_channel(1);
        handle.submit(async move |account| {
            if let Ok(rows) = account.list_decks().await {
                let decks = super::central::decks::summaries(account, rows).await;
                let _ = tx.send(Reply::Listed(
                    decks
                        .into_iter()
                        .map(|info| Item {
                            info,
                            source: Source::Central,
                        })
                        .collect(),
                ));
            }
        });
        pending.push(Waiting(Mutex::new(rx)));
    }
    if ask {
        let (tx, rx) = mpsc::sync_channel(1);
        gateway(state, LobbyRequest::ListDecks, tx);
        pending.push(Waiting(Mutex::new(rx)));
    }
    (list, pending)
}

pub(crate) fn load(state: &LobbyState, item: &Item) -> Waiting {
    let (tx, rx) = mpsc::sync_channel(1);
    let deck_id = item.info.id.clone();
    match &item.source {
        Source::Device(rows) => {
            let _ = tx.send(Reply::Loaded(rows.clone()));
        }
        Source::Central => {
            if let Some(handle) = state.central_handle()
                && let Ok(id) = uuid::Uuid::parse_str(&deck_id)
            {
                handle.submit(async move |account| {
                    if let Ok(deck) = account.load_deck(id).await {
                        let d = deck.draft;
                        let _ = tx.send(Reply::Loaded(Rows {
                            name: d.name,
                            format: d.format,
                            cards: d.cards,
                            sideboard: d.sideboard,
                            commanders: d.commanders,
                        }));
                    }
                });
            }
        }
        Source::Gateway => {
            if baylee_protocol::social::valid_uuid(&deck_id) {
                gateway(state, LobbyRequest::LoadDeck { deck_id }, tx);
            }
        }
    }
    Waiting(Mutex::new(rx))
}

/// A received list always creates a fresh deck. No message can choose an
/// existing deck id or a gateway.
pub(crate) fn save(state: &mut LobbyState, rows: Rows) -> Waiting {
    let (tx, rx) = mpsc::sync_channel(1);
    if state.has_central_account() {
        if let Some(handle) = state.central_handle() {
            handle.submit(async move |account| {
                let draft = baylee_account::decks::DeckDraft {
                    name: rows.name,
                    format: rows.format,
                    cards: rows.cards,
                    sideboard: rows.sideboard,
                    commanders: rows.commanders,
                    ..Default::default()
                };
                if account
                    .save_deck_visit(None, None, draft, true)
                    .await
                    .is_ok()
                {
                    let _ = tx.send(Reply::Saved);
                }
            });
        }
    } else {
        let request = LobbyRequest::SaveDeck {
            deck_id: None,
            name: rows.name,
            cards: rows.cards,
            sideboard: rows.sideboard,
            commanders: rows.commanders,
            format: Some(rows.format),
        };
        if let Some(device) = state.offline.as_mut() {
            let _ = tx.send(receive(device.perform(request, state.lobby.lang())));
        } else {
            gateway(state, request, tx);
        }
    }
    Waiting(Mutex::new(rx))
}
