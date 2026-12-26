//! A gateway administrator's page (`docs/client-lobby.md`
//! §"Administration"): who is here, which games run and what they use, asked
//! of the gateway one is connected to. The header's gateway opens it for the
//! people Baylee Central calls this gateway's administrators, and only the
//! gateway decides what they may read or do: what the client knows of the
//! right ([`Right`]) hides or shows the door, nothing more.
//!
//! The page keeps its frame, its search and its rows while new answers come:
//! [`draw`] builds a tab once and then changes only what a row says.

use super::LobbyState;
use super::central;
use crate::DuelPhase;
use crate::net::{PendingTicket, Tickets, Unseen};
use crate::shellkit::focus::{Activated, FocusSystems, ShellField};
use crate::ui_button::{Clicks, UiButton};
use baylee_account::{Following, ListedGateway};
use baylee_client_core::administrator::Withheld;
use baylee_client_core::i18n::Phrase;
use baylee_client_core::manage::{
    GameSort, History, Kind, Live, Overview, PlayerSort, Role, Stage, Table, answers::Host,
    answers::Sample,
};
use baylee_client_core::wsticket::TicketAnswer;
use bevy::prelude::*;
use std::sync::{Arc, Mutex, PoisonError, mpsc};

mod charts;
mod draw;
mod question;
mod rows;
#[cfg(any(test, feature = "dev-control"))]
pub(crate) mod seed;
#[cfg(test)]
mod tests;
mod worker;

use worker::{Ask, AtGateway, Said, Trouble, What, Worker};

/// The longest reason a gateway passes on to the players.
const MAX_REASON: usize = 200;
/// How long a line about something done stands, in seconds.
const SAID_FOR: f64 = 8.0;
/// How often each answer is asked for while its tab shows it, in seconds.
const LIVE_EVERY: f64 = 5.0;
const METRICS_EVERY: f64 = 5.0;
const OVERVIEW_EVERY: f64 = 30.0;
const GATEWAYS_EVERY: f64 = 60.0;
/// How soon after a failure it is asked for again.
const AGAIN: f64 = 5.0;
/// How soon Central is asked about the right again when it said nothing.
const RIGHT_AGAIN: f64 = 60.0;

/// The page's tabs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Tab {
    #[default]
    Overview,
    Players,
    Games,
    Server,
    /// Every listed gateway's own counts, for Central's administrators.
    Gateways,
}

impl Tab {
    /// The tabs of somebody who looks as `role`.
    fn of(role: Option<Role>) -> &'static [Self] {
        const ALL: [Tab; 5] = [
            Tab::Overview,
            Tab::Players,
            Tab::Games,
            Tab::Server,
            Tab::Gateways,
        ];
        if role == Some(Role::Central) {
            &ALL
        } else {
            &ALL[..4]
        }
    }

    const fn phrase(self) -> Phrase {
        match self {
            Self::Overview => Phrase::ManageTabOverview,
            Self::Players => Phrase::ManageTabPlayers,
            Self::Games => Phrase::ManageTabGames,
            Self::Server => Phrase::ManageTabServer,
            Self::Gateways => Phrase::ManageTabGateways,
        }
    }
}

const PLAYER_SORTS: [(PlayerSort, Phrase); 3] = [
    (PlayerSort::Name, Phrase::ManageSortName),
    (PlayerSort::Longest, Phrase::ManageSortLongest),
    (PlayerSort::Place, Phrase::ManageSortPlace),
];

const GAME_SORTS: [(GameSort, Phrase); 4] = [
    (GameSort::Newest, Phrase::ManageSortNewest),
    (GameSort::Cpu, Phrase::ManageCpu),
    (GameSort::Memory, Phrase::ManageMemory),
    (GameSort::Slowest, Phrase::ManageSortSlowest),
];

