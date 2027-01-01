//! Named visits are a separate admission to the ordinary public stream.
//! A Central player authorizes one viewer at a time over their own socket.
//! A visit ends with the player's permission ([`visit`]).
use super::{person, tag_number, uid};
use crate::{ErrorBody, Json, Shared, StatusCode, err, lobby::LobbyGame, store::Session};
use baylee_db::social as db;
use baylee_protocol::social::{Down, Status};
use parking_lot::Mutex;
use std::{collections::BTreeMap, time::Duration};
use tokio::{sync::oneshot, time::Instant};
use uuid::Uuid;

mod ranked;
pub(super) use ranked::RankedOffer;
pub(crate) use ranked::ranked_duel;

/// The ordinary spectator door, also used for public presence and rematches.
pub(crate) fn open(game: &LobbyGame) -> bool {
    game.state == crate::LobbyState::Playing
        && game.allow_spectators
        && game.password_hash.is_none()
        && game.public_in_lobby()
}

pub(super) async fn offer(
    state: &Shared,
    live: &crate::sessions::Live,
    id: &str,
    previous: Option<String>,
) -> Option<Down> {
    if previous.is_none()
        && let Some(binding) = ranked::here(state, id)
    {
        return ranked::offer(state, live, id, binding).await;
    }
    room_offer(state, live.account(), id, previous)
}

fn room_offer(state: &Shared, account: &str, id: &str, previous: Option<String>) -> Option<Down> {
    let lobby = state.lobby.lock();
    let game = lobby.games.get(id)?;
    if let Some(parent) = &previous {
        if game.parent.as_ref() != Some(parent) {
            return None;
        }
    } else {
        game.resumable_seat(account)?;
    }
    open(game).then(|| Down::WatchOffer {
        game: id.into(),
        previous,
        name: game.name.clone(),
        seats: u8::try_from(game.seats.len()).unwrap_or_default(),
    })
}

/// How long the seated client has to answer. Every refusal of a Central visit
/// takes this long, so its pace does not say who blocked whom.
const ANSWER: Duration = Duration::from_secs(6);

/// How often a running visit is checked against the player's permission.
const CHECK: Duration = Duration::from_secs(2);

/// When to ask Central's seat about the friendship again.
const RENEW: Duration = Duration::from_secs(60);

struct Pending {
    player: String,
    viewer: String,
    reply: oneshot::Sender<bool>,
}

#[derive(Default)]
pub(crate) struct Requests(Mutex<BTreeMap<String, Pending>>);

impl Requests {
    pub(super) fn answer(&self, player: &str, request: &str, allow: bool) {
        let mut pending = self.0.lock();
        if pending.get(request).is_some_and(|p| p.player == player)
            && let Some(p) = pending.remove(request)
        {
            let _ = p.reply.send(allow);
        }
    }

    /// Only a reply from the seat can say no. A busy queue or a lost
    /// connection leaves an existing visit alone.
    async fn ask(
        &self,
        social: &super::Social,
        player: &str,
        game: &str,
        viewer: &str,
    ) -> Option<bool> {
        let request = Uuid::now_v7().to_string();
        let (reply, answer) = oneshot::channel();
        {
            let mut pending = self.0.lock();
            pending.retain(|_, p| !p.reply.is_closed());
            // One question at a time from each viewer: a stranger who asks
            // without end must not keep a friend from being asked about.
            let asked = || pending.values().filter(|p| p.player == player);
            if pending.len() >= 256 || asked().count() >= 4 || asked().any(|p| p.viewer == viewer) {
                return None;
            }
            pending.insert(
                request.clone(),
                Pending {
                    player: player.into(),
                    viewer: viewer.into(),
                    reply,
                },
            );
        }
        social.push(
            player,
            &Down::WatchAsk {
                request: request.clone(),
                game: game.into(),
                tag: viewer.into(),
            },
        );
        let allowed = tokio::time::timeout(ANSWER, answer)
            .await
            .ok()
            .and_then(Result::ok);
        self.0.lock().remove(&request);
        allowed
    }
}

fn permitted(settings: db::Settings, relation: db::Relation, central: bool) -> bool {
    settings.share_table
        && settings.friend_watch
        && !relation.blocked
        && !relation.blocks_me
        && (central || relation.friend)
}

/// A gateway's fallback tag is never evidence about Central's contacts.
fn signed_tag(book: &crate::sessions::Book, key: &[u8], account: &str) -> Option<i32> {
    let live = book.get(key, crate::sessions::now())?;
    if live.account() != account {
        return None;
    }
    live.signed()?.contact_tag
}

