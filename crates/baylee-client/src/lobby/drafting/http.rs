//! Draft requests use the established gateway transport. A saved cube is
//! projected to card names and counts before it can leave the library.

use super::super::{
    Lang, LobbyState, Phrase,
    http::{PROBE_TIMEOUT, bearer, gateway_error, json_post},
};
use baylee_cards::draft::{DraftLobby, DraftRequest, DraftRoom, DraftSource, MAX_MAIN};
use std::sync::{Arc, Mutex, Weak};
use uuid::Uuid;

/// Why an answer is none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Fault {
    pub text: String,
    /// Nothing came back at all: the line is down, and nobody refused.
    pub line: bool,
    /// This gateway knows no drafts: every release up to 0.4.4 is one.
    pub absent: bool,
    /// Asked too often.
    pub many: bool,
}

impl Fault {
    pub(super) const fn said(text: String) -> Self {
        Self {
            text,
            line: false,
            absent: false,
            many: false,
        }
    }

    pub(super) const fn silent(text: String) -> Self {
        Self {
            text,
            line: true,
            absent: false,
            many: false,
        }
    }

    pub(super) const fn absent() -> Self {
        Self {
            text: String::new(),
            line: false,
            absent: true,
            many: false,
        }
    }
}

type Answer = Result<DraftLobby, Fault>;
type Slot = Mutex<Option<Answer>>;

/// The status and the bytes of an answer to a plain question, none where
/// nothing came back.
pub(super) type Raw = Arc<Mutex<Option<Option<(u16, Vec<u8>)>>>>;

/// Reads `path` for this session.
pub(super) fn read(state: &LobbyState, path: &str) -> Raw {
    let reply = Raw::default();
    #[cfg(any(test, feature = "dev-control"))]
    if let Some(pod) = super::fixture::standing(state) {
        *reply.lock().expect("a fresh lock") = Some(pod.read(path));
        return reply;
    }
    let request = bearer(
        ehttp::Request::get(format!("{}{path}", state.gateway.trim_end_matches('/'))),
        state.lobby.token(),
    );
    // The desk drops its sole strong reference with the session.
    let slot = Arc::downgrade(&reply);
    crate::transport::fetch(request.with_timeout(Some(PROBE_TIMEOUT)), move |answer| {
        if let Some(reply) = slot.upgrade()
            && let Ok(mut reply) = reply.lock()
        {
            *reply = Some(answer.ok().map(|r| (r.status, r.bytes)));
        }
    });
    reply
}

struct Destination {
    base: String,
    token: zeroize::Zeroizing<String>,
    lang: Lang,
    // The lobby drops its sole strong reference on session or gateway change.
    reply: Weak<Slot>,
}

pub(super) fn send(
    state: &LobbyState,
    request: Option<DraftRequest>,
    cube: Option<String>,
    reply: Arc<Slot>,
) {
    #[cfg(any(test, feature = "dev-control"))]
    if let Some(pod) = super::fixture::standing(state) {
        deliver(&reply, pod.answer(request));
        return;
    }
    let lang = state.lobby.lang();
    let Some(token) = state.lobby.token() else {
        deliver(
            &reply,
            Err(Fault::said(Phrase::SignedOut.text(lang).to_owned())),
        );
        return;
    };
    let target = Destination {
        base: state.gateway.trim_end_matches('/').to_owned(),
        token: zeroize::Zeroizing::new(token.to_owned()),
        lang,
        reply: Arc::downgrade(&reply),
    };
    drop(reply);
    let Some(id) = cube else {
        target.dispatch(request);
        return;
    };
    let Some(id) = valid_id(&id) else {
        return target.unreadable();
    };
    let Some(DraftRequest::Create {
        name,
        seats,
        source: DraftSource::Cube { cards },
        password,
    }) = request
    else {
        return target.unreadable();
    };
    if !cards.is_empty() {
        return target.unreadable();
    }
    let use_cards = move |target: Destination, cards| {
        target.dispatch(Some(DraftRequest::Create {
            name,
            seats,
            source: DraftSource::Cube { cards },
            password,
        }));
    };

    // PLATFORM(browser): an account's decks come with the account code.
    if state.has_central_account() {
        let Some(handle) = state.central_handle() else {
            return target.unreadable();
        };
        let Ok(revision) = handle.listed_deck_revision(id) else {
            return target.unreadable();
        };
        let failed = target.reply.clone();
        if !handle.submit(async move |account| {
            let Ok(snapshot) = account.deck_version(id, revision).await else {
                return target.unreadable();
            };
            if snapshot.id != id || snapshot.revision != revision {
                return target.unreadable();
            }
            let deck = snapshot.draft;
            use_cards(
                target,
                all_rows(deck.cards, deck.sideboard, deck.commanders),
            );
        }) && let Some(reply) = failed.upgrade()
        {
            deliver(
                &reply,
                Err(Fault::said(Phrase::LibraryReadFailed.text(lang).to_owned())),
            );
        }
        return;
    }

    let read = bearer(
        ehttp::Request::get(format!("{}/decks/{id}", target.base)),
        Some(&target.token),
    );
    crate::transport::fetch(read.with_timeout(Some(PROBE_TIMEOUT)), move |answer| {
        let Some(response) = target.response(answer) else {
            return;
        };
        let Some(rows) = saved_rows(id, &response.bytes) else {
            return target.unreadable();
        };
        use_cards(target, rows);
    });
}

