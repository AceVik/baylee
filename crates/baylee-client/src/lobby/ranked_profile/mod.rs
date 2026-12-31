//! What Central says of players and of the reader's own account: the reads,
//! the portraits' frames, and the sheets of games and look. The profile
//! itself is a book (`super::profilebook`), which is told what stands here
//! (`tell`).
use super::profilebook::PortraitKey;
use super::{LobbyState, central};
use crate::DuelPhase;
use crate::rank_art::RankArt;
use crate::shellkit::avatar::{Avatar, Portraits};
use crate::shellkit::focus::{Activated, Stop, TabOrder};
use crate::ui_button::Clicks;
use baylee_account::ranked::{Format, Id, Request, Standing, Track};
use bevy::prelude::*;
use bevy::ui::CalculatedClip;
use std::collections::BTreeMap;
use std::sync::{Mutex, mpsc};
mod awards;
mod covers;
mod decks;
pub(crate) use decks::{MatchDeck, RoomDecks};
mod draw;
mod games;
mod journal;
mod model;
mod ribbon;
pub(super) use ribbon::ribbon;
pub(super) use tell::open_own;
pub(crate) mod table;
mod tell;
mod visit;
pub(crate) use model::{Profile, badge, deck_frame, frame};
#[cfg(test)]
mod tests;
use awards::Collection;
pub(crate) use model::valid_handle;

pub(crate) const ORDER: TabOrder = TabOrder {
    name: "ranked-profile",
    stops: &[
        "close",
        "panel",
        "season",
        "format",
        "match",
        "record",
        "reward",
        "banner",
        "pin",
        "favourite",
        "pages",
        "retry",
    ],
    modal: true,
};

/// Open a published record by its full Central handle or leaderboard account ID.
#[derive(Component, Clone, PartialEq, Eq)]
pub(crate) struct OpenProfile(pub String);

/// Opens the owner's history in the format already selected at the desk.
pub(super) fn open_history(format: Format) -> impl Bundle {
    journal::Choice::Open(format)
}

impl OpenProfile {
    pub(crate) fn account(id: Id) -> Self {
        Self(model::account_key(id))
    }
}

#[derive(Component)]
pub(crate) struct Guest;

/// A board row already owns the authoritative rank and frame for its format.
#[derive(Component)]
pub(crate) struct BoardPortrait;

type NeedsProfile = (Without<Guest>, Without<BoardPortrait>);

/// Concise per-format standings on the social card that opens over every linked handle.
#[derive(Component)]
pub(crate) struct CompactRanks(pub String);

#[derive(Message)]
pub(crate) struct RefreshOwn;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
#[require(crate::ui_button::UiButton)]
enum Action {
    Close,
}

#[derive(Resource, Default)]
#[allow(clippy::struct_excessive_bools)] // preview, sheet and refresh have independent lifetimes
pub(crate) struct Page {
    preview: bool,
    bookmark: Option<usize>,
    /// Whose book lies over the page in front.
    handle: Option<String>,
    /// The sheet of the own games or look, over that book, the home's or a
    /// page.
    sheet: bool,
    refresh: bool,
    just_closed: bool,
}

impl Page {
    pub(crate) fn open(&mut self, handle: &str) {
        if model::valid_handle(handle) || model::account_id(handle).is_some() {
            self.preview = false;
            self.bookmark = None;
            self.handle = Some(handle.to_owned());
            self.refresh = true;
        }
    }

    pub(super) fn resume(&mut self, handle: &str, leaf: usize) {
        self.open(handle);
        self.preview = true;
        self.bookmark = Some(leaf);
    }

    pub(crate) fn visible(&self) -> bool {
        self.handle.is_some() || self.sheet
    }

    /// Puts the sheet away and shows what lay under it.
    fn fold(&mut self) {
        self.sheet = false;
        self.just_closed = true;
    }

    /// Puts away everything of it.
    fn close(&mut self) {
        self.preview = false;
        self.bookmark = None;
        self.handle = None;
        self.fold();
    }