/// What a control on the page does.
#[derive(Component, Clone, Debug, PartialEq, Eq)]
#[require(UiButton)]
pub(crate) enum Action {
    /// The `×`, `Esc`, or a press beside the page.
    Close,
    /// A press on the page itself, which closes nothing.
    Nothing,
    Tab(Tab),
    PlayerSort(PlayerSort),
    GameSort(GameSort),
    /// Follows a game unseen.
    Follow(String),
    /// Asks why a game is to be ended.
    End(String),
    /// Ends the game asked about.
    Confirm,
    /// Ends nothing.
    Cancel,
}

/// Which text the kit edits on the page.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Field {
    /// The search over the players or the games.
    Find,
    /// Why a game is ended.
    Reason,
}

/// A game somebody is about to end, or a table to close.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Ending {
    pub(crate) game: String,
    pub(crate) name: String,
    pub(crate) kind: Kind,
    /// How far it was when they asked. The order closes it however far it is.
    pub(crate) stage: Stage,
    /// The order is on its way.
    pub(crate) sent: bool,
    /// Why it was turned down.
    trouble: Option<Trouble>,
}

/// A line about the last thing done.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Line {
    text: Phrase,
    /// The table it is about.
    about: Option<String>,
    good: bool,
}

/// When something is asked for next, whether an answer is on its way, and what
/// came of asking.
#[derive(Clone, Copy, Debug, Default)]
struct Due {
    at: f64,
    asked: bool,
    /// When the last answer came: that is what the page shows.
    good: Option<f64>,
    /// Why there was none since.
    trouble: Option<Trouble>,
}

/// The page.
#[derive(Resource, Default)]
pub(crate) struct Page {
    open: bool,
    just_closed: bool,
    /// The page stands again after a game that was followed from it.
    back: bool,
    pub(crate) tab: Tab,
    player_sort: PlayerSort,
    game_sort: GameSort,
    find: String,
    worker: Option<Worker>,
    due: [Due; 4],
    /// What the gateway calls itself. It stays when the right ends, so that
    /// the page still says which gateway that was about.
    name: Option<String>,
    overview: Option<Overview>,
    pub(crate) live: Option<Live>,
    sample: Option<Sample>,
    host: Host,
    cores: u32,
    keep: usize,
    history: History,
    gateways: Option<Vec<ListedGateway>>,
    said: Option<Line>,
    said_until: f64,
    pub(crate) ending: Option<Ending>,
    /// The orders to end a game that are on their way, with its name: also when
    /// the question was put away before the answer.
    ordered: Vec<(String, (String, Stage))>,
    /// The game whose first ticket is on its way.
    following: Option<String>,
    /// Counts what changed, for the drawing.
    revision: u64,
}

impl Page {
    /// Opens the page.
    pub(crate) fn open(&mut self) {
        self.open = true;
        self.just_closed = false;
    }

    /// Whether the page stands.
    pub(crate) fn is_open(&self) -> bool {
        self.open
    }

    /// Whether the page has the keys: while it stands, and the frame it
    /// closed in.
    pub(crate) fn holds_keys(&self) -> bool {
        self.open || self.just_closed
    }

    fn role(&self) -> Option<Role> {
        self.overview.as_ref().map(|overview| overview.role)
    }

    /// Goes back to the first tab where the one in front is not this role's.
    fn keep_to_the_tabs(&mut self) {
        if !Tab::of(self.role()).contains(&self.tab) {
            self.tab = Tab::default();
        }
    }

    /// Puts the page away. Its session ends with it, unless a game followed
    /// from it still needs tickets.
    fn close(&mut self) {
        *self = Self {
            just_closed: true,
            back: self.back,
            tab: self.tab,
            player_sort: self.player_sort,
            game_sort: self.game_sort,
            revision: self.revision.wrapping_add(1),
            ..Self::default()
        };
    }

    fn say(&mut self, now: f64, line: Line) {
        self.said = Some(line);
        self.said_until = now + SAID_FOR;
        self.revision = self.revision.wrapping_add(1);
    }

    /// What of the answers the tab in front shows.
    fn wants(&self, what: usize) -> bool {
        match what {
            // The counts beside the tabs and the reader's role.
            OVERVIEW | LIVE => true,
            METRICS => matches!(self.tab, Tab::Overview | Tab::Games | Tab::Server),
            _ => self.tab == Tab::Gateways,
        }
    }

