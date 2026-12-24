//! The public seasonal ladder and Central's cross-gateway matchmaking desk.
use super::{
    Hub, Lang, List, LobbyRequest, LobbyState, Metrics, Phrase, Press, Scrolled, orders, parts,
    press::Cx,
};
use crate::shellkit::{
    controls::{self, Kit, Live, Weight},
    focus::TabOrder,
    tokens,
};
use baylee_account::ranked::{self as api, Cursor, Format, League, Track};
use baylee_client_core::aiplayers::Opponents;
use bevy::prelude::*;

pub(crate) mod aidesk;
pub(crate) mod aura;
pub(crate) mod board;
mod choice;
pub(crate) mod draw;
mod inline;
pub(crate) mod native;
pub(super) use native::recorded_deck;
mod participants;
mod picker;
mod preview;
pub(crate) mod queue;
mod receipt;
pub(crate) use api::replica::TableDeck as SeatDeck;
pub(super) use receipt::movement;
mod seat_decks;
mod standing_preview;
pub(super) use standing_preview::StandingPreview;
#[cfg(feature = "dev-control")]
pub(crate) mod visual_fixture;
pub(super) use draw::draw;
/// The account's standing in a format, as far as Central has said it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct OwnRank {
    rank: api::Rank,
    /// Placement games played, of ten.
    placements: u8,
    elo: Option<i32>,
    /// This season's wins, losses and draws.
    record: Option<(u32, u32, u32)>,
    /// Every season's games, the career.
    career: Option<api::Record>,
}

/// The share of `games` won, in whole percent rounded to the nearest;
/// `None` before the first game.
pub(super) fn win_rate(wins: u32, games: u32) -> Option<u32> {
    (games > 0)
        .then(|| (u64::from(wins) * 200 + u64::from(games)) / (u64::from(games) * 2))
        .map(|percent| u32::try_from(percent.min(100)).unwrap_or(100))
}

pub(crate) const ORDER: TabOrder = TabOrder {
    name: "ranked",
    stops: &[
        "back",
        "rank-format",
        "deck",
        "preview",
        "opponents",
        "queue",
        "format",
        "track",
        "players",
        "league-choice",
        "division",
        "refresh",
        "rows",
        "season",
        "season-choice",
        "pager",
        "baylee",
        "donate",
        "quit",
    ],
    modal: false,
};

const LEAGUES: [League; 11] = League::PLACED;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Open,
    Back,
    Format(Format),
    Track(Track),
    League(League),
    Division(Option<u8>),
    ToggleDecks,
    DeckPage(usize),
    Deck(uuid::Uuid),
    Preview,
    Join,
    Cancel,
    Resume,
    Refresh,
    Page(bool),
    /// Jump directly to a 1-based page number (First = `1`, or any discovered page).
    JumpPage(usize),
    /// Jump to the final page of the current leaderboard view.
    LastPage,
    /// Quick-jump to the signed-in ranked player's row in their league.
    JumpToSelf,
    #[allow(dead_code)]
    Seasons,
    Season(Option<api::Id>),
    /// The desk's choice of whom a search accepts; while a search waits it
    /// moves the search (`native::switch`).
    Opponents(Opponents),
    /// The countdown's one click to humans only: [`Self::Opponents`] with
    /// humans only, a control of its own beside the segment that says the same.
    PeopleOnly,
    /// Whom the ladder lists.
    Players(api::ai::BoardPlayers),
}

/// The part of the player's profile that determines where to look for its row.
/// A change to a portrait, a badge or an unrelated format must not move the list.
#[derive(Clone, Copy, PartialEq, Eq)]
struct OwnTarget {
    account: api::Id,
    is_ai: bool,
    season: api::Id,
    // Elo changes can move the player's row across a page boundary.
    elo: Option<i32>,
    league: League,
    division: Option<u8>,
    deck: Option<[u8; 32]>,
}

impl OwnTarget {
    fn read(book: &super::ranked_profile::Book, ui: &Ui) -> Option<Self> {
        let profile = book.own_profile_ref()?;
        let standing = book.own_standing(ui.format, ui.track);
        Some(Self {
            account: profile.account,
            is_ai: profile.ai.is_some(),
            season: profile.season.id,
            elo: standing.map(|s| s.elo),
            league: standing.map_or(League::Unranked, |s| s.rank.league),
            division: standing.and_then(|s| s.rank.division),
            deck: standing
                .filter(|s| s.track == Track::Deck)
                .and_then(|s| s.deck),
        })
    }