fn deliver(reply: &Slot, result: Answer) {
    if let Ok(mut slot) = reply.lock() {
        *slot = Some(result);
    }
}

impl Destination {
    fn finish(&self, result: Answer) {
        if let Some(reply) = self.reply.upgrade() {
            deliver(&reply, result);
        }
    }

    fn unreadable(&self) {
        self.finish(Err(Fault::said(
            Phrase::LibraryReadFailed.text(self.lang).to_owned(),
        )));
    }

    fn response(&self, answer: ehttp::Result<ehttp::Response>) -> Option<ehttp::Response> {
        match answer {
            Ok(response) if response.ok => return Some(response),
            Ok(response) => self.finish(Err(Fault {
                many: response.status == 429,
                ..Fault::said(gateway_error(self.lang, &response))
            })),
            Err(_) => self.finish(Err(Fault::silent(
                Phrase::GatewayUnreachable.text(self.lang).to_owned(),
            ))),
        }
        None
    }

    fn dispatch(self, mut request: Option<DraftRequest>) {
        if let Some(DraftRequest::Create {
            source: DraftSource::Cube { cards },
            ..
        }) = &mut request
        {
            let Some(clean) = cube_rows(cards) else {
                return self.unreadable();
            };
            *cards = clean;
        }
        let url = format!("{}/lobby/draft", self.base);
        let reading = request.is_none();
        let request = match request {
            None => ehttp::Request::get(url),
            Some(body) => json_post(&url, &serde_json::json!(body)),
        };
        // A slow library response must not start a table after sign-out.
        let Some(_current) = self.reply.upgrade() else {
            return;
        };
        let signed = bearer(request.with_timeout(Some(PROBE_TIMEOUT)), Some(&self.token));
        crate::transport::fetch(signed, move |answer| {
            if reading && answer.as_ref().is_ok_and(|said| said.status == 404) {
                return self.finish(Err(Fault::absent()));
            }
            let Some(response) = self.response(answer) else {
                return;
            };
            let result = read_lobby(&response.bytes)
                .ok_or_else(|| Fault::said(Phrase::DraftNewer.text(self.lang).to_owned()));
            self.finish(result);
        });
    }
}

fn valid_id(id: &str) -> Option<Uuid> {
    Uuid::try_parse(id)
        .ok()
        .filter(|id| id.get_version_num() == 7 && id.get_variant() == uuid::Variant::RFC4122)
}

fn all_rows(
    mut cards: Vec<String>,
    sideboard: Vec<String>,
    commanders: Vec<String>,
) -> Vec<String> {
    cards.extend(sideboard);
    cards.extend(commanders);
    cards
}

fn saved_rows(expected: Uuid, bytes: &[u8]) -> Option<Vec<String>> {
    #[derive(serde::Deserialize)]
    struct Deck {
        id: Uuid,
        cards: Vec<String>,
        #[serde(default)]
        sideboard: Vec<String>,
        #[serde(default)]
        commanders: Vec<String>,
    }
    let deck: Deck = serde_json::from_slice(bytes).ok()?;
    (deck.id == expected).then(|| all_rows(deck.cards, deck.sideboard, deck.commanders))
}

fn cube_rows(rows: &[String]) -> Option<Vec<String>> {
    use baylee_cards::decks::by_name;
    use baylee_core::deckrow;
    if rows.len() > 1000 {
        return None;
    }
    rows.iter()
        .map(|row| row.trim())
        .filter(|row| !row.is_empty())
        .map(|line| {
            if by_name(line).is_some() {
                return Some(line.to_owned());
            }
            let row = deckrow::parse(line).ok()?;
            by_name(&row.name)?;
            if row.print.choices != baylee_core::card_metadata::DeckChoices::default() {
                return None;
            }
            Some(deckrow::Row::plain(row.count, row.name).to_string())
        })
        .collect()
}

fn sealed(room: &DraftRoom) -> bool {
    room.product
        .as_ref()
        .is_some_and(|p| p.kind == baylee_cards::draft::ProductKind::Sealed)
}

fn valid_room(room: &DraftRoom) -> bool {
    valid_id(&room.id).is_some()
        && (2..=8).contains(&room.seats)
        && (room.seats.is_multiple_of(2) || sealed(room))
        && (1..=room.seats).contains(&room.players.len())
        && room.name.len() <= 240
        && room.players.iter().all(|p| p.len() <= 256)
        && room.product.as_ref().is_none_or(|product| {
            product.set.as_ref().is_none_or(|set| set.len() <= 5)
                && product.name.as_ref().is_none_or(|name| name.len() <= 240)
        })
}