/// Tells the player who came, then waits until the visit may not go on. For a
/// spectator who came through the ordinary door (no `arrival`) it never ends.
pub(crate) async fn visit(
    state: &Shared,
    game: &str,
    arrival: Option<(String, String)>,
    viewer: Option<&str>,
    live: &crate::sessions::Live,
) {
    let (Some((player, tag)), Some(viewer)) = (arrival, viewer) else {
        return std::future::pending().await;
    };
    state.social.push(
        &player,
        &Down::Watching {
            game: game.to_owned(),
            tag: tag.clone(),
        },
    );
    let binding = ranked::here(state, game);
    let local_checks = async {
        while stands(state, &player, viewer, live.is_central())
            && binding.is_none_or(|b| ranked::current(state, game, b, &player).is_some())
        {
            tokio::time::sleep(CHECK).await;
        }
    };
    tokio::select! {
        () = local_checks => (),
        () = until_refused(&state.social, &player, game, &tag), if live.is_central() => (),
        () = ranked::until_refused(state, game, binding, &player, live) => (),
    }
}

/// Keep the two-second checks and the public stream running during a read.
pub(super) async fn until_refused(social: &super::Social, player: &str, game: &str, tag: &str) {
    let mut timer = tokio::time::interval_at(Instant::now() + RENEW, RENEW);
    timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        timer.tick().await;
        if social.visits.ask(social, player, game, tag).await == Some(false) {
            return;
        }
    }
}

/// Whether a visit that was let in may go on. A player with no chat socket
/// open at this moment has withdrawn nothing.
fn stands(state: &Shared, player: &str, viewer: &str, central: bool) -> bool {
    state.social.hub.lock().online.get(player).is_none_or(|p| {
        p.status != Status::Invisible
            && p.sharing.is_none_or(|(share, allow)| share && allow)
            && (central || p.friends.contains_key(viewer))
    })
}

/// Called for the ticket and again at upgrade. A viewer cannot nominate
/// themselves as a friend. Only the session supplies the viewer's identity.
///
/// A refusal at a Central account's game says the same after the same time
/// whatever its reason was.
pub(crate) async fn authorize(
    state: &Shared,
    session: &Session,
    game: &str,
    tag: &str,
) -> Result<(String, String), (StatusCode, Json<ErrorBody>)> {
    let began = Instant::now();
    let answer = tokio::time::timeout_at(began + ANSWER, decide(state, session, game, tag))
        .await
        .unwrap_or_else(|_| Err(deny()));
    if session.central && matches!(answer, Err((StatusCode::FORBIDDEN, _))) {
        tokio::time::sleep_until(began + ANSWER).await;
    }
    answer
}

fn deny() -> (StatusCode, Json<ErrorBody>) {
    err(
        StatusCode::FORBIDDEN,
        "this table does not allow spectators",
    )
}

fn room_seat(state: &Shared, session: &Session, game: &str, player: &str, tag: i32) -> Option<()> {
    let binding = {
        let lobby = state.lobby.lock();
        let table = lobby.games.get(game)?;
        let seat = table.resumable_seat(player)?;
        if !open(table) || table.resumable_seat(&session.account_id).is_some() {
            return None;
        }
        table.seats.get(seat)?.central_session.clone()
    };
    match (binding, session.central) {
        (None, false) => Some(()),
        (Some(key), true) if signed_tag(&state.sessions, &key, player) == Some(tag) => Some(()),
        _ => None,
    }
}