    /// What is wrong with what the tab in front shows, and since when it shows
    /// the same: a right that is over, wherever that was said, or the first of
    /// its answers that did not come.
    fn trouble(&self) -> Option<(Trouble, Option<f64>)> {
        let shown: &[usize] = match self.tab {
            Tab::Overview => &[OVERVIEW, LIVE, METRICS],
            Tab::Players => &[LIVE],
            Tab::Games | Tab::Server => &[LIVE, METRICS],
            Tab::Gateways => &[GATEWAYS],
        };
        let over = self
            .due
            .iter()
            .find(|due| due.trouble.is_some_and(Trouble::ends));
        over.or_else(|| {
            let mut shown = shown.iter().map(|what| &self.due[*what]);
            shown.find(|due| due.trouble.is_some())
        })
        .and_then(|due| Some((due.trouble?, due.good)))
    }

    fn table(&self, game: &str) -> Option<&Table> {
        self.live
            .as_ref()?
            .tables
            .iter()
            .find(|table| table.id == game)
    }
}

const OVERVIEW: usize = 0;
const LIVE: usize = 1;
const METRICS: usize = 2;
const GATEWAYS: usize = 3;

const fn slot(what: What) -> usize {
    match what {
        What::Overview => OVERVIEW,
        What::Live => LIVE,
        What::Metrics { .. } => METRICS,
        What::Gateways => GATEWAYS,
    }
}

/// The game `game`, followed unseen: the first dial takes the ticket already
/// bought, every later one asks for another, with Central's word of that
/// moment. Holding it keeps the administrator's session.
fn followed(game: &str, first: Following, asks: mpsc::SyncSender<Ask>) -> Unseen {
    let withheld = match &first {
        first if first.everything => None,
        first if first.switched_off() => Some(Withheld::SwitchedOff),
        _ => Some(Withheld::OtherVersion),
    };
    let first = Mutex::new(Some(first.ticket));
    let id = game.to_owned();
    let tickets: Tickets = Arc::new(move || {
        let (pending, give) = PendingTicket::promised();
        let bought = first.lock().unwrap_or_else(PoisonError::into_inner).take();
        if let Some(ticket) = bought {
            give(TicketAnswer::Ticket(ticket.as_str().to_owned()));
            return pending;
        }
        let ask = Ask::Ticket {
            game: id.clone(),
            give: Box::new(give),
        };
        if let Err(
            mpsc::TrySendError::Full(Ask::Ticket { give, .. })
            | mpsc::TrySendError::Disconnected(Ask::Ticket { give, .. }),
        ) = asks.try_send(ask)
        {
            give(TicketAnswer::Failed("the administration is gone".into()));
        }
        pending
    });
    Unseen {
        game: game.to_owned(),
        tickets,
        withheld,
    }
}

/// Whether Central calls the signed-in account an administrator of the
/// gateway it is connected to: asked once for each sign-in and gateway.
#[derive(Resource, Default)]
struct Right {
    whose: Option<(central::Handle, String)>,
    answer: Option<bool>,
    asking: Option<Mutex<mpsc::Receiver<Option<bool>>>>,
    again_at: f64,
}

/// Installs the page.
pub(super) fn install(app: &mut App) {
    app.init_resource::<Page>()
        .init_resource::<Right>()
        .add_systems(PreUpdate, |mut page: ResMut<Page>| {
            if page.just_closed {
                page.just_closed = false;
            }
        })
        .add_systems(
            Update,
            (act.before(FocusSystems), typed.after(FocusSystems)),
        )
        .add_systems(
            Update,
            (follow_the_right, ask, hear, draw::draw, question::draw)
                .chain()
                .after(act)
                .after(typed)
                .run_if(resource_exists::<crate::hud::UiFonts>),
        )
        // After layout, which says where the button is.
        .add_systems(PostUpdate, draw::reveal.after(bevy::ui::UiSystems::Layout))
        .add_systems(OnEnter(DuelPhase::Opening), leave_for_a_table)
        .add_systems(OnEnter(DuelPhase::Closed), back_from_a_table);
}