/// Reject out-of-range seats and cards before they can become UI indices,
/// and game identifiers before the lobby uses them in a seat request path.
fn read_lobby(bytes: &[u8]) -> Option<DraftLobby> {
    if bytes.len() > 512 * 1024 {
        return None;
    }
    let lobby: DraftLobby = serde_json::from_slice(bytes).ok()?;
    if lobby.rooms.len() > 128 || !lobby.rooms.iter().all(valid_room) {
        return None;
    }
    if let Some(table) = &lobby.current {
        let n = table.room.seats;
        if !valid_room(&table.room)
            || table.rounds != n.next_multiple_of(2) - 1
            || !(1..=table.rounds).contains(&table.round)
            || table.opponent.is_some_and(|i| i >= n)
            || table
                .game_id
                .as_deref()
                .is_some_and(|id| valid_id(id).is_none())
        {
            return None;
        }
        if let Some(view) = &table.view
            && (table.room.players.len() != n
                || view.seats != n
                || view.seat >= n
                || view.ready.len() != n
                || !(1..=6).contains(&view.rounds)
                || !(1..=view.rounds).contains(&view.round)
                || if sealed(&table.room) {
                    view.pick != 0
                        || !view.pack.is_empty()
                        || view.rounds != 6
                        || view.phase == baylee_cards::draft::DraftPhase::Picking
                } else {
                    !(1..=20).contains(&view.pick)
                }
                || view.pack.len() > 20
                || view.pool.len() > 120
                || view.main.len() > MAX_MAIN
                || view
                    .pack
                    .iter()
                    .chain(&view.pool)
                    .chain(&view.main)
                    .chain(&view.basics)
                    .any(|&card| baylee_cards::by_index(card).is_none()))
        {
            return None;
        }
    }
    Some(lobby)
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_cards::draft::DraftTable;
    use baylee_draft::Draft;

    #[test]
    fn only_known_card_names_and_counts_leave_the_selected_revision() {
        let id = Uuid::now_v7();
        let body = serde_json::to_vec(&serde_json::json!({
            "id": id, "description": "private", "name": "other name",
            "cards": ["3 Forest (M11) 249 *F* # private notes", " "],
            "sideboard": ["2 Island # sideboarding"], "commanders": ["Sol Ring"]
        }))
        .unwrap();
        assert!(saved_rows(Uuid::now_v7(), &body).is_none());
        let rows = saved_rows(id, &body).unwrap();
        assert_eq!(
            cube_rows(&rows).unwrap(),
            ["3 Forest", "2 Island", "Sol Ring"]
        );
        assert!(cube_rows(&["1 private group label".to_owned()]).is_none());
        assert!(cube_rows(&["1 Cryptic Spires circles=WU".to_owned()]).is_none());
        assert!(valid_id("../other/path").is_none());
    }

    #[test]
    fn a_sealed_deal_has_no_pick_and_can_rotate_past_an_empty_chair() {
        let set = baylee_draft::draft_sets(|_| true)
            .sets
            .into_iter()
            .find(baylee_cards::draft::DraftSet::full_size)
            .unwrap();
        let source = DraftSource::Sealed { set: set.code };
        let draft = Draft::new(&source, vec![false, true, true], 7).unwrap();
        let mut table = DraftTable {
            room: DraftRoom {
                id: Uuid::now_v7().to_string(),
                name: "Friday".to_owned(),
                seats: 3,
                players: vec!["Ada".to_owned(), "AI".to_owned(), "AI".to_owned()],
                product: Some(draft.product(&source)),
                locked: false,
            },
            view: draft.view(0),
            host: true,
            game_id: None,
            seconds_left: Some(599),
            round: 1,
            rounds: 3,
            opponent: None,
            waiting: false,
            done: false,
        };
        let read = |current: &DraftTable| {
            read_lobby(
                &serde_json::to_vec(&serde_json::json!({"rooms":[], "current":current})).unwrap(),
            )
        };
        assert_eq!(read(&table).unwrap().current.as_ref(), Some(&table));
        table.room.product = None;
        assert!(read(&table).is_none());
    }

    #[test]
    fn only_valid_seat_and_game_references_reach_the_lobby() {
        let view = Draft::new(&DraftSource::Baylee { set: None }, vec![false, true], 7)
            .expect("a deal")
            .view(0);
        let mut table = DraftTable {
            room: DraftRoom {
                id: Uuid::now_v7().to_string(),
                name: "Friday".to_owned(),
                seats: 2,
                players: vec!["Ada".to_owned(), "AI".to_owned()],
                product: None,
                locked: false,
            },
            view,
            host: true,
            game_id: None,
            seconds_left: Some(59),
            round: 1,
            rounds: 1,
            opponent: None,
            waiting: false,
            done: false,
        };
        let read = |current: &DraftTable| {
            read_lobby(
                &serde_json::to_vec(&serde_json::json!({
                    "rooms":[], "current":current
                }))
                .unwrap(),
            )
        };
        assert_eq!(read(&table).unwrap().current.as_ref(), Some(&table));
        table.game_id = Some("../../decks".to_owned());
        assert!(read(&table).is_none());
        table.game_id = None;
        table.view.as_mut().unwrap().seat = 2;
        assert!(read(&table).is_none());
        table.room.seats = 0;
        assert!(read(&table).is_none());
    }
}