    fn included_by(self, players: api::ai::BoardPlayers) -> bool {
        use api::ai::BoardPlayers;
        match players {
            BoardPlayers::Everyone => true,
            BoardPlayers::People => !self.is_ai,
            BoardPlayers::Ai => self.is_ai,
        }
    }
}

#[allow(clippy::struct_excessive_bools)]
pub(crate) struct Ui {
    format: Format,
    queue_format: Format,
    track: Track,
    pub(crate) league: League,
    pub(crate) division: Option<u8>,
    deck_id: Option<uuid::Uuid>,
    pub(crate) show_decks: bool,
    pub(crate) deck_page: usize,
    user_picked_league: bool,
    user_picked_format: bool,
    defaults_applied: bool,
    following: Option<OwnTarget>,
    smart_init_pending: bool,
    smart_unranked_started: bool,
    scroll_to_self: bool,
    jump_to_self_pending: bool,
    // Pin subsequent cursor pages to the season that produced the first page.
    season: Option<api::Season>,
    selected_season: Option<api::Id>,
    browsing_seasons: bool,
    season_pages: Vec<api::Id>,
    // For Back, store the cursor used for each visited page and its ordinal offset.
    pub(crate) pages: Vec<(Cursor, usize)>,
    // Longest discovered cursor trail for the active filter (enables direct page jumps).
    pub(crate) known_cursors: Vec<(Cursor, usize)>,
    // Exact total page count once `next: None` has been observed for this filter.
    pub(crate) known_total_pages: Option<usize>,
    last_synced_board_rev: u64,
    awaiting_page_reply: bool,
    // Bumped on every Refresh click to trigger a crisp spin animation on the reload icon.
    pub(crate) refresh_spin: u64,
    previous: Hub,
    pub(crate) revision: u64,
    /// Whom the signed-in account lets fill its searches, as it chose on
    /// this device; `None` until it chooses. A mirror of the settings
    /// (`ClientSettings::ranked_opponents`), read for [`Self::opponents_of`].
    opponents: Option<Opponents>,
    /// The account `opponents` belongs to, by its public id.
    opponents_of: Option<String>,
    /// Whom the ladder lists: everyone, people or AI players.
    players: api::ai::BoardPlayers,
    /// The settled game that was this account's first win against its AI
    /// opponent, as this device counted it (`receipt::against_ai`).
    first_win: Option<api::Id>,
}

impl Default for Ui {
    fn default() -> Self {
        Self {
            format: Format::Standard,
            queue_format: Format::Standard,
            track: Track::Player,
            league: League::Champion,
            division: None,
            deck_id: None,
            show_decks: false,
            user_picked_league: false,
            user_picked_format: false,
            defaults_applied: false,
            following: None,
            smart_init_pending: false,
            smart_unranked_started: false,
            scroll_to_self: false,
            jump_to_self_pending: false,
            season: None,
            selected_season: None,
            browsing_seasons: false,
            season_pages: Vec::new(),
            pages: Vec::new(),
            known_cursors: Vec::new(),
            known_total_pages: None,
            last_synced_board_rev: 0,
            awaiting_page_reply: false,
            refresh_spin: 0,
            previous: Hub::Play,
            deck_page: 0,
            revision: 0,
            opponents: None,
            opponents_of: None,
            players: api::ai::BoardPlayers::Everyone,
            first_win: None,
        }
    }
}

impl Ui {
    fn requeue_smart_init(&mut self) {
        if !self.user_picked_league {
            self.defaults_applied = false;
            self.smart_init_pending = true;
            self.smart_unranked_started = false;
        }
    }

    fn lock_manual_board(&mut self) {
        self.user_picked_league = true;
        self.following = None;
        self.defaults_applied = true;
        self.smart_init_pending = false;
        self.scroll_to_self = false;
    }

    fn board_request(&self) -> api::Request {
        if self.browsing_seasons {
            return api::Request::Seasons {
                before: self.season_pages.last().copied(),
            };
        }
        // Only a cursor needs pinning. Reloading the first page of the
        // current season must also detect a season change.
        let season = if self.pages.is_empty() {
            self.selected_season
        } else {
            self.selected_season
                .or_else(|| self.season.as_ref().map(|s| s.id))
        };
        api::Request::Board {
            season,
            format: self.format,
            track: self.track,
            league: self.league,
            division: self.division,
            after: self.pages.last().map(|(cursor, _)| *cursor),
            players: self.players,
        }
    }

