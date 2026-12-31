//! Several decks for one chair (`docs/protocol/chairs.md` §"Several decks
//! for an AI's chair") out of a private library: the shared shelf's go by
//! id, the account's own are read on Central's worker and lent to the
//! table, all in one request.
use super::{build_with_deck, fail, fetch, play_fields, worn};
use crate::lobby::{LobbyState, Mailbox, Phrase, Reply};
use baylee_client_core::lobby::LobbyRequest;
use uuid::Uuid;

/// One deck of the set, before its rows are read.
enum Named {
    /// The gateway knows it: `GET /decks/shared`.
    Shared(String),
    /// The account's own, at the revision the shelf shows.
    Own(Uuid, u64),
}

/// Which of the decks the gateway knows, and at which revision the others are
/// read; `None` when one is neither.
fn names(
    decks: &[String],
    shared: impl Fn(&String) -> bool,
    revision: impl Fn(Uuid) -> Option<u64>,
) -> Option<Vec<Named>> {
    let name = |id: &String| {
        if shared(id) {
            return Some(Named::Shared(id.clone()));
        }
        let own = Uuid::try_parse(id).ok()?;
        Some(Named::Own(own, revision(own)?))
    };
    decks.iter().map(name).collect()
}

/// The set as the gateway takes it, in the order chosen. One deck that cannot
/// be read keeps the whole set here.
async fn rows(
    named: Vec<Named>,
    mut read: impl AsyncFnMut(Uuid, u64) -> Result<serde_json::Value, baylee_account::Error>,
) -> Result<serde_json::Value, baylee_account::Error> {
    let mut rows = Vec::with_capacity(named.len());
    for one in named {
        rows.push(match one {
            Named::Shared(id) => serde_json::json!({ "deck_id": id }),
            Named::Own(id, revision) => {
                serde_json::json!({ "submitted_deck": read(id, revision).await? })
            }
        });
    }
    Ok(serde_json::Value::Array(rows))
}

/// The set with every deck's rows, back on the lobby's thread.
pub(in crate::lobby) struct Prepared {
    session: worn::Session,
    request: LobbyRequest,
    decks: Result<serde_json::Value, Phrase>,
}

/// Takes a set with one of the account's own decks in it; any other request
/// goes back to its caller.
pub(super) fn resolve(
    state: &mut LobbyState,
    mailbox: &Mailbox,
    request: LobbyRequest,
) -> Option<LobbyRequest> {
    let LobbyRequest::SetChairDecks { decks, .. } = &request else {
        return Some(request);
    };
    let shelf = &state.lobby.library().house;
    let shared = |id: &String| shelf.iter().any(|deck| deck.id == *id);
    if !state.has_central_account() || decks.iter().all(shared) {
        return Some(request);
    }
    if state.submitted_decks_epoch != Some(state.gateway_epoch) || state.lobby.token().is_none() {
        fail(state, Phrase::GatewayDeckSubmissionUnavailable);
        return None;
    }
    let handle = state.central_handle();
    let named = handle
        .as_ref()
        .and_then(|handle| names(decks, shared, |own| handle.listed_deck_revision(own).ok()));
    let (Some(handle), Some(named)) = (handle, named) else {
        fail(state, Phrase::LibraryReadFailed);
        return None;
    };
    let session = worn::Session::new(state, handle.clone());
    let answered = handle.clone();
    let mailbox = mailbox.clone();
    let destination = state.gateway.clone();
    if !handle.submit(async move |account| {
        let decks = rows(named, async |id, revision| {
            let snapshot = account.deck_version(id, revision).await?;
            if snapshot.id != id || snapshot.revision != revision {
                return Err(baylee_account::Error::Rejected);
            }
            play_fields(snapshot.draft, &destination)
        })
        .await
        .map_err(|_| Phrase::LibraryReadFailed);
        let prepared = Prepared {
            session,
            request,
            decks,
        };
        if let Ok(mut queue) = mailbox.0.lock() {
            queue.push(Reply::LibrarySession(
                answered,
                Box::new(Reply::PlayDecks(Box::new(prepared))),
            ));
        }
    }) {
        fail(state, Phrase::LibraryReadFailed);
    }
    None
}