    /// The authenticated owner can also inspect their private medals before
    /// choosing a public name and discriminator.
    pub(super) fn open_own(&mut self, lobby: &LobbyState) {
        let Some(central) = lobby.central.as_ref() else {
            return;
        };
        let Some(worker) = central.handle.as_ref().filter(|h| h.is_active()) else {
            return;
        };
        if let Some(key) = central
            .profile_handle
            .clone()
            .or_else(|| worker.public_id.map(model::account_key))
        {
            self.open(&key);
        }
    }
    pub(crate) fn holds_keys(&self) -> bool {
        self.visible() || self.just_closed
    }
}

#[derive(Default)]
struct Entry {
    profile: Option<Profile>,
    honours: Option<baylee_client_core::awards::Awards>,
    streak: Option<usize>,
    retry_at: f64,
    failed: bool,
    /// Central shows no such profile: it is kept private, or there is none.
    closed: bool,
    version: u64,
}

type ReadResult = Result<Profile, baylee_account::Error>;
type Inbox<T> = Mutex<mpsc::Receiver<T>>;

// The receiver has just one owner. A stopped worker releases its sender,
// turning a stalled read into a recoverable failure without blocking a frame.
fn delivered<T>(rx: &mut Inbox<T>, disconnected: impl FnOnce() -> T) -> Option<T> {
    match rx
        .get_mut()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .try_recv()
    {
        Ok(reply) => Some(reply),
        Err(mpsc::TryRecvError::Empty) => None,
        Err(mpsc::TryRecvError::Disconnected) => Some(disconnected()),
    }
}

#[derive(Resource, Default)]
pub(crate) struct Book {
    visits: visit::Visits,
    journal: journal::Journal,
    known: BTreeMap<String, Entry>,
    reading: Option<(String, Inbox<ReadResult>)>,
    repeat_read: bool,
    next_poll: f64,
    revision: u64,
    mine: Option<String>,
    owner: Option<central::Handle>,
    owner_key: Option<String>,
    private: Collection,
    owner_read: Option<Inbox<awards::Answer>>,
    private_fresh_at: f64,
    /// The awards of the player whose book was opened last.
    visited: Option<awards::Visited>,
    /// The account's own games, and those of that player.
    games: games::Games,
    visited_games: games::Games,
    /// How often the games were asked for anew, as last seen.
    asked_anew: u32,
}

impl Book {
    pub(crate) fn own_player(&self, format: Format) -> Option<&Standing> {
        self.own_standing(format, Track::Player)
    }

    pub(crate) fn own_standing(&self, format: Format, track: Track) -> Option<&Standing> {
        self.own_profile()?
            .formats
            .iter()
            .find(|s| s.format == format && s.track == track)
    }

    pub(crate) fn own_account_id(&self) -> Option<Id> {
        self.own_profile().map(|p| p.account)
    }

    pub(crate) fn arrival_player(&self, handle: &str, format: Option<Format>) -> Option<&Standing> {
        let profile = self.known.get(handle)?.profile.as_ref()?;
        profile
            .formats
            .iter()
            .filter(|standing| standing.track == Track::Player)
            .filter(|standing| format.is_none_or(|format| standing.format == format))
            .max_by_key(|standing| (standing.rank.league, standing.elo))
    }

    pub(crate) fn arrival_profile(&self, handle: &str) -> Option<&model::Profile> {
        self.known.get(handle)?.profile.as_ref()
    }

    /// Only wait for a first answer. A profile without placements, a failed
    /// read on cooldown and a guest with no Central handle are all settled.
    pub(crate) fn arrival_pending(&self, handle: &str, own: bool) -> bool {
        if own && let Some(key) = self.mine.as_deref() {
            return !self.known.contains_key(key) && self.arrival_profile(handle).is_none();
        }
        !self.known.contains_key(handle) && valid_handle(handle)
    }

    fn is_owner(&self, key: &str) -> bool {
        self.mine.as_deref() == Some(key) && self.owner_key.is_some()
    }

