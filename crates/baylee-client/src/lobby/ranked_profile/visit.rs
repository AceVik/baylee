//! Public leaves belong to one handle on one gateway. Dropping the mailbox
//! detaches a late reply, including a tape that was still downloading.
use super::{Book, Inbox, Page, Profile, awards, central, delivered, games};
use crate::lobby::{
    LobbyState,
    profilebook::{
        Person, Reading,
        facts::{Public, Status},
    },
};
use baylee_account::{
    Error,
    book::{PlayerDecks, PlayerSeasons},
    player_replays::PlayerReplays,
};
use baylee_client_core::lobby::{ReplayHandover, ReplayRef, Screen, profilebook::visit};
use baylee_client_core::replay::Perspective;
use bevy::prelude::*;
use std::{
    collections::BTreeMap,
    sync::{Mutex, mpsc},
};
use uuid::Uuid;

const TTL: f64 = 300.0;
const LIMIT: usize = 30;
type Reply<T> = Option<Inbox<Result<T, Error>>>;

#[derive(Default)]
#[allow(clippy::struct_excessive_bools)] // independent answers and page requests
struct Visit {
    when: f64,
    public: Public,
    awards: Option<awards::Visited>,
    curve: games::Games,
    preview: Option<Profile>,
    private: bool,
    failed: bool,
    profile: Reply<Profile>,
    seasons: Reply<Option<PlayerSeasons>>,
    pending: Option<PlayerSeasons>,
    covers: Reply<Option<PlayerDecks>>,
    games: Reply<Option<PlayerReplays>>,
    older: bool,
    more: bool,
    tape: Reply<Option<Vec<u8>>>,
    bookmark: usize,
    last_leaf: Option<usize>,
    stalled: bool,
}

#[derive(Default)]
pub(super) struct Visits {
    entries: BTreeMap<String, Visit>,
    open: Option<String>,
    gateway: (String, u64),
}

impl Visits {
    fn insert(&mut self, key: &str) -> &mut Visit {
        if self.entries.len() >= LIMIT
            && !self.entries.contains_key(key)
            && let Some(old) = self
                .entries
                .iter()
                .min_by(|a, b| a.1.when.total_cmp(&b.1.when))
                .map(|(k, _)| k.clone())
        {
            self.entries.remove(&old);
        }
        self.entries.entry(key.to_owned()).or_default()
    }

    fn current(&mut self) -> Option<&mut Visit> {
        self.entries.get_mut(self.open.as_ref()?)
    }

    pub(super) fn older(&mut self) {
        if let Some(v) = self.current() {
            v.more = v.public.games.next.is_some();
        }
    }

    pub(super) fn watch(&mut self, game: &str, leaf: usize) {
        if let Some(v) = self.current()
            && v.public
                .games
                .games
                .iter()
                .any(|g| g.game == game && g.watchable)
        {
            v.tape = None;
            v.public.tape = Status::Ready;
            v.public.watching = Some(game.to_owned());
            v.bookmark = leaf;
        }
    }

    pub(super) fn fill(&self, person: &mut Person, preview: bool) {
        if preview {
            person.profile = None;
            person.closed = false;
            person.reading = true;
        }
        let Some(v) = self.entries.get(&person.key) else {
            return;
        };
        if preview {
            person.profile = v.preview.clone();
            person.closed = v.private;
            person.failed = v.failed;
            person.reading = v.profile.is_some() && v.preview.is_none();
        }
        if person.closed {
            person.awards = None;
            person.profile = None;
            return;
        }
        person.public = v.public.clone();
    }
}

fn receive<T>(slot: &mut Reply<T>) -> Option<Result<T, Error>> {
    let result = delivered(slot.as_mut()?, || Err(Error::Unavailable))?;
    *slot = None;
    Some(result)
}

fn ask<T: Send + 'static>(
    slot: &mut Reply<T>,
    job: impl AsyncFnOnce() -> Result<T, Error> + Send + 'static,
) {
    let (tx, rx) = mpsc::sync_channel(1);
    let _ = crate::beside::run("book-read", async move || {
        let _ = tx.send(job().await);
    });
    *slot = Some(Mutex::new(rx));
}

fn history(v: &mut Visit, state: &LobbyState, key: String, older: bool) {
    let Some(token) = state
        .lobby
        .token()
        .filter(|_| state.can_use_server_replays())
    else {
        v.public.history = Status::Ready;
        return;
    };
    let token = zeroize::Zeroizing::new(token.to_owned());
    let gateway = state.gateway.clone();
    let mut after = older
        .then(|| v.public.games.next.as_ref()?.parse().ok())
        .flatten();
    v.older = older;
    v.public.history = Status::Reading;
    ask(&mut v.games, async move || {
        let errands = central::errands()?;
        let mut batch = visit::Batch::default();
        loop {
            let Some(answer) = errands
                .player_replays(gateway.clone(), token.clone(), key.clone(), after, 25)
                .await?
            else {
                return Ok(None);
            };
            after = batch.append(answer, 25);
            if after.is_none() {
                return Ok(Some(batch.page));
            }
        }
    });
}

