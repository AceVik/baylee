//! Private profile additions. The parent Book owns a single session. Dropping
//! that book detaches every pending reply as well as the entire local view.
use super::{
    Activated, Book, Clicks, Format, Id, Inbox, LobbyState, Page, Profile, Track, central,
    delivered, model,
};
use crate::lobby::profilebook::Reading;
use crate::lobby::{Mailbox, advent, ranked::native::RankedSocket, replays};
use baylee_account::ranked::{Award, Rank};
use baylee_client_core::lobby::profilebook::Chapter;
use bevy::prelude::*;
use std::sync::{Mutex, mpsc};
mod local;
mod seasons;
use local::{Cache, Personal};
pub(super) use local::{Game, Stats};
use seasons::Archive;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Panel {
    #[default]
    Journey,
    Showcase,
}

#[derive(Clone, Copy, Component, PartialEq, Eq)]
#[require(crate::ui_button::UiButton)]
pub(super) enum Choice {
    Open(Format),
    Panel(Panel),
    Format(Format),
    Season(Option<Id>),
    Match(Id),
    Replay(Id),
    Reward(Id),
    Banner(u8),
    Favourite(Option<Id>),
    Pin(usize),
    Page(usize),
    Retry,
}

enum Saved {
    Loaded(Personal),
    Written,
    Failed,
}

#[derive(Default)]
pub(super) struct Journal {
    pub data: Personal,
    pub archive: Archive,
    pub revision: u64,
    pub panel: Panel,
    pub format: Option<Format>,
    pub selected: Option<Id>,
    pub page: usize,
    pub loaded: bool,
    pub failed: bool,
    dirty: bool,
    pending: Option<Inbox<Saved>>,
    last: Option<Id>,
    attachment: Option<(Id, Id)>,
}

impl Journal {
    fn changed(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }

    fn edit(&mut self) {
        self.dirty = true;
        self.changed();
    }

    pub fn format(&self, p: &Profile) -> Format {
        self.format
            .or_else(|| {
                p.formats
                    .iter()
                    .filter(|s| s.track == Track::Player)
                    .max_by_key(|s| (s.games, s.career.games))
                    .map(|s| s.format)
            })
            .unwrap_or(Format::Standard)
    }

    fn observe(&mut self, socket: Option<&RankedSocket>, state: &LobbyState) {
        if let Some(socket) = socket {
            self.attachment = Some((socket.match_id, socket.game_id));
        }
        let played = state.ranked_net.played;
        if played.is_none()
            || self.last == played
            || !matches!(
                state.ranked_net.queue,
                baylee_account::ranked::QueueState::Finished { .. }
            )
        {
            return;
        }
        if let Some(game) = Game::from_queue(
            &state.ranked_net.queue,
            played,
            self.attachment,
            time::OffsetDateTime::now_utc().unix_timestamp(),
        ) {
            self.last = Some(game.id);
            if self.data.record(game) {
                self.edit();
            }
        }
    }

    fn storage(&mut self, owner: &central::Handle, open: bool) {
        if let Some(rx) = &mut self.pending {
            let Some(answer) = delivered(rx, || Saved::Failed) else {
                return;
            };
            self.pending = None;
            match answer {
                Saved::Loaded(mut data) => {
                    self.dirty = false;
                    for game in self.data.games.drain(..) {
                        self.dirty |= data.record(game);
                    }
                    self.data = data;
                    self.loaded = true;
                }
                Saved::Written => {
                    if !self.dirty {
                        return;
                    }
                }
                Saved::Failed => self.failed = true,
            }
            self.changed();
        }
        if self.failed || (!self.dirty && (self.loaded || !open)) {
            return;
        }
        let (send, recv) = mpsc::sync_channel(1);
        let write = self.loaded.then(|| self.data.clone());
        if owner.submit(async move |account| {
            let answer = match (Cache::for_account(account).await, write) {
                (Some(cache), Some(data)) => cache.save(&data).await.map(|()| Saved::Written),
                (Some(cache), None) => cache.load().await.map(Saved::Loaded),
                (None, _) => None,
            };
            let answer = answer.unwrap_or(Saved::Failed);

            let _ = send.send(answer);
        }) {
            self.pending = Some(Mutex::new(recv));
            if self.loaded {
                self.dirty = false;
            }
        } else {
            self.failed = true;
            self.changed();
        }
    }

    /// Lays the sheet out on one of its two sides.
    pub(super) fn unfold(&mut self, panel: Panel, state: &mut LobbyState, mailbox: &Mailbox) {
        self.panel = panel;
        self.page = 0;
        self.changed();
        match panel {
            Panel::Showcase => read_the_decks(state, mailbox),
            Panel::Journey if !self.data.games.is_empty() => {
                replays::refresh_for_ranked(state, mailbox);
            }
            Panel::Journey => {}
        }
    }

    /// The format the ladder is read in.
    pub(super) fn turn_to(&mut self, format: Format) {
        if self.format != Some(format) {
            self.format = Some(format);
            self.selected = None;
            self.archive.reset_board();
            self.changed();
        }
    }

    /// An earlier season, or the running one.
    pub(super) fn turn_to_season(&mut self, season: Option<Id>) {
        let known = |id: Id| self.archive.seasons.iter().any(|s| s.id == id);
        if season.is_none_or(known) {
            self.archive.select(season);
            self.selected = None;
            self.changed();
        }
    }