    fn due(&self, key: &str, now: f64, terms_pending: bool) -> bool {
        !(terms_pending && self.is_owner(key))
            && self
                .known
                .get(key)
                .is_none_or(|entry| now >= entry.retry_at)
    }

    fn priority<'a>(
        &'a self,
        page: &'a Page,
        mut seats: impl Iterator<Item = &'a str>,
        now: f64,
        terms_pending: bool,
    ) -> Option<&'a str> {
        if now < self.next_poll {
            // First reads for seats may use the idle worker between polls.
            // Keep the cadence for refreshes, the owner queue and other avatars.
            return seats.find(|h| !self.is_owner(h) && self.arrival_pending(h, false));
        }
        page.handle
            .iter()
            .chain(self.mine.iter())
            .map(String::as_str)
            .find(|h| {
                self.due(h, now, terms_pending)
                    && (self.is_owner(h) || valid_handle(h) || model::account_id(h).is_some())
            })
            .or_else(|| seats.find(|h| self.due(h, now, terms_pending) && valid_handle(h)))
    }

    pub(crate) fn own_profile_ref(&self) -> Option<&model::Profile> {
        self.own_profile()
    }

    /// Returns the format where the signed-in account has played the most
    /// ranked games (career, then season), used as fallback default format.
    pub(crate) fn own_most_played_format(&self) -> Option<Format> {
        self.own_profile()?
            .formats
            .iter()
            .filter(|s| s.track == Track::Player && (s.career.games > 0 || s.games > 0))
            .max_by_key(|s| (s.career.games, s.games))
            .map(|s| s.format)
    }

    fn own_profile(&self) -> Option<&Profile> {
        self.known.get(self.mine.as_ref()?)?.profile.as_ref()
    }

    pub(crate) fn own_loaded(&self) -> bool {
        self.own_profile().is_some()
    }

    #[cfg(any(test, feature = "dev-control"))]
    pub(crate) fn seed_own_for_test(&mut self, key: impl Into<String>, profile: Profile) {
        let key = key.into();
        self.mine = Some(key.clone());
        self.seed_public(key, profile);
    }

    #[cfg(any(test, feature = "dev-control"))]
    pub(crate) fn seed_public(&mut self, key: String, profile: Profile) {
        self.known.insert(
            key,
            Entry {
                closed: false,
                honours: None,
                streak: None,
                profile: Some(profile),
                retry_at: f64::INFINITY,
                failed: false,
                version: 1,
            },
        );
        self.revision = self.revision.wrapping_add(1);
    }
}

const CAPACITY: usize = 512;
const LIFETIME: f64 = 120.0;
const RETRY: f64 = 30.0;

/// The player's best rank and rating, their league and their best medal, for
/// the book as it lies on the home's table.
fn tell_the_home(
    book: Res<Book>,
    state: Res<LobbyState>,
    mut rank: ResMut<super::home::Rank>,
    mut worn: ResMut<super::home::Worn>,
    mut told: Local<Option<(u64, baylee_client_core::i18n::Lang)>>,
) {
    let now = (book.revision, state.lobby.lang());
    if *told == Some(now) {
        return;
    }
    *told = Some(now);
    let lang = state.lobby.lang();
    let line = book
        .own_profile()
        .and_then(model::Profile::best_standing)
        .map(|s| match s.rank.league {
            // Not placed yet: how far they are, and no number that is not one.
            baylee_account::ranked::League::Unranked => {
                baylee_client_core::i18n::Phrase::RankedPlacements
                    .fill(lang, &[&s.placement_games.to_string()])
            }
            _ => format!("{} · {}", model::rank_name(s.rank, lang), s.elo),
        });
    rank.set_if_neq(super::home::Rank(line));
    let own = book.own_profile();
    let best = own.and_then(model::Profile::best_standing);
    worn.set_if_neq(super::home::Worn {
        league: best.and_then(|s| league_of(s.rank)),
        unplayed: own.is_some() && best.is_none(),
        award: book.private.best(),
    });
}