fn leave_for_a_table(state: Option<Res<LobbyState>>, mut page: ResMut<Page>) {
    if page.open {
        page.back = state.is_some_and(|state| state.unseen.is_some());
        page.close();
    }
}

/// A followed game over, its session goes, and the page stands again.
fn back_from_a_table(state: Option<ResMut<LobbyState>>, mut page: ResMut<Page>) {
    if let Some(mut state) = state
        && state.unseen.is_some()
    {
        state.unseen = None;
    }
    if std::mem::take(&mut page.back) {
        page.tab = Tab::Games;
        page.open();
    }
}

/// Keeps [`Right`] to the account and the gateway in front, and the header's
/// door with it.
fn follow_the_right(
    time: Res<Time>,
    state: Option<ResMut<LobbyState>>,
    mut right: ResMut<Right>,
    mut page: ResMut<Page>,
) {
    let Some(mut state) = state else { return };
    let now = time.elapsed_secs_f64();
    let right = right.bypass_change_detection();
    let whose = state
        .central_handle()
        .filter(central::Handle::is_active)
        .filter(|_| {
            !state.gateway.is_empty() && !state.lobby.offline() && state.lobby.token().is_some()
        })
        .map(|handle| (handle, state.gateway.clone()));
    let same = match (&right.whose, &whose) {
        (None, None) => true,
        (Some((was, at)), Some((is, now_at))) => was.same_session(is) && at == now_at,
        _ => false,
    };
    if !same {
        *right = Right {
            whose,
            ..Right::default()
        };
        if page.open {
            page.close();
        }
    }
    if let Some(answer) = right.asking.as_mut().and_then(|asking| {
        match asking
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner)
            .try_recv()
        {
            Ok(answer) => Some(answer),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => Some(None),
        }
    }) {
        right.asking = None;
        right.answer = answer;
        right.again_at = now + RIGHT_AGAIN;
    }
    if right.answer.is_none()
        && right.asking.is_none()
        && now >= right.again_at
        && let Some((handle, gateway)) = &right.whose
    {
        let (send, receive) = mpsc::sync_channel(1);
        let gateway = gateway.clone();
        if handle.submit(move |account| {
            let _ = send.send(account.administers(&gateway));
        }) {
            right.asking = Some(Mutex::new(receive));
        } else {
            right.again_at = now + RIGHT_AGAIN;
        }
    }
    // The page's own session says it first when the right ends.
    if matches!(page.trouble(), Some((Trouble::RightEnded, _))) && right.answer == Some(true) {
        right.answer = None;
        right.again_at = now + RIGHT_AGAIN;
    }
    let administers = right.answer == Some(true);
    if state.administers != administers {
        state.administers = administers;
    }
    if state.administration {
        state.administration = false;
        page.open();
    }
}

/// The page's presses and keys.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
fn act(
    time: Res<Time>,
    mut clicks: Clicks<Action>,
    mut keyed: MessageReader<Activated>,
    actions: Query<&Action>,
    codes: Option<Res<ButtonInput<KeyCode>>>,
    fields: Query<(&ShellField, &Field)>,
    mut page: ResMut<Page>,
) {
    let pressed: Vec<Action> = clicks
        .read()
        .into_iter()
        .chain(
            keyed
                .read()
                .filter(|a| a.by_key)
                .filter_map(|a| actions.get(a.entity).ok().cloned()),
        )
        .collect();
    if !page.open {
        return;
    }
    let escaped = codes.is_some_and(|codes| codes.just_pressed(KeyCode::Escape));
    let escape = escaped.then_some(if page.ending.is_some() {
        Action::Cancel
    } else {
        Action::Close
    });
    let now = time.elapsed_secs_f64();
    for action in pressed.into_iter().chain(escape) {
        match action {
            Action::Close => {
                page.close();
                return;
            }
            Action::Nothing => {}
            Action::Tab(tab) => {
                if page.tab != tab {
                    page.tab = tab;
                    page.find = String::new();
                }
            }
            Action::PlayerSort(sort) => page.player_sort = sort,
            Action::GameSort(sort) => page.game_sort = sort,
            Action::Follow(game) => follow(&mut page, &game, now),
            Action::End(game) => {
                let sent = page.ordered.iter().any(|(ordered, _)| *ordered == game);
                let asked = page.table(&game).map(|table| Ending {
                    game: table.id.clone(),
                    name: table.name.clone(),
                    kind: table.kind,
                    stage: table.state,
                    sent,
                    trouble: None,
                });
                page.ending = asked;
            }
            Action::Cancel => page.ending = None,
            Action::Confirm => {
                let reason = fields
                    .iter()
                    .find(|(_, field)| **field == Field::Reason)
                    .map_or_default(|(field, _)| field.value.trim().to_owned());
                end(&mut page, reason);
            }
        }
    }
}