    fn choose(&mut self, choice: Choice, p: &Profile, state: &LobbyState) {
        match choice {
            Choice::Format(format) => {
                if self.format(p) == format {
                    return;
                }
                self.format = Some(format);
                self.selected = None;
                self.archive.reset_board();
            }
            Choice::Season(id)
                if id.is_none() || self.archive.seasons.iter().any(|s| Some(s.id) == id) =>
            {
                self.archive.select(id);
                self.selected = None;
            }
            Choice::Match(id) => self.selected = Some(id),
            Choice::Page(index) => self.page = index,
            Choice::Retry => {
                self.failed = false;
                self.dirty = self.loaded;
                self.archive = Archive::default();
            }
            Choice::Banner(n) if self.loaded && n <= 5 => {
                self.data.banner = n;
                self.edit();
            }
            Choice::Pin(i) if self.loaded => {
                if let Some(award) = p.awards.get(i) {
                    self.data.toggle(award.clone());
                    self.edit();
                }
            }
            Choice::Favourite(deck) if self.loaded => {
                if deck.is_none_or(|id| {
                    state
                        .lobby
                        .decks()
                        .iter()
                        .any(|d| uuid::Uuid::parse_str(&d.id).is_ok_and(|v| v.into_bytes() == id))
                }) {
                    self.data.favourite = deck;
                    self.edit();
                }
            }
            _ => return,
        }
        self.changed();
    }
}

pub(super) fn poll(
    mut book: ResMut<Book>,
    page: Res<Page>,
    mut state: ResMut<LobbyState>,
    socket: Option<Res<RankedSocket>>,
    mailbox: Res<Mailbox>,
    reading: Option<Res<Reading>>,
) {
    let book = book.bypass_change_detection();
    let Some(owner) = book
        .owner
        .as_ref()
        .filter(|h| h.is_active() && h.public_id.is_some())
    else {
        return;
    };
    if state.central_terms_pending() || !state.has_central_account() {
        return;
    }
    // The own book, wherever it lies, or the sheet over it.
    let read = reading.as_deref().and_then(Reading::own_chapter);
    let open = page.sheet || read.is_some();
    let journey = page.sheet && book.journal.panel == Panel::Journey;
    let j = &mut book.journal;
    if state.ranked_net.belongs_to(owner) {
        j.observe(socket.as_deref(), &state);
    }
    let loaded = j.loaded;
    j.storage(owner, open);
    if (journey || !page.sheet && read == Some(Chapter::Ranked))
        && let Some(entry) = book.mine.as_ref().and_then(|key| book.known.get(key))
        && let Some(p) = entry
            .profile
            .as_ref()
            .filter(|p| Some(p.account) == owner.public_id)
    {
        if journey && !loaded && j.loaded && !j.data.games.is_empty() {
            replays::refresh_for_ranked(&mut state, &mailbox);
        }
        let format = j.format(p);
        if j.archive.tick(owner, p, format, entry.version) {
            j.changed();
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn act(
    mut clicks: Clicks<Choice>,
    mut keys: MessageReader<Activated>,
    choices: Query<&Choice>,
    mut page: ResMut<Page>,
    mut book: ResMut<Book>,
    mut state: ResMut<LobbyState>,
    inventory: Option<Res<advent::Book>>,
    mut show: MessageWriter<crate::reward::ShowReward>,
    mailbox: Res<Mailbox>,
) {
    let actions = clicks.read();
    let keyed = keys
        .read()
        .filter(|a| a.by_key)
        .filter_map(|a| choices.get(a.entity).ok().copied());
    let Some(choice) = actions.into_iter().chain(keyed).next() else {
        return;
    };
    let book = book.bypass_change_detection();
    let Some(owner) = book.owner.as_ref().filter(|owner| owner.is_active()) else {
        return;
    };
    if let Choice::Open(format) = choice {
        if !page.visible() && !page.just_closed && owner.public_id.is_some() {
            page.sheet = true;
            let j = &mut book.journal;
            j.turn_to(format);
            j.turn_to_season(None);
            j.unfold(Panel::Journey, &mut state, &mailbox);
        }
        return;
    }
    let Some(handle) = book.mine.as_ref().filter(|_| page.sheet) else {
        return;
    };
    let Some(profile) = book
        .known
        .get(handle)
        .and_then(|e| e.profile.as_ref())
        .filter(|p| Some(p.account) == owner.public_id)
    else {
        return;
    };
    let journal = &mut book.journal;
    match choice {
        Choice::Reward(id) => {
            if let Some(items) = inventory.as_deref().filter(|i| i.belongs_to(owner))
                && items.inventory().iter().any(|item| {
                    item.id == id
                        && matches!(
                            item.source,
                            baylee_account::advent::collection::Source::Ranked { .. }
                        )
                })
            {
                show.write(crate::reward::ShowReward(id));
                page.close();
            }
        }
        Choice::Replay(id) => {
            if let Some(game) = journal.data.games.iter().find(|g| g.id == id)
                && let Some(index) = replays::for_ranked(&state, game.replay_id, game.seat)
            {
                replays::watch(&mut state, index, None);
                page.close();
            }
        }
        Choice::Panel(panel) => journal.unfold(panel, &mut state, &mailbox),
        action => journal.choose(action, profile, &state),
    }
}

/// The list the look's favourite deck is chosen from, unless it stands or is
/// being read.
fn read_the_decks(state: &mut LobbyState, mailbox: &Mailbox) {
    if state.lobby.decks().is_empty() && !state.lobby.busy() {
        crate::lobby::dispatch(state, mailbox, Some(crate::lobby::LobbyRequest::ListDecks));
    }
}