/// The colours of a rank's league. Whoever is not placed yet has none.
fn league_of(
    rank: baylee_account::ranked::Rank,
) -> Option<baylee_client_core::lobby::home::League> {
    if rank.league == baylee_account::ranked::League::Unranked {
        return None;
    }
    let art = model::badge(rank, baylee_account::ranked::Track::Player)?;
    let bytes = |colour: Color| {
        use bevy::color::ColorToPacked as _;
        let [r, g, b, _] = colour.to_srgba().to_u8_array();
        [r, g, b]
    };
    Some(baylee_client_core::lobby::home::League {
        metal: bytes(art.metal()),
        gem: bytes(art.gem()),
    })
}

pub(super) fn install(app: &mut App) {
    app.init_resource::<super::home::Rank>()
        .init_resource::<super::home::Worn>()
        .add_systems(
            Update,
            (
                tell_the_home,
                tell::asked.before(act).before(tell::the_book),
                tell::the_book
                    .after(draw::draw)
                    .before(super::profilebook::Read),
            ),
        );
    app.add_systems(
        Update,
        (
            table::doors::links,
            table::doors::shortcut,
            table::doors::open
                .before(act)
                .run_if(resource_exists::<Messages<bevy::picking::events::PointerClick>>)
                .run_if(resource_exists::<crate::hud::UiFonts>),
        ),
    );
    app.add_systems(
        Update,
        (table::inspect, table::rise)
            .chain()
            .run_if(resource_exists::<crate::hud::UiFonts>)
            .run_if(resource_exists::<crate::settings::ClientSettings>),
    );
    app.init_resource::<Book>()
        .init_resource::<Page>()
        .init_resource::<NewDiscs>()
        .add_observer(|added: On<Add<Avatar>>, mut discs: ResMut<NewDiscs>| {
            discs.0.push(added.entity);
        })
        .add_message::<RefreshOwn>()
        .add_systems(PreUpdate, |mut page: ResMut<Page>| {
            if page.just_closed {
                page.just_closed = false;
            }
        })
        .add_systems(Update, refresh_on_receipt.before(read))
        .add_systems(Update, covers::keep.after(read))
        .add_systems(
            Update,
            (
                act,
                read,
                visit::playback,
                journal::act,
                journal::poll,
                draw::draw,
            )
                .chain()
                .run_if(resource_exists::<crate::hud::UiFonts>),
        )
        .add_systems(OnEnter(DuelPhase::Closed), returned)
        .add_systems(OnEnter(DuelPhase::Opening), |mut page: ResMut<Page>| {
            if page.visible() {
                page.handle = None;
                page.sheet = false;
            }
        })
        .add_systems(
            PostUpdate,
            (wear_figures, wear_frames, compact_ranks, ribbon::refresh)
                .before(crate::rank_art::Dress)
                .before(bevy::ui::UiSystems::Prepare),
        );
}

fn returned(mut book: ResMut<Book>) {
    if book
        .reading
        .as_ref()
        .is_some_and(|(h, _)| Some(h) == book.mine.as_ref())
    {
        book.repeat_read = true;
    }
    if let Some(handle) = book.mine.clone()
        && let Some(entry) = book.known.get_mut(&handle)
    {
        entry.retry_at = 0.0;
    }
    book.next_poll = 0.0;
}

fn refresh_on_receipt(
    mut receipts: MessageReader<RefreshOwn>,
    state: Res<LobbyState>,
    mut was_ranked: Local<bool>,
    book: ResMut<Book>,
) {
    // An old profile can be shown immediately while Central confirms the
    // current league. Revalidate it once per visit, not on every tab click.
    let ranked = state.hub == super::Hub::Ranked && state.has_central_account();
    let entered = ranked && !*was_ranked;
    *was_ranked = ranked;
    if receipts.read().count() > 0 || (entered && book.own_loaded()) {
        returned(book);
    }
}