    fn reset_pages(&mut self) {
        self.browsing_seasons = false;
        self.season_pages.clear();
        self.season = None;
        self.pages.clear();
        self.known_cursors.clear();
        self.known_total_pages = None;
        self.awaiting_page_reply = false;
    }

    pub(crate) fn sync_board_cursors(&mut self, board: Option<&api::Response>) {
        if self.browsing_seasons {
            return;
        }
        let Some(api::Response::Board {
            season,
            entries,
            next,
        }) = board
        else {
            return;
        };
        if self.season.as_ref() != Some(season) {
            if self.season.as_ref().is_some_and(|s| s.id != season.id) {
                self.known_cursors.clear();
                self.known_total_pages = None;
            }
            self.season = Some(season.clone());
        }
        let cur_len = self.pages.len();
        if self.known_cursors.len() < cur_len || self.known_cursors[..cur_len] != self.pages[..] {
            self.known_cursors = self.pages.clone();
        }
        if let Some(cursor) = next {
            if self.pages.last().is_some_and(|(prev, _)| prev == cursor) {
                return;
            }
            let next_offset = self.pages.last().map_or(0, |(_, n)| *n) + entries.len();
            let boundary = (*cursor, next_offset);
            // An Elo change may move the last row of this page. The old
            // downstream cursors (and therefore the page count) no longer apply.
            if self.known_cursors.get(cur_len) != Some(&boundary) {
                self.known_cursors.truncate(cur_len);
                self.known_cursors.push(boundary);
                self.known_total_pages = None;
            }
            if self.known_total_pages.is_some_and(|t| t <= cur_len + 1) {
                self.known_total_pages = None;
            }
        } else {
            self.known_cursors.truncate(cur_len);
            self.known_total_pages = Some(cur_len + 1);
        }
    }

    pub(crate) fn known_pages(&self, has_next: bool) -> usize {
        let current = self.pages.len() + 1;
        let discovered = self.known_cursors.len() + 1;
        let min_with_next = current + usize::from(has_next);
        self.known_total_pages
            .unwrap_or_else(|| discovered.max(min_with_next))
            .max(current)
    }

    fn jump_to_page(&mut self, target_page: usize) -> bool {
        if self.browsing_seasons || target_page == 0 {
            return false;
        }
        let current = self.pages.len() + 1;
        if target_page == current {
            return false;
        }
        if target_page == 1 {
            self.pages.clear();
            return true;
        }
        if target_page - 1 <= self.known_cursors.len() {
            self.pages = self.known_cursors[..target_page - 1].to_vec();
            return true;
        }
        false
    }

    fn turn_page(&mut self, board: Option<&api::Response>, forward: bool) -> bool {
        if !forward {
            return if self.browsing_seasons {
                self.season_pages.pop().is_some()
            } else {
                self.pages.pop().is_some()
            };
        }
        match board {
            Some(api::Response::Seasons { next: Some(id), .. }) if self.browsing_seasons => {
                self.season_pages.push(*id);
                true
            }
            Some(api::Response::Board {
                season,
                entries,
                next: Some(cursor),
            }) if !self.browsing_seasons => {
                let offset = self.pages.last().map_or(0, |(_, n)| *n) + entries.len();
                self.season = Some(season.clone());
                self.pages.push((*cursor, offset));
                self.sync_board_cursors(None);
                if self.known_cursors.len() < self.pages.len() {
                    self.known_cursors = self.pages.clone();
                }
                true
            }
            _ => false,
        }
    }
}