fn poll(v: &mut Visit, profile: Option<&Profile>) -> bool {
    let mut changed = false;
    if let Some(answer) = receive(&mut v.profile) {
        changed = true;
        v.private = matches!(answer, Err(Error::Rejected));
        v.failed = answer.is_err() && !v.private;
        if let Ok(p) = answer {
            v.preview = Some(p);
        } else if v.private {
            v.preview = None;
        }
    }
    if let Some(answer) = receive(&mut v.seasons) {
        changed = true;
        v.public.ranks = match answer {
            Ok(Some(answer)) => {
                v.pending = Some(answer);
                Status::Reading
            }
            Ok(None) => {
                v.public.seasons.clear();
                Status::Ready
            }
            Err(_) => Status::Failed,
        };
    }
    if let Some(p) = profile.or(v.preview.as_ref())
        && let Some(answer) = v.pending.take()
    {
        v.public.seasons = visit::seasons(answer, p.season.id);
        v.public.ranks = Status::Ready;
        changed = true;
    }
    if let Some(answer) = receive(&mut v.covers) {
        changed = true;
        v.public.decks = match answer {
            Ok(answer) => {
                v.public.covers = answer.map_or_default(visit::covers);
                Status::Ready
            }
            Err(_) => Status::Failed,
        };
    }
    if let Some(answer) = receive(&mut v.games) {
        changed = true;
        // A short batch with a cursor exhausted its empty-page allowance.
        // Only a deliberate press on Older may start the next one.
        v.stalled = matches!(&answer, Ok(Some(p)) if p.games.len() < 25 && p.next.is_some());
        v.public.history = match answer {
            Ok(Some(page)) if v.older => {
                visit::append_unique(&mut v.public.games.games, page.games);
                v.public.games.next = page.next;
                Status::Ready
            }
            Ok(answer) => {
                v.public.games = answer.unwrap_or_default();
                Status::Ready
            }
            Err(_) => Status::Failed,
        };
    }
    changed
}

pub(super) fn retry(book: &mut Book, page: &mut Page, state: &LobbyState) {
    page.refresh = true;
    let Some(key) = page.handle.as_deref() else {
        return;
    };
    let Some(v) = book.visits.current() else {
        return;
    };
    if v.failed && v.profile.is_none() {
        let who = key.to_owned();
        ask(&mut v.profile, async move || super::public(&who).await);
    }
    if v.public.ranks == Status::Failed {
        let who = key.to_owned();
        v.public.ranks = Status::Reading;
        ask(&mut v.seasons, async move || {
            central::errands()?.player_seasons(who).await
        });
    }
    if v.public.decks == Status::Failed {
        let who = key.to_owned();
        v.public.decks = Status::Reading;
        ask(&mut v.covers, async move || {
            central::errands()?.player_decks(who).await
        });
    }
    if v.public.history == Status::Failed {
        history(v, state, key.to_owned(), v.older);
    }
    if let Some(a) = book.visited.as_mut().filter(|a| a.held.failed) {
        a.due = 0.0;
    }
    book.revision = book.revision.wrapping_add(1);
}