fn act(
    mut opens: Clicks<OpenProfile>,
    mut clicks: Clicks<Action>,
    mut keys: MessageReader<Activated>,
    actions: Query<&Action>,
    openers: Query<&OpenProfile>,
    codes: Option<Res<ButtonInput<KeyCode>>>,
    mut page: ResMut<Page>,
) {
    let keyed: Vec<_> = keys.read().filter(|a| a.by_key).map(|a| a.entity).collect();
    for open in opens
        .read()
        .into_iter()
        .chain(keyed.iter().filter_map(|e| openers.get(*e).ok().cloned()))
    {
        page.open(&open.0);
    }
    for action in clicks
        .read()
        .into_iter()
        .chain(keyed.iter().filter_map(|e| actions.get(*e).ok().copied()))
    {
        match action {
            Action::Close => page.fold(),
        }
    }
    // The book under it answers its own Escape.
    if page.sheet && codes.is_some_and(|c| c.just_pressed(KeyCode::Escape)) {
        page.fold();
    }
}

fn session(book: &mut Book, state: &LobbyState, page: &mut Page) {
    let current = state
        .central
        .as_ref()
        .and_then(|c| c.handle.as_ref())
        .filter(|h| h.is_active());
    let same = match (&book.owner, current) {
        (None, None) => true,
        (Some(a), Some(b)) => a.same_session(b),
        _ => false,
    };
    if !same {
        // Outstanding private jobs only retain the old mailbox.
        let revision = book.revision.wrapping_add(1);
        *book = Book {
            owner: current.cloned(),
            owner_key: current.and_then(|h| h.public_id).map(model::account_key),
            revision,
            ..Book::default()
        };
        page.handle = None;
        page.sheet = false;
    }
    let mine = state
        .central
        .as_ref()
        .and_then(|s| s.profile_handle.as_deref())
        .filter(|_| book.owner.is_some())
        .or(book.owner_key.as_deref());
    if book.mine.as_deref() != mine {
        book.mine = mine.map(str::to_owned);
    }
}

type VisibleDiscs<'w, 's> = Query<
    'w,
    's,
    (
        &'static Avatar,
        &'static InheritedVisibility,
        &'static ComputedNode,
        &'static UiGlobalTransform,
        Option<&'static CalculatedClip>,
    ),
    NeedsProfile,
>;

fn read(
    time: Res<Time>,
    state: Res<LobbyState>,
    duel: Option<Res<crate::Duel>>,
    mut page: ResMut<Page>,
    mut book: ResMut<Book>,
    discs: VisibleDiscs,
    cards: Query<&crate::hud::hint::seat::face::BookLink>,
) {
    let before = book.revision;
    tick(
        time.elapsed_secs_f64(),
        &state,
        duel.as_deref(),
        page.bypass_change_detection(),
        book.bypass_change_detection(),
        &discs,
        cards.single().ok().map(|link| link.0.as_str()),
    );
    if !page.visible()
        && let Ok(link) = cards.single()
        && !state.central_terms_pending()
        && book.arrival_profile(&link.0).is_some()
        && book.mine.as_ref() != Some(&link.0)
    {
        let book = book.bypass_change_detection();
        let now = time.elapsed_secs_f64();
        let key = &link.0;
        if book.known.get(key).is_some_and(|e| e.honours.is_none()) {
            awards::visit(book, Some(key), now);
            if let Some(visited) = book
                .visited
                .as_ref()
                .filter(|v| v.handle == *key && !v.first)
                && let Some(entry) = book.known.get_mut(key)
            {
                entry.honours.clone_from(&visited.held.awards);
            }
        }
        if book.known.get(key).is_some_and(|e| e.streak.is_none()) {
            games::visit(book, Some(key), now);
            if let Some(entry) = book.known.get_mut(key) {
                entry.streak = book.visited_games.streak(key);
            }
        }
    }
    if before != book.revision {
        book.set_changed();
    }
}

fn table_handles<'a>(
    state: &'a LobbyState,
    duel: Option<&'a crate::Duel>,
) -> impl Iterator<Item = &'a str> {
    let room = state
        .lobby
        .table()
        .filter(|hand| !hand.local)
        .and_then(|hand| {
            state
                .lobby
                .games()
                .iter()
                .find(|room| room.id == hand.game_id)
        });
    state
        .ranked_net
        .active_opponent_handle()
        .into_iter()
        .chain(
            duel.into_iter()
                .flat_map(crate::Duel::central_ranked_handles),
        )
        .chain(
            room.into_iter()
                .flat_map(|room| room.seats.iter())
                .filter_map(|seat| seat.player.as_deref()),
        )
}

