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

mod aidesk;
pub(crate) mod aura;
pub(crate) mod board;
mod choice;
mod draw;
mod inline;
pub(crate) mod native;
mod participants;
mod preview;
mod queue;
mod receipt;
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
fn win_rate(wins: u32, games: u32) -> Option<u32> {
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
        "deck-choice",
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
    smart_init_pending: bool,
    smart_unranked_started: bool,
    scroll_to_self: bool,
    // Pin subsequent cursor pages to the season that produced the first page.
    season: Option<api::Season>,
    selected_season: Option<api::Id>,
    browsing_seasons: bool,
    season_pages: Vec<api::Id>,
    // For Back, store the cursor used for each visited page and its ordinal offset.
    pages: Vec<(Cursor, usize)>,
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
            smart_init_pending: false,
            smart_unranked_started: false,
            scroll_to_self: false,
            season: None,
            selected_season: None,
            browsing_seasons: false,
            season_pages: Vec::new(),
            pages: Vec::new(),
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
        api::Request::Board {
            season: self
                .selected_season
                .or_else(|| self.season.as_ref().map(|s| s.id)),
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
                true
            }
            _ => false,
        }
    }
}

pub(super) fn install(app: &mut App) {
    app.add_systems(
        Update,
        participants::poll
            .after(crate::DuelSet::Sync)
            .before(crate::DuelSet::Present),
    );
    #[cfg(feature = "dev-control")]
    visual_fixture::install(app);
    aura::install(app);
    app.add_systems(
        OnEnter(crate::DuelPhase::Finished),
        native::close_game_transport,
    )
    .add_systems(OnEnter(crate::DuelPhase::Closed), native::clear_game_marker);
    app.add_systems(Update, native::poll.after(super::poll).before(super::ui));
    app.add_systems(
        PostUpdate,
        inline::reveal_focus
            .after(bevy::ui::UiSystems::Layout)
            .run_if(in_state(crate::DuelPhase::Closed)),
    );
    app.add_systems(
        PostUpdate,
        (standing_preview::place, draw::scroll_self_into_view)
            .after(bevy::ui::UiSystems::Layout)
            .before(bevy::ui::UiSystems::PostLayout),
    );
    app.add_systems(
        Update,
        (
            receipt::against_ai,
            sync_resolved_board,
            apply_player_defaults,
            draw::patch,
            inline::patch,
            queue::animate,
            aidesk::animate,
            receipt::promotion,
        )
            .chain()
            .after(super::ui)
            .run_if(in_state(crate::DuelPhase::Closed)),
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
/// unranked/guest visitors, or the ranked player's exact league/division/page)
/// unless the user has manually changed tabs in the meantime.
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
    if state.ranked.user_picked_league || state.ranked.browsing_seasons {
        return;
    }
    if res.season != state.ranked.selected_season
        || res.format != state.ranked.format
        || res.track != state.ranked.track
        || res.players != state.ranked.players
    {
        return;
    }
    state.ranked.league = res.league;
    state.ranked.division = res.division;
    state.ranked.pages = res.pages;
    if let Some(season) = res.response_season {
        state.ranked.season = Some(season);
    }
    state.ranked.scroll_to_self = res.found_self;
    state.ranked.revision = state.ranked.revision.wrapping_add(1);
}

/// Applies smart leaderboard defaults when Ranked opens or format/track/players
/// change without overriding any manual league/division/page selection.
#[allow(clippy::too_many_lines)]
fn apply_player_defaults(
    mut state: ResMut<LobbyState>,
    book: Option<Res<super::ranked_profile::Book>>,
    settings: Option<Res<crate::settings::ClientSettings>>,
) {
    if state.hub != Hub::Ranked || state.ranked.defaults_applied {
        return;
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
            // own league/division/page once `book.own_loaded()` becomes true.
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
    let own_standing = book.own_standing(state.ranked.format, state.ranked.track);
    let own_account = book
        .own_account_id()
        .or_else(|| state.central_handle().and_then(|h| h.public_id));
    if let (Some(own), Some(account)) = (own_standing, own_account)
        && own.rank.league != League::Unranked
    {
        state.ranked.league = own.rank.league;
        state.ranked.division = own.rank.division;
        state.ranked.reset_pages();
        state.ranked.defaults_applied = true;
        state.ranked.smart_init_pending = false;
        state.ranked.smart_unranked_started = false;
        let deck = (state.ranked.track == Track::Deck)
            .then_some(own.deck)
            .flatten();
        native::board_find_self(
            state,
            state.ranked.selected_season,
            state.ranked.format,
            state.ranked.track,
            own.rank.league,
            own.rank.division,
            state.ranked.players,
            account,
            deck,
        );
        state.ranked.revision = state.ranked.revision.wrapping_add(1);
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
    cx.state.ranked.smart_init_pending = true;
    cx.state.ranked.smart_unranked_started = false;
    cx.state.ranked.scroll_to_self = false;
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

pub(super) fn press(action: Action, cx: Cx<'_, '_, '_, '_, '_>) {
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
        refresh(state);
        inline::refresh(state);
        state.ranked.revision = state.ranked.revision.wrapping_add(1);
        return;
    }
    // One format choice serves the ladder and the desk beside it.
    if let Action::Format(format) = action {
        inline::follow_format(state, format);
        remember_last_format(state, cx.settings, format);
        state.ranked.revision = state.ranked.revision.wrapping_add(1);
    }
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
            if ui.league != league {
                ui.league = league;
                ui.division = None;
                reset_pages = true;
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
            if state.ranked_net.board_busy
                || !ui.turn_page(state.ranked_net.board.as_ref(), forward)
            {
                return;
            }
            ui.lock_manual_board();
            let request = ui.board_request();
            native::board(state, request);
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