pub(super) fn read(book: &mut Book, page: &Page, state: &LobbyState, now: f64) {
    if book.visits.gateway.0 != state.gateway
        || book.visits.gateway.1 != state.lobby.session_serial()
    {
        book.visits = Visits {
            gateway: (state.gateway.clone(), state.lobby.session_serial()),
            ..default()
        };
        book.visited = None;
        book.visited_games = default();
        book.revision = book.revision.wrapping_add(1);
    }
    let key = page
        .handle
        .as_deref()
        .filter(|h| super::valid_handle(h) && (page.preview || book.mine.as_deref() != Some(*h)));
    let opening = book.visits.open.as_deref() != key;
    if opening {
        if let Some(old) = book.visits.current() {
            old.awards = book.visited.take();
            old.curve = std::mem::take(&mut book.visited_games);
            old.tape = None;
            old.public.watching = None;
            old.last_leaf = None;
            old.public.tape = Status::Ready;
        }
        book.visits.open = key.map(str::to_owned);
    }
    let Some(key) = key else { return };
    let preview = book.mine.as_deref() == Some(key);
    if !preview && book.known.get(key).is_some_and(|p| p.closed) {
        book.visits.entries.remove(key);
        book.visited = None;
        return;
    }
    let fresh = !book.visits.entries.contains_key(key);
    let v = book.visits.insert(key);
    let renew = fresh || opening && now - v.when >= TTL && page.bookmark.is_none();
    if opening {
        book.visited = v.awards.take();
        book.visited_games = std::mem::take(&mut v.curve);
    }
    if renew {
        v.when = now;
        v.public.reader.clone_from(&book.mine);
        if preview {
            let who = key.to_owned();
            ask(&mut v.profile, async move || super::public(&who).await);
        }
        let who = key.to_owned();
        v.public.ranks = Status::Reading;
        ask(&mut v.seasons, async move || {
            central::errands()?.player_seasons(who).await
        });
        let who = key.to_owned();
        v.public.decks = Status::Reading;
        ask(&mut v.covers, async move || {
            central::errands()?.player_decks(who).await
        });
        history(v, state, key.to_owned(), false);
        if let Some(a) = book.visited.as_mut() {
            a.due = 0.0;
        }
        book.visited_games.stale();
        book.revision = book.revision.wrapping_add(1);
    }
    if v.more && v.games.is_none() {
        v.more = false;
        history(v, state, key.to_owned(), true);
        book.revision = book.revision.wrapping_add(1);
    }
    if renew
        && !fresh
        && !preview
        && let Some(p) = book.known.get_mut(key)
    {
        p.retry_at = 0.0;
    }
    if poll(
        v,
        book.known
            .get(key)
            .filter(|_| !preview)
            .and_then(|e| e.profile.as_ref()),
    ) {
        book.revision = book.revision.wrapping_add(1);
    }
    awards::visit(book, Some(key), now);
    // Only the confirmed Elo points of the current season are used here.
    games::visit(book, Some(key), now);
}

pub(super) fn playback(
    mut book: ResMut<Book>,
    mut state: ResMut<LobbyState>,
    mut page: ResMut<Page>,
    reading: Res<Reading>,
) {
    let book = book.bypass_change_detection();
    let Some(key) = page
        .handle
        .as_ref()
        .filter(|k| book.visits.open.as_ref() == Some(k))
    else {
        return;
    };
    let Some(v) = book.visits.current() else {
        return;
    };
    let leaf = reading.at_end_of_games().then(|| reading.leaf());
    if leaf != v.last_leaf {
        v.last_leaf = leaf;
        if leaf.is_some()
            && !v.stalled
            && !v.public.games.games.is_empty()
            && v.public.games.next.is_some()
            && v.public.history == Status::Ready
        {
            v.more = true;
        }
    }
    if state.connected
        || !matches!(state.lobby.screen(), Screen::Table)
        || state.lobby.awaiting().is_some()
    {
        v.tape = None;
        v.public.watching = None;
        v.public.tape = Status::Ready;
        return;
    }
    if let Some(result) = receive(&mut v.tape) {
        book.revision = book.revision.wrapping_add(1);
        let Ok(Some(bytes)) = result else {
            v.public.tape = Status::Failed;
            return;
        };
        v.public.tape = Status::Ready;
        state.replays.watching = None;
        state.replays.public_tape = Some(bytes.into());
        state.lobby.watch_replay(ReplayHandover {
            source: ReplayRef::Visitor {
                handle: key.clone(),
                leaf: v.bookmark,
            },
            perspective: Perspective::Public,
            verify: default(),
            from_end_screen: false,
            ai_seats: Vec::new(),
        });
        page.close();
    } else if v.tape.is_none()
        && v.public.tape != Status::Failed
        && let Some(game) = v
            .public
            .watching
            .as_deref()
            .and_then(|id| Uuid::parse_str(id).ok())
        && let Some(token) = state.lobby.token()
    {
        let bearer = token.to_owned().into();
        let gateway = state.gateway.clone();
        let handle = key.clone();
        v.public.tape = Status::Reading;
        ask(&mut v.tape, async move || {
            central::errands()?
                .player_replay_tape(gateway, bearer, handle, game)
                .await
        });
        book.revision = book.revision.wrapping_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_visits_evict_the_oldest_and_keep_the_current_tape_private() {
        let mut visits = Visits::default();
        for n in 0..31_u32 {
            visits.insert(&format!("Juniper#{n:04}")).when = f64::from(n);
        }
        assert_eq!(visits.entries.len(), LIMIT);
        assert!(!visits.entries.contains_key("Juniper#0000"));
        visits.open = Some("Juniper#0030".into());
        visits.watch("no tape offered", 1);
        assert!(visits.current().unwrap().public.watching.is_none());
    }
}