impl Prepared {
    /// Sends the set, if this is still the session it was chosen in.
    pub(in crate::lobby) fn send(self, state: &mut LobbyState, mailbox: &Mailbox) {
        if !self.session.current(state) {
            return;
        }
        let decks = match self.decks {
            Ok(decks) => decks,
            Err(why) => return fail(state, why),
        };
        let (request, expect) = build_with_deck(
            &state.gateway,
            state.lobby.token(),
            &state.lang,
            self.request,
            Some(decks),
        );
        fetch(request, expect, state, mailbox, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lobby::central;
    use baylee_client_core::lobby::{LobbyEvent, Support};
    use bevy::tasks::block_on;

    fn give(decks: &[&str]) -> LobbyRequest {
        LobbyRequest::SetChairDecks {
            game_id: "g1".into(),
            seat: 2,
            decks: decks.iter().map(ToString::to_string).collect(),
        }
    }

    fn sent(decks: Option<serde_json::Value>) -> (String, serde_json::Value) {
        let (wire, _) = build_with_deck(
            "https://home.invalid",
            Some("tok"),
            "en",
            give(&["shelf", "own"]),
            decks,
        );
        assert_eq!(wire.headers.get("Authorization"), Some("Bearer tok"));
        (wire.url, serde_json::from_slice(&wire.body).unwrap())
    }

    /// The gateway's account sends ids. Central's sends the shelf's ids and,
    /// in their place among them, its own decks' rows at the revision the
    /// shelf shows, without the id they have in the private library.
    #[test]
    fn a_set_goes_in_one_request_by_id_or_with_a_private_librarys_rows() {
        let url = "https://home.invalid/lobby/games/g1/chairs/2/decks";
        let by_id = serde_json::json!({"decks": [{"deck_id": "shelf"}, {"deck_id": "own"}]});
        assert_eq!(sent(None), (url.to_owned(), by_id));

        let (one, gone) = (Uuid::now_v7(), Uuid::now_v7());
        let revision = |id: Uuid| (id == one).then_some(7);
        let name = |ids: &[String]| names(ids, |id| id == "shelf", revision);
        let chosen = [one.to_string(), "shelf".into()];
        let named = || name(&chosen).expect("both are known");
        let lent = block_on(rows(named(), async |id, revision| {
            assert_eq!((id, revision), (one, 7));
            Ok(serde_json::json!({"name": "Lantern", "cards": ["1 Island"]}))
        }))
        .unwrap();
        let (_, body) = sent(Some(lent));
        assert_eq!(
            body,
            serde_json::json!({"decks": [
                {"submitted_deck": {"name": "Lantern", "cards": ["1 Island"]}},
                {"deck_id": "shelf"},
            ]})
        );
        assert!(!body.to_string().contains(&one.to_string()));

        let unread = block_on(rows(named(), async |_, _| {
            Err(baylee_account::Error::Rejected)
        }));
        assert!(unread.is_err(), "no set with a deck missing");
        for unknown in [gone.to_string(), "no-id".into()] {
            assert!(name(&[one.to_string(), unknown]).is_none());
        }
    }

    #[test]
    fn a_private_deck_never_leaves_for_a_gateway_that_takes_no_lent_decks() {
        let mut state = LobbyState::default();
        let mailbox = Mailbox::default();
        assert!(
            resolve(&mut state, &mailbox, give(&["own"])).is_some(),
            "an account of the gateway's own sends ids"
        );
        central::restored_for_test(&mut state, Vec::new());
        let _ = state.lobby.apply(LobbyEvent::LoggedIn {
            token: "1".repeat(64),
            username: None,
        });
        assert_eq!(state.lobby.several_decks(), Support::Unknown);
        state.submitted_decks_epoch = None;
        assert!(resolve(&mut state, &mailbox, give(&["own"])).is_none());
        assert!(mailbox.0.lock().unwrap().is_empty(), "nothing was asked");
        let why = Phrase::GatewayDeckSubmissionUnavailable.text(state.lobby.lang());
        assert_eq!(state.lobby.status(), why, "and the player is told");
        assert!(
            resolve(&mut state, &mailbox, give(&[])).is_some(),
            "taking the decks back names none"
        );
    }
}