pub(super) fn install(app: &mut App) {
    use baylee_client_core::lobby::home::Stand;
    let mut ways = app.world_mut().get_resource_or_init::<super::home::Ways>();
    ways.ranked = Some(|state| {
        let open = state.draws_activities();
        let stand = if open { Stand::Open } else { Stand::Missing };
        (stand, open.then_some(Press::Ranked(Action::Open)))
    });
    app.add_systems(
        Update,
        (participants::poll, seat_decks::poll)
            .chain()
            .after(crate::DuelSet::Sync)
            .before(crate::DuelSet::Present),
    );
    #[cfg(feature = "dev-control")]
    visual_fixture::install(app);
    aura::install(app);
    app.add_systems(
        OnEnter(crate::DuelPhase::Finished),
        (
            receipt::bind.after(crate::hud::spawn_finish),
            native::close_game_transport,
        )
            .chain(),
    )
    .add_systems(OnEnter(crate::DuelPhase::Closed), native::clear_game_marker);
    app.add_systems(
        Update,
        native::poll
            .after(super::poll)
            .before(super::ui)
            .run_if(not(super::destination::away)),
    );
    app.add_systems(
        PostUpdate,
        inline::reveal_focus
            .after(bevy::ui::UiSystems::Layout)
            .run_if(in_state(crate::DuelPhase::Closed)),
    );
    app.add_systems(
        PostUpdate,
        (
            standing_preview::place,
            draw::scroll_self_into_view,
            draw::update_scroll_edges,
        )
            .chain()
            .after(bevy::ui::UiSystems::Layout)
            .before(bevy::ui::UiSystems::PostLayout),
    );
    app.add_systems(
        Update,
        (
            receipt::against_ai,
            sync_resolved_board,
            sync_known_cursors,
            process_jump_to_self,
            apply_player_defaults,
            draw::patch,
            draw::animate_refresh_button,
            inline::patch,
            picker::patch,
            queue::animate,
            aidesk::animate,
        )
            .chain()
            .after(super::ui)
            .run_if(in_state(crate::DuelPhase::Closed)),
    )
    .add_systems(
        Update,
        receipt::promotion
            .after(super::ui)
            .after(aidesk::animate)
            .run_if(
                in_state(crate::DuelPhase::Closed).or_else(in_state(crate::DuelPhase::Finished)),
            ),
    );
}

fn format_account_key(state: &LobbyState) -> String {
    state
        .central_handle()
        .and_then(|h| h.public_id)
        .map_or_else(
            || "_".to_owned(),
            |id| uuid::Uuid::from_bytes(id).to_string(),
        )
}

fn parse_format(s: &str) -> Option<Format> {
    match s {
        "standard" => Some(Format::Standard),
        "highlander" => Some(Format::Highlander),
        "commander" => Some(Format::Commander),
        _ => None,
    }
}

fn recall_last_format(
    state: &LobbyState,
    settings: Option<&crate::settings::ClientSettings>,
) -> Option<Format> {
    let settings = settings?;
    let key = format_account_key(state);
    settings
        .ranked_last_format
        .get(&key)
        .and_then(|s| parse_format(s))
}

fn remember_last_format(
    state: &LobbyState,
    settings: &mut Option<ResMut<crate::settings::ClientSettings>>,
    format: Format,
) {
    let Some(settings) = settings.as_mut() else {
        return;
    };
    let key = format_account_key(state);
    let value = format.as_str().to_owned();
    if settings.ranked_last_format.get(&key) != Some(&value) {
        settings.ranked_last_format.insert(key, value);
        settings.save();
    }
}

/// Applies resolved smart board selection (highest populated league for
/// unranked/guest visitors, or the ranked player's league and page)
/// or explicit pagination/self jumps unless the user has switched tabs away.
fn sync_resolved_board(mut state: ResMut<LobbyState>) {
    let Some(res) = state
        .bypass_change_detection()
        .ranked_net
        .board_resolved
        .take()
    else {
        return;
    };
    let state = state.bypass_change_detection();
    if state.ranked.browsing_seasons || (!res.explicit_jump && state.ranked.user_picked_league) {
        return;
    }
    // JumpToLast follows a cursor tied to the first response's season.
    let pinned_jump = res.explicit_jump
        && state.ranked.selected_season.is_none()
        && res.season == state.ranked.season.as_ref().map(|s| s.id);
    if (res.season != state.ranked.selected_season && !pinned_jump)
        || res.format != state.ranked.format
        || res.track != state.ranked.track
        || res.players != state.ranked.players
    {
        return;
    }
    if res.explicit_jump
        && !res.found_self
        && (res.league != state.ranked.league || res.division != state.ranked.division)
    {
        return;
    }
    state.ranked.league = res.league;
    state.ranked.division = res.division;
    state.ranked.pages = res.pages;
    if let Some(season) = res.response_season {
        state.ranked.season = Some(season);
    }
    state.ranked.awaiting_page_reply = false;
    state
        .ranked
        .sync_board_cursors(state.ranked_net.board.as_ref());
    state.ranked.last_synced_board_rev = state.ranked_net.revision;
    state.ranked.scroll_to_self = res.found_self;
    state.ranked.revision = state.ranked.revision.wrapping_add(1);
}