fn tick(
    now: f64,
    state: &LobbyState,
    duel: Option<&crate::Duel>,
    page: &mut Page,
    book: &mut Book,
    discs: &VisibleDiscs,
    hovered: Option<&str>,
) {
    session(book, state, page);
    if page.visible() && state.connected && duel.is_some_and(wanted_at_the_table) {
        page.close();
    }
    if page.refresh {
        if let Some(entry) = page.handle.as_ref().and_then(|h| book.known.get_mut(h))
            && (entry.failed || page.handle == book.mine || entry.retry_at <= now)
        {
            entry.retry_at = 0.0;
        }
        if page.handle == book.mine {
            book.private_fresh_at = 0.0;
            book.games.stale();
        }
        book.next_poll = 0.0;
        page.refresh = false;
    }
    receive(book, now);
    let terms_pending = state.central_terms_pending();
    if !terms_pending
        && (book
            .reading
            .as_ref()
            .is_some_and(|(key, _)| Some(key) == book.mine.as_ref())
            || book
                .mine
                .as_ref()
                .is_some_and(|key| book.known.contains_key(key)))
    {
        read_private(book, now);
        if std::mem::replace(&mut book.asked_anew, state.replays.visits) != state.replays.visits {
            book.games.stale();
        }
        if state.book_open() || page.handle == book.mine {
            games::own(book, now);
        }
    }
    visit::read(book, page, state, now);
    if book.reading.is_some() {
        return;
    }
    let priority = book
        .priority(
            page,
            hovered.into_iter().chain(table_handles(state, duel)),
            now,
            terms_pending,
        )
        .or_else(|| {
            hovered.filter(|key| {
                !terms_pending && model::account_id(key).is_some() && book.due(key, now, false)
            })
        });
    if now < book.next_poll && priority.is_none() {
        return;
    }
    let wanted = priority
        .or_else(|| {
            discs
                .iter()
                .filter_map(|(d, visible, node, transform, clip)| {
                    if !visible.get()
                        || node.size.min_element() <= 0.0
                        || !book.due(&d.handle, now, terms_pending)
                        || !model::valid_handle(&d.handle)
                    {
                        return None;
                    }
                    let bounds = Rect::from_center_size(transform.translation, node.size);
                    if clip
                        .and_then(crate::shellkit::clip_bounds)
                        .is_some_and(|c| bounds.intersect(c).is_empty())
                    {
                        return None;
                    }
                    Some(d.handle.as_str())
                })
                .min_by(|a, b| {
                    let deadline =
                        |h: &str| book.known.get(h).map_or(f64::NEG_INFINITY, |e| e.retry_at);
                    deadline(a).total_cmp(&deadline(b))
                })
        })
        .map(str::to_owned);
    if now >= book.next_poll {
        book.next_poll = now + 0.5;
    }
    let Some(handle) = wanted else { return };
    let own = book.is_owner(&handle);
    if !book.known.contains_key(&handle) && book.known.len() >= CAPACITY {
        make_room(book, page);
    }
    request_profile(book, handle, own);
}

/// Whether the table waits for this player and will not wait much longer.
fn wanted_at_the_table(duel: &crate::Duel) -> bool {
    duel.view.as_ref().is_some_and(|view| {
        baylee_client_core::lobby::profilebook::visit::urgent(
            view.awaiting == Some(view.seat),
            super::profilebook::time_left(duel).map(|s| u64::from(s) * 1000),
        )
    })
}

/// Drops the record that has been out of date for longest, never the open
/// subject's or the owner's.
fn make_room(book: &mut Book, page: &Page) {
    let victim = book
        .known
        .iter()
        .filter(|(h, _)| Some(*h) != page.handle.as_ref() && Some(*h) != book.mine.as_ref())
        .min_by(|a, b| a.1.retry_at.total_cmp(&b.1.retry_at))
        .map(|(h, _)| h.clone());
    if let Some(h) = victim {
        book.known.remove(&h);
        book.revision = book.revision.wrapping_add(1);
    }
}