/// Asks for the first ticket of `game`, one at a time.
fn follow(page: &mut Page, game: &str, now: f64) {
    if page.following.is_some() {
        return;
    }
    let asked = page.worker.as_ref().is_some_and(|worker| {
        worker.ask(Ask::Follow {
            game: game.to_owned(),
        })
    });
    if asked {
        page.following = Some(game.to_owned());
    } else {
        page.say(now, line_of(Trouble::Unreachable));
    }
}

/// Sends the order to end the game asked about.
fn end(page: &mut Page, reason: String) {
    let Some(ending) = page.ending.as_ref().filter(|ending| !ending.sent) else {
        return;
    };
    if reason.is_empty() {
        return;
    }
    let game = ending.game.clone();
    let order = (game.clone(), (ending.name.clone(), ending.stage));
    let asked = page
        .worker
        .as_ref()
        .is_some_and(|worker| worker.ask(Ask::End { game, reason }));
    if let Some(ending) = page.ending.as_mut() {
        ending.sent = asked;
        ending.trouble = (!asked).then_some(Trouble::Unreachable);
    }
    if asked {
        page.ordered.push(order);
    }
}

/// What is typed: the search follows it, and the reason stays within what the
/// gateway passes on.
fn typed(
    mut fields: Query<(&mut ShellField, &Field), Changed<ShellField>>,
    mut page: ResMut<Page>,
) {
    for (mut field, which) in &mut fields {
        match which {
            Field::Find => {
                if page.find != field.value {
                    page.find.clone_from(&field.value);
                }
            }
            Field::Reason => {
                if field.value.chars().count() > MAX_REASON {
                    field.value = field.value.chars().take(MAX_REASON).collect();
                }
            }
        }
    }
}

/// Asks for what the page shows and is due.
fn ask(time: Res<Time>, state: Option<Res<LobbyState>>, right: Res<Right>, mut page: ResMut<Page>) {
    if !page.open || state.is_none() {
        return;
    }
    let now = time.elapsed_secs_f64();
    let page = page.bypass_change_detection();
    if page.worker.is_none()
        && let Some((central, gateway)) = &right.whose
    {
        page.worker = Worker::start(AtGateway {
            central: central.clone(),
            gateway: gateway.clone(),
            session: None,
        });
    }
    for what in [
        What::Overview,
        What::Live,
        What::Metrics {
            since: page.history.since(),
        },
        What::Gateways,
    ] {
        let at = slot(what);
        if page.due[at].asked || now < page.due[at].at || !page.wants(at) {
            continue;
        }
        if page
            .worker
            .as_ref()
            .is_some_and(|worker| worker.ask(Ask::Read(what)))
        {
            page.due[at].asked = true;
        }
    }
}

/// Takes in what came back.
fn hear(time: Res<Time>, state: Option<ResMut<LobbyState>>, mut page: ResMut<Page>) {
    let now = time.elapsed_secs_f64();
    let mut state = state;
    if page.said.is_some() && now >= page.said_until {
        page.said = None;
        page.revision = page.revision.wrapping_add(1);
    }
    while let Some(said) = page
        .bypass_change_detection()
        .worker
        .as_mut()
        .and_then(Worker::said)
    {
        take(&mut page, state.as_deref_mut(), now, said);
    }
}