/// Keeps `known_cursors` and `known_total_pages` in step whenever a board reply arrives.
fn sync_known_cursors(mut state: ResMut<LobbyState>) {
    if state.hub != Hub::Ranked {
        return;
    }
    let net_rev = state.ranked_net.revision;
    if state.ranked_net.board_busy
        || state.ranked_net.board.is_none()
        || state.ranked.last_synced_board_rev == net_rev
    {
        return;
    }
    let state = state.bypass_change_detection();
    let ui = &mut state.ranked;
    ui.awaiting_page_reply = false;
    let before = (ui.known_cursors.len(), ui.known_total_pages);
    ui.sync_board_cursors(state.ranked_net.board.as_ref());
    ui.last_synced_board_rev = net_rev;
    if before != (ui.known_cursors.len(), ui.known_total_pages) {
        ui.revision = ui.revision.wrapping_add(1);
    }
}

/// Handles an explicit "Zu mir" quick-jump click, snapping directly if the
/// player's own row is already loaded or fetching their league and page.
fn process_jump_to_self(
    mut state: ResMut<LobbyState>,
    book: Option<Res<super::ranked_profile::Book>>,
) {
    if state.hub != Hub::Ranked || !state.ranked.jump_to_self_pending {
        return;
    }
    let state = state.bypass_change_detection();
    state.ranked.jump_to_self_pending = false;
    let Some(book) = book.as_deref() else {
        return;
    };
    let Some(own) = OwnTarget::read(book, &state.ranked) else {
        return;
    };
    if own.league == League::Unranked {
        return;
    }
    if !own.included_by(state.ranked.players) {
        state.ranked.players = api::ai::BoardPlayers::Everyone;
    }
    let already_loaded_here = state.ranked.league == own.league
        && state.ranked.division.is_none()
        && matches!(
            &state.ranked_net.board,
            Some(api::Response::Board { entries, .. })
                if entries
                    .iter()
                    .any(|row| row.account == own.account && (own.deck.is_none() || row.standing.deck == own.deck))
        );
    state.ranked.user_picked_league = false;
    state.ranked.following = Some(own);
    if already_loaded_here {
        state.ranked.scroll_to_self = true;
        state.ranked.revision = state.ranked.revision.wrapping_add(1);
        return;
    }
    load_own_league(state, own, true);
}

/// Central treats a division as a strict filter. Follow the player's row across
/// the same full league that the league tab opens. Only the division pills
/// narrow the list, including on subsequent refreshes.
fn load_own_league(state: &mut LobbyState, own: OwnTarget, explicit: bool) {
    let ui = &mut state.ranked;
    ui.league = own.league;
    ui.division = None;
    ui.reset_pages();
    ui.defaults_applied = true;
    ui.smart_init_pending = false;
    ui.smart_unranked_started = false;
    ui.revision = ui.revision.wrapping_add(1);
    if own.included_by(ui.players) {
        native::board_find_self(state, own, explicit);
    } else {
        // The player filter excludes us. Show its first page immediately,
        // avoiding a fruitless scan of the entire league.
        refresh(state);
    }
}