fn request_profile(book: &mut Book, handle: String, own: bool) {
    let (worker, mailbox) = mpsc::sync_channel(1);
    if own && let Some(owner) = book.owner.as_ref() {
        // The authority resolves the owner from its native session, even before
        // a public name or a first ranked game exists.
        if owner.submit(async move |account| {
            let verified = model::account_key(account.public_id().await);
            let profile = account
                .ranked(Request::OwnProfile { season: None })
                .await
                .and_then(|response| {
                    Profile::accept(&verified, response).ok_or(baylee_account::Error::Rejected)
                });
            let _ = worker.send(profile);
        }) {
            book.reading = Some((handle, Mutex::new(mailbox)));
        }
        return;
    }
    let target = handle.clone();
    let _ = crate::beside::run("ranked-public-read", async move || {
        let _ = worker.send(public(&target).await);
    });
    book.reading = Some((handle, Mutex::new(mailbox)));
}

/// The page of `target` that everybody may read.
async fn public(target: &str) -> Result<Profile, baylee_account::Error> {
    let refused = || baylee_account::Error::Rejected;
    let request = Request::Profile {
        target: model::target(target).ok_or_else(refused)?,
        season: None,
    };
    let response = central::errands()?.ranked_read(request).await?;
    Profile::accept(target, response).ok_or_else(refused)
}

fn receive(book: &mut Book, now: f64) {
    let response = book
        .reading
        .as_mut()
        .and_then(|(_, inbox)| delivered(inbox, || Err(baylee_account::Error::Unavailable)));
    if let Some(profile) = response {
        let (key, _) = book.reading.take().expect("reply has a key");
        let entry = book.known.entry(key).or_default();
        let failed = profile.is_err();
        let revoked = matches!(profile, Err(baylee_account::Error::Rejected));
        if entry.failed != failed
            || entry.closed != revoked
            || revoked && entry.profile.is_some()
            || profile
                .as_ref()
                .is_ok_and(|p| Some(p) != entry.profile.as_ref())
        {
            book.revision = book.revision.wrapping_add(1);
            entry.version = book.revision;
        }
        if let Ok(profile) = profile {
            entry.profile = Some(profile);
        } else if revoked {
            entry.profile = None;
            entry.honours = None;
            entry.streak = None;
        }
        entry.failed = failed;
        entry.closed = revoked;
        entry.retry_at = now + if failed { RETRY } else { LIFETIME };
        if std::mem::take(&mut book.repeat_read) {
            entry.retry_at = 0.0;
        }
    }
    let private = book
        .owner_read
        .as_mut()
        .and_then(|inbox| delivered(inbox, || Err(baylee_account::Error::Unavailable)));
    if let Some(answer) = private {
        book.owner_read = None;
        if book.private.merge(answer) {
            book.revision = book.revision.wrapping_add(1);
        }
        if book.private.failed {
            book.private_fresh_at = now + RETRY;
        }
    }
}

fn read_private(book: &mut Book, now: f64) {
    if now < book.private_fresh_at || book.owner_read.is_some() {
        return;
    }
    let Some(owner) = book.owner.as_ref() else {
        return;
    };
    let (worker, inbox) = mpsc::sync_channel(1);
    if owner.submit(async move |account| {
        let _ = worker.send(account.own_awards().await);
    }) {
        book.owner_read = Some(Mutex::new(inbox));
        book.private_fresh_at = now + LIFETIME;
    } else {
        book.private.failed = true;
        book.private_fresh_at = now + RETRY;
    }
}

#[derive(Component)]
struct Worn(RankArt, Entity);

#[derive(Resource, Default)]
struct NewDiscs(Vec<Entity>);