/// The line for an order that was carried out: which game ended, or which table
/// is closed.
fn carried_out(ordered: Option<(String, Stage)>) -> Line {
    let (about, stage) = ordered.unzip();
    Line {
        text: match stage {
            Some(Stage::Waiting | Stage::Drafting) => Phrase::ManageClosed,
            Some(Stage::Playing) | None => Phrase::ManageEnded,
        },
        about,
        good: true,
    }
}

fn take(page: &mut Page, state: Option<&mut LobbyState>, now: f64, said: Said) {
    page.revision = page.revision.wrapping_add(1);
    let answered = |page: &mut Page, what: usize, next: f64| {
        page.due[what] = Due {
            at: now + next,
            asked: false,
            good: Some(now),
            trouble: None,
        };
        // An answer says that the right stands.
        for due in &mut page.due {
            due.trouble.take_if(|trouble| trouble.ends());
        }
    };
    match said {
        Said::Overview(overview) => {
            answered(page, OVERVIEW, OVERVIEW_EVERY);
            page.name.clone_from(&overview.stats.gateway.name);
            page.overview = Some(*overview);
            page.keep_to_the_tabs();
        }
        Said::Live(live) => {
            answered(page, LIVE, LIVE_EVERY);
            page.live = Some(*live);
        }
        Said::Metrics(metrics) => {
            answered(page, METRICS, METRICS_EVERY);
            page.history.take(&metrics);
            page.keep = metrics.keep;
            page.cores = metrics.cores;
            page.host = metrics.host;
            page.sample = metrics.now;
        }
        Said::Gateways(gateways) => {
            answered(page, GATEWAYS, GATEWAYS_EVERY);
            page.gateways = Some(gateways);
        }
        Said::Failed(what, trouble) => {
            let due = &mut page.due[slot(what)];
            *due = Due {
                at: now + AGAIN,
                asked: false,
                trouble: Some(trouble),
                ..*due
            };
            // What was read under a right that is over is shown no longer.
            if trouble.ends() {
                for due in &mut page.due {
                    due.good = None;
                }
                page.overview = None;
                page.gateways = None;
                page.live = None;
                page.sample = None;
                page.history = History::default();
                page.ending = None;
                page.keep_to_the_tabs();
            }
        }
        Said::Ended(game, done) => {
            page.due[LIVE].at = now;
            let at = page
                .ordered
                .iter()
                .position(|(ordered, _)| *ordered == game);
            let ordered = at.map(|at| page.ordered.swap_remove(at).1);
            let asked = page.ending.as_mut().filter(|asked| asked.game == game);
            match (done, asked) {
                (Err(trouble), Some(asked)) if trouble != Trouble::NotNow => {
                    asked.sent = false;
                    asked.trouble = Some(trouble);
                }
                (done, asked) => {
                    if asked.is_some() {
                        page.ending = None;
                    }
                    page.say(now, done.map_or_else(line_of, |()| carried_out(ordered)));
                }
            }
        }
        Said::Followed(game, ticket) => {
            if page.following.as_deref() != Some(game.as_str()) {
                return;
            }
            page.following = None;
            match ticket {
                Ok(following) => sit_unseen(page, state, now, &game, following),
                Err(trouble) => {
                    page.due[LIVE].at = now;
                    page.say(now, line_of(trouble));
                }
            }
        }
    }
}

/// Opens the followed game's table.
fn sit_unseen(
    page: &mut Page,
    state: Option<&mut LobbyState>,
    now: f64,
    game: &str,
    following: Following,
) {
    let (Some(state), Some(asks)) = (state, page.worker.as_ref().map(Worker::asks)) else {
        return;
    };
    if state.lobby.watch_table(game) {
        state.unseen = Some(followed(game, following, asks));
    } else {
        page.say(now, line_of(Trouble::Busy));
    }
}

fn line_of(trouble: Trouble) -> Line {
    Line {
        text: trouble.phrase(),
        about: None,
        good: false,
    }
}