/// Applies smart leaderboard defaults when Ranked opens or format/track/players
/// change without overriding any manual league/division/page selection.
#[allow(clippy::too_many_lines)]
fn apply_player_defaults(
    mut state: ResMut<LobbyState>,
    book: Option<Res<super::ranked_profile::Book>>,
    settings: Option<Res<crate::settings::ClientSettings>>,
) {
    if state.hub != Hub::Ranked || state.ranked.browsing_seasons {
        return;
    }
    if state.ranked.defaults_applied {
        // A cached profile can precede Central's response by many frames.
        // Correct an automatic selection as soon as the fresh target arrives.
        let Some(previous) = state.ranked.following else {
            return;
        };
        if state.ranked.selected_season.is_some()
            || !state.has_central_account()
            || !book.as_ref().is_some_and(Res::is_changed)
            || book
                .as_deref()
                .and_then(|b| OwnTarget::read(b, &state.ranked))
                .is_none_or(|target| target == previous)
        {
            return;
        }
        state.bypass_change_detection().ranked.requeue_smart_init();
    }
    // Preserve tests or callers that populate `ranked_net.board` directly without `Action::Open`.
    if !state.ranked.smart_init_pending
        && (!state.has_central_account() || state.ranked_net.board.is_some())
    {
        return;
    }
    let state = state.bypass_change_detection();
    if state.ranked.user_picked_league {
        state.ranked.defaults_applied = true;
        state.ranked.smart_init_pending = false;
        return;
    }
    if !state.has_central_account() || book.is_none() {
        state.ranked.league = League::Champion;
        state.ranked.division = None;
        state.ranked.reset_pages();
        state.ranked.defaults_applied = true;
        state.ranked.smart_init_pending = false;
        state.ranked.smart_unranked_started = true;
        native::board_highest_populated(
            state,
            state.ranked.selected_season,
            state.ranked.format,
            state.ranked.track,
            state.ranked.players,
        );
        state.ranked.revision = state.ranked.revision.wrapping_add(1);
        return;
    }
    let book = book.as_deref().expect("checked is_some above");
    if !book.own_loaded() {
        if !state.ranked.smart_unranked_started {
            state.ranked.league = League::Champion;
            state.ranked.division = None;
            state.ranked.reset_pages();
            // Keep `smart_init_pending = true` so we jump to the signed-in player's
            // own league and page once `book.own_loaded()` becomes true.
            state.ranked.smart_unranked_started = true;
            native::board_highest_populated(
                state,
                state.ranked.selected_season,
                state.ranked.format,
                state.ranked.track,
                state.ranked.players,
            );
            state.ranked.revision = state.ranked.revision.wrapping_add(1);
        }
        return;
    }
    let stored_format = recall_last_format(state, settings.as_deref());
    if !state.ranked.user_picked_format
        && stored_format.is_none()
        && let Some(most_played) = book.own_most_played_format()
        && state.ranked.format != most_played
    {
        state.ranked.format = most_played;
        inline::follow_format(state, most_played);
        state.ranked.smart_unranked_started = false;
    }
    state.ranked.following = OwnTarget::read(book, &state.ranked);
    if let Some(own) = state.ranked.following
        && own.league != League::Unranked
    {
        load_own_league(state, own, false);
        return;
    }
    state.ranked.defaults_applied = true;
    state.ranked.smart_init_pending = false;
    if !state.ranked.smart_unranked_started {
        state.ranked.league = League::Champion;
        state.ranked.division = None;
        state.ranked.reset_pages();
        state.ranked.smart_unranked_started = true;
        native::board_highest_populated(
            state,
            state.ranked.selected_season,
            state.ranked.format,
            state.ranked.track,
            state.ranked.players,
        );
        state.ranked.revision = state.ranked.revision.wrapping_add(1);
    }
}

pub(super) fn refresh(state: &mut LobbyState) {
    let request = state.ranked.board_request();
    native::board(state, request);
}
/// Puts the open deck list away.
pub(super) fn put_away_picker(state: &mut LobbyState) {
    inline::escape(state);
}

pub(super) fn escape(state: &mut ResMut<LobbyState>) {
    if inline::escape(state.bypass_change_detection()) {
        return;
    }
    state.hub = state.ranked.previous;
}

fn open(cx: Cx<'_, '_, '_, '_, '_>) {
    if cx.state.hub == Hub::Ranked {
        return;
    }
    let previous = cx.state.hub;
    cx.state.ranked.previous = previous;
    cx.state.hub = Hub::Ranked;
    cx.state.header_menu = None;
    cx.state.front_menu = false;
    cx.state.lobby.park_caret();
    cx.state.ranked.reset_pages();
    cx.state.ranked.league = League::Champion;
    cx.state.ranked.division = None;
    cx.state.ranked.user_picked_league = false;
    cx.state.ranked.user_picked_format = false;
    cx.state.ranked.defaults_applied = false;
    cx.state.ranked.following = None;
    cx.state.ranked.smart_init_pending = true;
    cx.state.ranked.smart_unranked_started = false;
    cx.state.ranked.scroll_to_self = false;
    cx.state.ranked.jump_to_self_pending = false;
    cx.state.ranked_net.board = None;
    cx.state.ranked_net.board_error = None;
    cx.state.ranked_net.board_resolved = None;
    if let Some(last) = recall_last_format(cx.state, cx.settings.as_deref()) {
        cx.state.ranked.format = last;
    }
    choice::recall(cx.state, cx.settings.as_deref());
    // The page's desk reads the account's decks and its queue entry as it
    // opens, as the Play tile's desk did when it unfolded.
    inline::opened(cx.state, cx.mailbox);
}

fn toggle_seasons(state: &mut LobbyState) {
    let ui = &mut state.ranked;
    ui.browsing_seasons = !ui.browsing_seasons;
    ui.season_pages.clear();
    ui.scroll_to_self = false;
    if ui.browsing_seasons || ui.user_picked_league {
        ui.smart_init_pending = false;
        let request = ui.board_request();
        native::board(state, request);
    } else {
        ui.requeue_smart_init();
    }
}