fn compact_ranks(
    book: Res<Book>,
    state: Res<LobbyState>,
    mut seen: Local<Option<(u64, baylee_client_core::i18n::Lang)>>,
    mut labels: Query<(Ref<CompactRanks>, &mut Text, &mut Node)>,
) {
    let lang = state.lobby.lang();
    let key = (book.revision, lang);
    let changed = *seen != Some(key);
    *seen = Some(key);
    for (label, mut text, mut node) in &mut labels {
        if !changed && !label.is_added() {
            continue;
        }
        let profile = book.known.get(&label.0).and_then(|e| e.profile.as_ref());
        let lines = profile.map_or_default(|p| {
            Format::ALL
                .map(|format| {
                    let standing = p
                        .formats
                        .iter()
                        .find(|s| s.track == Track::Player && s.format == format);
                    let name = standing.filter(|s| s.placement_games >= 10).map_or_else(
                        || {
                            baylee_client_core::i18n::Phrase::RankedPlacements.fill(
                                lang,
                                &[&standing.map_or(0, |s| s.placement_games).to_string()],
                            )
                        },
                        |s| model::rank_name(s.rank, lang),
                    );
                    format!("{} · {}", model::format_name(format, lang), name)
                })
                .join("\n")
        });
        let display = if lines.is_empty() {
            Display::None
        } else {
            Display::Flex
        };
        if node.display != display {
            node.display = display;
        }
        if text.0 != lines {
            text.0 = lines;
        }
    }
}

type FramedDiscs<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Avatar,
        Option<&'static PortraitKey>,
        Option<&'static Worn>,
    ),
    (
        NeedsProfile,
        Without<crate::arrival::lineup::Portrait>,
        Without<crate::rank_art::table::TablePortrait>,
    ),
>;

/// An account whose profile says an AI plays it wears that AI's figure in
/// every disc, a chat's and a list's too, which know the handle alone.
fn wear_figures(book: Res<Book>, mut seen: Local<u64>, mut portraits: ResMut<Portraits>) {
    if *seen == book.revision {
        return;
    }
    *seen = book.revision;
    for (handle, entry) in &book.known {
        let ai = entry.profile.as_ref().and_then(|p| p.ai.as_ref());
        if let Some(kind) = ai.map(|badge| badge.kind)
            && portraits.is_ai(handle) != Some(kind)
        {
            portraits.wear_figure(handle, kind);
        }
    }
}

fn wear_frames(
    mut commands: Commands,
    book: Res<Book>,
    mut seen: Local<u64>,
    discs: FramedDiscs,
    mut fresh: ResMut<NewDiscs>,
) {
    let changed = *seen != book.revision;
    *seen = book.revision;
    if !changed && fresh.0.is_empty() {
        return;
    }
    let mut wear =
        |(entity, avatar, key, old): (Entity, &Avatar, Option<&PortraitKey>, Option<&Worn>)| {
            let want = book
                .known
                .get(key.map_or(&avatar.handle, |k| &k.0))
                .and_then(|e| e.profile.as_ref())
                .and_then(|p| {
                    p.best()
                        .map_or_else(|| RankArt::frame("unranked", None, None), model::frame)
                });
            if want == old.map(|w| w.0) {
                return;
            }
            commands
                .entity(avatar.plate)
                .try_insert(UiTransform::from_scale(Vec2::splat(
                    want.map_or(1.0, RankArt::portrait_scale),
                )));
            if let Some(w) = old {
                commands.entity(w.1).try_despawn();
                commands.entity(entity).remove::<Worn>();
            }
            if let Some(art) = want {
                let frame = commands
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            width: percent(100),
                            height: percent(100),
                            ..default()
                        },
                        art,
                        ZIndex(1),
                        Pickable::IGNORE,
                    ))
                    .id();
                commands
                    .entity(entity)
                    .add_child(frame)
                    .insert(Worn(art, frame));
            }
        };
    if changed {
        for disc in &discs {
            wear(disc);
        }
    } else {
        for id in &fresh.0 {
            if let Ok(disc) = discs.get(*id) {
                wear(disc);
            }
        }
    }
    fresh.0.clear();
}