async fn decide(
    state: &Shared,
    session: &Session,
    game: &str,
    tag: &str,
) -> Result<(String, String), (StatusCode, Json<ErrorBody>)> {
    let unavailable = |_| err(StatusCode::SERVICE_UNAVAILABLE, "account store unavailable");
    if session.guest || !state.social.on() {
        return Err(deny());
    }
    let viewer_id = uid(&session.account_id).ok_or_else(deny)?;
    let target = db::who_by_tag(&state.db, tag_number(tag).ok_or_else(deny)?)
        .await
        .map_err(unavailable)?
        .ok_or_else(deny)?;
    let player = target.id.to_string();
    if target.guest || target.id == viewer_id || person(&target).tag != tag {
        return Err(deny());
    }
    let ranked = ranked::here(state, game);
    let current = || {
        if let Some(binding) = ranked {
            let (_, signed) = ranked::current(state, game, binding, &player)?;
            return (session.central && signed == target.tag).then_some(());
        }
        room_seat(state, session, game, &player, target.tag)
    };
    current().ok_or_else(deny)?;
    let viewer = if session.central {
        let tag =
            signed_tag(&state.sessions, &session.key, &session.account_id).ok_or_else(deny)?;
        crate::handle::tag_text(tag)
    } else {
        db::who_by_ids(&state.db, &[viewer_id])
            .await
            .map_err(unavailable)?
            .first()
            .map(|who| person(who).tag)
            .ok_or_else(deny)?
    };
    let relation = db::relation(&state.db, viewer_id, target.id)
        .await
        .map_err(unavailable)?;
    let settings = db::settings_of(&state.db, &[target.id])
        .await
        .map_err(unavailable)?
        .first()
        .map(|(_, settings)| *settings)
        .ok_or_else(deny)?;
    let sharing = || {
        state
            .social
            .online_account(&player)
            .is_some_and(|p| p.status != Status::Invisible && p.share_table && p.friend_watch)
    };
    if !permitted(settings, relation, session.central) {
        return Err(deny());
    }
    if session.central
        && !state.social.answers_visits(&player)
        && state
            .social
            .online_account(&player)
            .is_some_and(|p| p.status != Status::Invisible)
    {
        // Only a public table may fall back to an ordinary ticket.
        return Err(err(
            StatusCode::UNPROCESSABLE_ENTITY,
            "this player's client knows no named visits",
        ));
    }
    if !sharing() {
        return Err(deny());
    }
    if let Some(binding) = ranked
        && !ranked::allowed(state, game, binding, &player, &session.key).await
    {
        return Err(deny());
    }
    if session.central {
        let visits = &state.social.visits;
        if visits.ask(&state.social, &player, game, &viewer).await != Some(true) || !sharing() {
            return Err(deny());
        }
    }
    current().ok_or_else(deny)?;
    Ok((player, viewer))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn friend_watch_requires_the_tag_signed_for_this_session() {
        use crate::sessions::{Book, Signed, now};
        let book = Book::default();
        let mut signed = Signed::new([1; 16], false, None);
        signed.contact_tag = Some(42);
        let key = vec![3; 32];
        let _ = book
            .open(key.clone(), "player", now() + 60, now(), signed)
            .unwrap();
        assert_eq!(signed_tag(&book, &key, "player"), Some(42));
        assert_eq!(signed_tag(&book, &key, "stranger"), None);
        assert_eq!(signed_tag(&book, &[4; 32], "player"), None);
    }

    #[test]
    fn only_a_current_friend_with_both_permissions_can_follow() {
        let mut settings = db::Settings {
            whispers_from: 0,
            requests_open: true,
            share_table: true,
            friend_watch: true,
        };
        let mut relation = db::Relation::default();
        assert!(!permitted(settings, relation, false));
        relation.friend = true;
        assert!(permitted(settings, relation, false));
        for central in [false, true] {
            relation.blocked = true;
            assert!(!permitted(settings, relation, central));
            relation.blocked = false;
            relation.blocks_me = true;
            assert!(!permitted(settings, relation, central));
            relation.blocks_me = false;
            settings.friend_watch = false;
            assert!(!permitted(settings, relation, central));
            settings.friend_watch = true;
            settings.share_table = false;
            assert!(!permitted(settings, relation, central));
            settings.share_table = true;
        }
        relation.friend = false;
        assert!(!permitted(settings, relation, false));
    }

    #[tokio::test(start_paused = true)]
    async fn one_viewer_cannot_fill_every_question_to_a_player() {
        let social = super::super::Social::new(true, 14);
        let asks = |viewer: &'static str| social.visits.ask(&social, "seat", "g1", viewer);
        let stranger = asks("0001");
        let again = async {
            tokio::task::yield_now().await;
            assert_eq!(asks("0001").await, None);
            assert_eq!(social.visits.0.lock().len(), 1);
            let friend = asks("0002");
            let yes = async {
                tokio::task::yield_now().await;
                let request = social
                    .visits
                    .0
                    .lock()
                    .iter()
                    .find(|(_, p)| p.viewer == "0002")
                    .map(|(id, _)| id.clone())
                    .expect("asked about the friend");
                social.visits.answer("seat", &request, true);
            };
            assert_eq!(tokio::join!(friend, yes).0, Some(true));
        };
        assert_eq!(tokio::join!(stranger, again).0, None);
        assert!(social.visits.0.lock().is_empty());
    }

    #[test]
    fn an_answer_is_bound_to_the_seated_account_and_used_once() {
        let requests = Requests::default();
        let (reply, mut rx) = oneshot::channel();
        requests.0.lock().insert(
            "visit".into(),
            Pending {
                player: "seat".into(),
                viewer: "002a".into(),
                reply,
            },
        );
        requests.answer("viewer", "visit", true);
        assert!(rx.try_recv().is_err());
        requests.answer("seat", "visit", false);
        requests.answer("seat", "visit", true);
        assert_eq!(rx.try_recv(), Ok(false));
    }
}