#[allow(clippy::too_many_lines)]
pub(super) fn press(action: Action, cx: Cx<'_, '_, '_, '_, '_>) {
    if cx.state.hub == Hub::Ranked && cx.state.ranked.show_decks {
        if action == Action::Back {
            inline::escape(cx.state.bypass_change_detection());
            return;
        }
        if !matches!(
            action,
            Action::ToggleDecks | Action::DeckPage(_) | Action::Deck(_)
        ) {
            return;
        }
    }
    if action == Action::Open {
        open(cx);
        return;
    }
    if inline::owns(action) {
        inline::press(action, cx);
        return;
    }
    if cx.state.hub != Hub::Ranked {
        return;
    }
    if action == Action::Back {
        let previous = cx.state.ranked.previous;
        cx.state.hub = previous;
        return;
    }
    // A filter, a page and the network mailbox are local to the retained page.
    let state = cx.state.bypass_change_detection();
    if action == Action::Refresh {
        state.ranked.refresh_spin = state.ranked.refresh_spin.wrapping_add(1);
        if state.ranked_net.deck_rejection.is_some() {
            state.lobby.builder_mut().retry_pool_facts();
            crate::lobby::poolfacts::ask(state, cx.mailbox);
        }
        refresh(state);
        inline::refresh(state);
        state.ranked.revision = state.ranked.revision.wrapping_add(1);
        return;
    }
    if action == Action::JumpToSelf {
        if !state.ranked_net.board_busy {
            state.ranked.browsing_seasons = false;
            state.ranked.jump_to_self_pending = true;
            state.ranked.revision = state.ranked.revision.wrapping_add(1);
        }
        return;
    }
    // One format choice serves the ladder and the desk beside it.
    if let Action::Format(format) = action {
        inline::follow_format(state, format);
        remember_last_format(state, cx.settings, format);
        state.ranked.revision = state.ranked.revision.wrapping_add(1);
    }
    let board_snapshot = state.ranked_net.board.clone();
    let ui = &mut state.ranked;
    let mut reset_pages = false;
    match action {
        Action::Format(format) if ui.format != format => {
            ui.format = format;
            ui.user_picked_format = true;
            ui.scroll_to_self = false;
            ui.requeue_smart_init();
            reset_pages = true;
        }
        Action::Track(track) if ui.track != track => {
            ui.track = track;
            ui.scroll_to_self = false;
            ui.requeue_smart_init();
            reset_pages = true;
        }
        Action::League(league) => {
            ui.lock_manual_board();
            if ui.league != league || ui.division.is_some() {
                ui.league = league;
                ui.division = None;
                reset_pages = true;
            } else if state.ranked_net.board_busy || state.ranked_net.board_resolved.is_some() {
                // A smart lookup may still return a different league. Replace
                // its rows as well as its selection, even on a same-tab click.
                let request = ui.board_request();
                native::board(state, request);
            }
        }
        Action::Division(division) if ui.division != division => {
            ui.lock_manual_board();
            ui.division = division;
            reset_pages = true;
        }
        Action::Seasons => toggle_seasons(state),
        Action::Season(id) => {
            ui.selected_season = id;
            ui.scroll_to_self = false;
            ui.requeue_smart_init();
            reset_pages = true;
        }
        Action::Players(players) if ui.players != players => {
            ui.players = players;
            ui.scroll_to_self = false;
            ui.requeue_smart_init();
            reset_pages = true;
        }
        Action::Page(forward) => {
            if !ui.awaiting_page_reply {
                ui.sync_board_cursors(board_snapshot.as_ref());
            }
            if state.ranked_net.board_busy || !ui.turn_page(board_snapshot.as_ref(), forward) {
                return;
            }
            ui.lock_manual_board();
            ui.awaiting_page_reply = true;
            let request = ui.board_request();
            native::board(state, request);
            state.ranked.last_synced_board_rev = state.ranked_net.revision;
        }
        Action::JumpPage(target) => {
            if !ui.awaiting_page_reply {
                ui.sync_board_cursors(board_snapshot.as_ref());
            }
            if state.ranked_net.board_busy || !ui.jump_to_page(target) {
                return;
            }
            ui.lock_manual_board();
            ui.awaiting_page_reply = true;
            let request = ui.board_request();
            native::board(state, request);
            state.ranked.last_synced_board_rev = state.ranked_net.revision;
        }
        Action::LastPage => {
            if state.ranked_net.board_busy || ui.browsing_seasons {
                return;
            }
            if !ui.awaiting_page_reply {
                ui.sync_board_cursors(board_snapshot.as_ref());
            }
            if let Some(total) = ui.known_total_pages {
                if !ui.jump_to_page(total) {
                    return;
                }
                ui.lock_manual_board();
                ui.awaiting_page_reply = true;
                let request = ui.board_request();
                native::board(state, request);
                state.ranked.last_synced_board_rev = state.ranked_net.revision;
            } else if matches!(
                board_snapshot.as_ref(),
                Some(api::Response::Board { next: Some(_), .. })
            ) {
                ui.lock_manual_board();
                ui.awaiting_page_reply = true;
                let season = ui
                    .selected_season
                    .or_else(|| ui.season.as_ref().map(|s| s.id));
                let format = ui.format;
                let track = ui.track;
                let league = ui.league;
                let division = ui.division;
                let players = ui.players;
                let known = ui.known_cursors.clone();
                native::board_jump_to_last(
                    state, season, format, track, league, division, players, known,
                );
                state.ranked.last_synced_board_rev = state.ranked_net.revision;
            } else {
                return;
            }
        }
        _ => return,
    }
    if reset_pages {
        state.ranked.reset_pages();
        if !state.ranked.smart_init_pending {
            let request = state.ranked.board_request();
            native::board(state, request);
        }
    }
    state.ranked.revision = state.ranked.revision.wrapping_add(1);
}

pub(in crate::lobby) use inline::TileCaption;

fn join(state: &mut LobbyState) {
    if !state.has_central_account() || state.lobby.awaiting().is_some() || state.ranked_net.busy {
        return;
    }
    let format = queue::effective_format(state);
    if let Some((id, _)) = queue::selected(state) {
        // Keep a matching deck preview warm so `ArrivalDeck.rating` is already
        // staged on frame 1 of the pre-table loading screen (zero async pop-in).
        if !native::matches_deck(state, format, id) {
            native::clear_preview(state);
        }
        let ai = choice::current(state).wire();
        native::join(state, format, &id.to_string(), ai);
    }
}

pub(super) fn divisions(league: League) -> u8 {
    match league {
        League::Wood | League::Iron | League::Bronze | League::Silver => 3,
        League::Gold | League::Platinum | League::Diamond => 4,
        _ => 0,
    }
}
pub(crate) fn league_name(league: League, lang: Lang) -> &'static str {
    match league {
        League::Unranked => Phrase::RankedUnranked,
        League::Paper => Phrase::RankedPaper,
        League::Wood => Phrase::RankedWood,
        League::Iron => Phrase::RankedIron,
        League::Bronze => Phrase::RankedBronze,
        League::Silver => Phrase::RankedSilver,
        League::Gold => Phrase::RankedGold,
        League::Platinum => Phrase::RankedPlatinum,
        League::Diamond => Phrase::RankedDiamond,
        League::Master => Phrase::RankedMaster,
        League::Grandmaster => Phrase::RankedGrandmaster,
        League::Champion => Phrase::RankedChampion,
    }
    .text(lang)
}
pub(crate) fn format_name(format: Format, lang: Lang) -> &'static str {
    match format {
        Format::Standard => Phrase::PlayFormatStandard,
        Format::Highlander => Phrase::PlayFormatHighlander,
        Format::Commander => Phrase::FormatCommander,
    }
    .text(lang)
}
fn numeral(division: u8) -> &'static str {
    match division {
        1 => "I",
        2 => "II",
        3 => "III",
        4 => "IV",
        _ => "",
    }
}
pub(crate) fn rank_name(rank: api::Rank, lang: Lang) -> String {
    let league = league_name(rank.league, lang);
    if let Some(place) = rank.champion_place {
        format!("{league} #{place}")
    } else if let Some(division) = rank.division {
        format!("{league} {}", numeral(division))
    } else {
        league.to_string()
    }
}

#[cfg(test)]
mod win_rate_tests {
    #[test]
    fn the_win_rate_rounds_to_the_nearest_whole_percent() {
        assert_eq!(super::win_rate(0, 0), None, "no game, no rate");
        assert_eq!(super::win_rate(1, 3), Some(33));
        assert_eq!(super::win_rate(2, 3), Some(67));
        assert_eq!(super::win_rate(1, 8), Some(13), "12.5 rounds up");
        assert_eq!(super::win_rate(5, 5), Some(100));
        assert_eq!(super::win_rate(u32::MAX, u32::MAX), Some(100));
    }
}
