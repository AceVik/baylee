//! A gateway administrator's page (`docs/client-lobby/admin.md`
//! §"Administration"): who is here, which games run and what they use, asked
//! of the gateway one is connected to. The header's gateway opens it for the
//! people Baylee Central calls this gateway's administrators, and only the
//! gateway decides what they may read or do: what the client knows of the
//! right ([`Right`]) hides or shows the door, nothing more. At any other
//! gateway the popover has a door for Central's own administrators, behind
//! which only Central's sections stand.
//!
//! What the page says is `baylee_client_core::manage::desk`'s: which section
//! stands in front, its tiles, charts and tables in words, and what a press
//! does. Here it is asked for ([`worker`]), drawn ([`draw`], [`blocks`],
//! [`table`], [`plot`]) and pressed.

use super::LobbyState;
use super::central;
use super::front::door::CommunityRow;
use super::header::RetainedHeader;
use super::shell::{LobbyRoot, RankedDesk};
use crate::DuelPhase;
use crate::net::{PendingTicket, Tickets, Unseen};
use crate::settings::ClientSettings;
use crate::shellkit::focus::{Activated, FocusSystems, ShellField};
use crate::ui_button::{Clicks, UiButton};
use crate::wallclock;
use baylee_account::{Administration, Following};
use baylee_client_core::administrator::Withheld;
use baylee_client_core::i18n::Lang;
use baylee_client_core::manage::desk::moments::Clock;
use baylee_client_core::manage::desk::orders::Asked;
use baylee_client_core::manage::desk::section::Rights;
use baylee_client_core::manage::desk::sheet::{Block, Plot, Tone};
use baylee_client_core::manage::desk::wanted::{Slot, Trouble, Wanted};
use baylee_client_core::manage::desk::{Act, Desk, Effect, Sheet};
use baylee_client_core::wsticket::TicketAnswer;
use bevy::prelude::*;
use std::sync::{Arc, Mutex, PoisonError, mpsc};

mod blocks;
mod code;
pub(super) mod draw;
mod gauges;
mod keys;
mod lines;
mod look;
mod paint;
mod picture;
mod plot;
mod prose;
mod question;
#[cfg(any(test, feature = "dev-control"))]
pub(crate) mod seed;
pub(crate) mod stops;
mod table;
#[cfg(test)]
mod tests;
pub(super) mod watched;
mod worker;

use worker::{Ask, AtGateway, Said, Worker};

/// How soon Central is asked about the right again when it said nothing. Until it
/// answers, the page cannot be opened.
const RIGHT_AGAIN: f64 = 10.0;
/// How soon after the right ended.
const RIGHT_LATER: f64 = 60.0;

/// What a control on the page does.
#[derive(Component, Clone, Debug, PartialEq, Eq)]
#[require(UiButton)]
pub(crate) enum Action {
    /// The `×`, `Esc`, or a press beside the page.
    Close,
    /// Ask for current readings without repeating an order.
    Refresh,
    /// A press on the page itself, which closes nothing.
    Nothing,
    /// Something of the page's own.
    Do(Act),
    /// Opens the thing the chart shows where one points.
    Pointed(&'static str),
    /// Ask about an external address or inspect a picture.
    Look(look::Preview),
    /// Open the exact address in the question.
    Visit(baylee_client_core::manage::desk::prose::Address),
    /// Close the closer look.
    Dismiss,
    /// Magnify the open picture or step back towards its original fit.
    Zoom(bool),
}

/// Which text the kit edits on the page.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Field {
    /// The search over what a section lists.
    Find,
    /// What is typed under a question.
    Reason,
    /// Search kept by just one viewer.
    Source,
}

/// What a page was said for: another of these, and it is said again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Saying {
    revision: u64,
    lang: Lang,
    second: i64,
}

/// How often the store hears that the page still stands, in seconds.
const NOTED_EVERY: i64 = 600;

/// The page.
#[derive(Resource, Default)]
pub(crate) struct Page {
    open: bool,
    just_closed: bool,
    preview: Option<look::Preview>,
    zoom: u8,
    /// The page stands again after a game that was followed from it.
    back: bool,
    /// When the store last heard of this visit, in Unix seconds.
    noted: Option<i64>,
    pub(crate) desk: Desk,
    /// What it says.
    sheet: Option<(Saying, Arc<Sheet>)>,
    /// Where one points at a chart.
    pointed: plot::Pointed,
    worker: Option<Worker>,
    /// Only the originating field may receive a delayed paste.
    paste: Option<(Entity, bevy::clipboard::ClipboardRead)>,
    /// The game whose first ticket is on its way.
    following: Option<String>,
    /// Who answers in place of the servers.
    #[cfg(any(test, feature = "dev-control"))]
    made_up: Option<seed::Stood>,
}

impl Page {
    /// Opens the page.
    pub(crate) fn open(&mut self, now: f64) {
        self.open = true;
        self.just_closed = false;
        self.noted = None;
        self.desk.opened(now);
    }

    /// Whether the page stands.
    pub(crate) fn is_open(&self) -> bool {
        self.open
    }

    /// Whether the page stands and asks the administrator something.
    pub(crate) fn asks_something(&self) -> bool {
        self.open && (self.desk.asked().is_some() || self.preview.is_some())
    }

    /// Whether the page has the keys: while it stands, and the frame it
    /// closed in.
    pub(crate) fn holds_keys(&self) -> bool {
        self.open || self.just_closed
    }

    /// Puts the page away. Its session ends with it, unless a game followed
    /// from it still needs tickets; what was read goes with it.
    fn close(&mut self) {
        *self = Self {
            just_closed: true,
            back: self.back,
            desk: self.desk.put_away(),
            ..Self::default()
        };
    }

    /// The gateway said that the right is over.
    fn right_ended(&self) -> bool {
        let slot = self.desk.answers().of(&Wanted::Overview);
        self.open && slot.and_then(Slot::trouble) == Some(Trouble::RightEnded)
    }

    /// What it says.
    pub(crate) fn sheet(&self) -> Option<&Arc<Sheet>> {
        self.sheet.as_ref().map(|(_, sheet)| sheet)
    }

    #[cfg_attr(
        not(any(test, feature = "dev-control")),
        expect(clippy::unused_self, reason = "only a made-up stand has its own clock")
    )]
    fn clock(&self) -> Clock {
        #[cfg(any(test, feature = "dev-control"))]
        if self.made_up.is_some() {
            return seed::CLOCK;
        }
        Clock {
            now: wallclock::unix(),
            offset: wallclock::offset(),
        }
    }

    /// Says the page again where it has something else to say.
    fn say(&mut self, lang: Lang, now: f64) {
        let clock = self.clock();
        let saying = Saying {
            revision: self.desk.revision(),
            lang,
            second: now as i64,
        };
        if self.sheet.as_ref().is_none_or(|(said, _)| *said != saying) {
            let sheet = self.desk.sheet(lang, clock, now);
            #[cfg(any(test, feature = "dev-control"))]
            let sheet = seed::preview(self.made_up.as_ref(), sheet, lang);
            // The same words leave everything as it stands.
            let sheet = match self.sheet.take() {
                Some((_, was)) if *was == sheet => was,
                _ => Arc::new(sheet),
            };
            self.sheet = Some((saying, sheet));
        }
    }

    /// Whether somebody else than the servers answers.
    #[cfg_attr(
        not(any(test, feature = "dev-control")),
        expect(clippy::unused_self, reason = "nothing is made up in what ships")
    )]
    fn is_made_up(&self) -> bool {
        #[cfg(any(test, feature = "dev-control"))]
        return self.made_up.is_some();
        #[cfg(not(any(test, feature = "dev-control")))]
        false
    }

    /// What the chart `id` opens where one points.
    fn opens(&self, id: &str) -> Option<Act> {
        fn of<'a>(block: &'a Block, id: &str) -> Option<&'a Plot> {
            match block {
                Block::Plot(plot) if plot.id == id => Some(plot),
                Block::Halves(a, b) => of(a, id).or_else(|| of(b, id)),
                _ => None,
            }
        }
        let plot = self
            .sheet()?
            .blocks
            .iter()
            .find_map(|block| of(block, id))?;
        plot.opens.get(self.pointed.at(id)?).cloned()
    }

    fn asks(&self, ask: Ask) -> bool {
        self.worker.as_ref().is_some_and(|worker| worker.ask(ask))
    }
}

/// The session at the gateway behind the game followed unseen, as it stands: for
/// what else its table asks there, what its seats wear
/// ([`super::advent_table::HomeSeat::follow`]).
#[derive(Resource, Clone)]
pub(super) struct Administrators(
    pub(super) Arc<dyn Fn() -> Option<Arc<Administration>> + Send + Sync>,
);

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
    open_after_proof: bool,
    whose: Option<(central::Handle, String)>,
    answer: Option<bool>,
    asking: Option<Mutex<mpsc::Receiver<Told>>>,
    again_at: f64,
}

impl Right {
    /// Takes what Central said.
    fn told(&mut self, answer: Told, state: &mut LobbyState, page: &mut Page, now: f64) {
        self.asking = None;
        self.answer = answer.gateway;
        let central = answer.central == Some(true);
        state.administers_central = central;
        if answer.central.is_some() && !page.is_made_up() {
            let gateway = page.desk.rights().gateway;
            page.desk.grant(Rights {
                gateway,
                central: answer.central,
            });
        }
        if std::mem::take(&mut self.open_after_proof) && (answer.gateway == Some(true) || central) {
            state.administration = true;
        }
        self.again_at = now + RIGHT_AGAIN;
    }
}

/// What Central said of an account's rights; none while it does not say.
#[derive(Clone, Copy, Default)]
struct Told {
    /// It administers this gateway.
    gateway: Option<bool>,
    /// It is one of Central's administrators. Asked where it does not administer
    /// the gateway: there the page itself learns it.
    central: Option<bool>,
}

/// Asks Central for the rights of `account` at `gateway`.
async fn rights(account: &mut baylee_account::clerk::Clerk, gateway: String) -> Told {
    let gateway = account.administers(gateway).await;
    let central = if gateway == Some(false) {
        match account
            .administration(baylee_account::admin::client::Ask::Overview {})
            .await
        {
            Ok(_) => Some(true),
            Err(baylee_account::Error::Rejected) => Some(false),
            // Half an answer is none: both are asked for again.
            Err(_) => return Told::default(),
        }
    } else {
        None
    };
    Told { gateway, central }
}

/// Installs the page.
pub(super) fn install(app: &mut App) {
    app.init_resource::<Page>()
        .init_resource::<Right>()
        .init_resource::<watched::Watched>()
        .add_systems(Update, watched::learn)
        .add_systems(PreUpdate, |mut page: ResMut<Page>| {
            if page.just_closed {
                page.just_closed = false;
            }
        })
        .add_systems(
            Update,
            (
                keys::turn.after(super::shortcuts::write_stack).before(act),
                keys::shortcuts
                    .after(super::shortcuts::write_stack)
                    .before(act),
                keys::paste.after(FocusSystems).before(typed),
                act.before(FocusSystems),
                typed.after(FocusSystems),
            ),
        )
        .add_systems(
            Update,
            (
                follow_the_right,
                hear,
                note_the_visit,
                ask,
                draw::draw,
                table::window.after(baylee_client_kit::scroll::scroll_lists),
                code::update.after(baylee_client_kit::scroll::scroll_lists),
                picture::update,
                picture::position,
                question::draw,
                clear_behind,
            )
                .chain()
                .after(act)
                .after(typed)
                .run_if(resource_exists::<crate::hud::UiFonts>),
        )
        // After layout, which says how large a chart is and where a button is.
        .add_systems(
            PostUpdate,
            (draw::show_current, draw::reveal, plot::paint, plot::point)
                .chain()
                .after(bevy::ui::UiSystems::Layout)
                .before(bevy::ui::UiSystems::PostLayout),
        )
        .add_systems(OnEnter(DuelPhase::Opening), leave_for_a_table)
        .add_systems(OnEnter(DuelPhase::Closed), back_from_a_table);
}

fn leave_for_a_table(state: Option<Res<LobbyState>>, mut page: ResMut<Page>) {
    if page.open {
        page.back = state.is_some_and(|state| state.unseen.is_some());
        page.close();
    }
}

/// What of the lobby steps back while the page stands over it. The parts the
/// lobby keeps when it is drawn anew are named beside its root: moved to a
/// hidden root they stay visible (Bevy's `visibility_propagate_system` takes
/// them for parts without a parent).
type Behind = (
    Or<(With<LobbyRoot>, With<RankedDesk>, With<CommunityRow>)>,
    Without<RetainedHeader>,
);

/// The lobby steps back while the page stands over it: its words would show
/// through the page's glass. The header stays.
fn clear_behind(
    page: Res<Page>,
    mut lobby: Query<&mut Visibility, Behind>,
    mut header: Query<&mut Visibility, With<RetainedHeader>>,
) {
    let (behind, over) = if page.open {
        (Visibility::Hidden, Visibility::Visible)
    } else {
        (Visibility::Inherited, Visibility::Inherited)
    };
    for mut seen in &mut lobby {
        seen.set_if_neq(behind);
    }
    for mut seen in &mut header {
        seen.set_if_neq(over);
    }
}

/// A followed game over, its session goes, and the page stands again where one
/// left it.
fn back_from_a_table(time: Res<Time>, state: Option<ResMut<LobbyState>>, mut page: ResMut<Page>) {
    if let Some(mut state) = state
        && state.unseen.is_some()
    {
        state.unseen = None;
    }
    if std::mem::take(&mut page.back) {
        page.open(time.elapsed_secs_f64());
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
        // Another account, or another gateway: nothing of this one's stays.
        let was = std::mem::take(&mut *page);
        page.just_closed = was.open || was.just_closed;
        if state.administers_central {
            state.administers_central = false;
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
            Err(mpsc::TryRecvError::Disconnected) => Some(Told::default()),
        }
    }) {
        right.told(answer, &mut state, &mut page, now);
    }
    if state.quick().is_some_and(|view| view.unproven) {
        right.answer = None;
        right.again_at = now;
        if state
            .quick()
            .is_some_and(|view| view.intent == Some(super::quick::Act::CheckAdministration))
        {
            if let Some(central) = &mut state.central {
                central.quick.intent = None;
            }
            if let Some((handle, gateway)) = &right.whose
                && right.asking.is_none()
            {
                let gateway = gateway.clone();
                let (send, receive) = mpsc::sync_channel(1);
                if handle.submit(async move |account| {
                    let _ = send.send(rights(account, gateway).await);
                }) {
                    right.open_after_proof = true;
                    right.asking = Some(Mutex::new(receive));
                }
            }
        }
    } else if right.answer.is_none()
        && right.asking.is_none()
        && now >= right.again_at
        && let Some((handle, gateway)) = &right.whose
    {
        let (send, receive) = mpsc::sync_channel(1);
        let gateway = gateway.clone();
        if handle.submit(async move |account| {
            let _ = send.send(rights(account, gateway).await);
        }) {
            right.asking = Some(Mutex::new(receive));
        } else {
            right.again_at = now + RIGHT_AGAIN;
        }
    }
    // The page's own session says it first when the right ends.
    if page.right_ended() && right.answer == Some(true) {
        right.answer = None;
        right.again_at = now + RIGHT_LATER;
    }
    let administers = right.answer == Some(true);
    if state.administers != administers {
        state.administers = administers;
    }
    if page.desk.rights().gateway != administers && !page.is_made_up() {
        let central = page.desk.rights().central;
        let gateway = administers || page.open;
        page.desk.grant(Rights { gateway, central });
    }
    if state.administration {
        state.administration = false;
        page.open(now);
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
    mut fields: Query<(&mut ShellField, &Field)>,
    mut state: Option<ResMut<LobbyState>>,
    mut page: ResMut<Page>,
    mut clipboard: Option<ResMut<bevy::clipboard::Clipboard>>,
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
    let escape = escaped.then_some(if page.preview.is_some() {
        Action::Dismiss
    } else if page.desk.asked().is_some() {
        Action::Do(Act::Cancel)
    } else {
        Action::Close
    });
    let now = time.elapsed_secs_f64();
    let lang = state.as_deref().map_or_default(|state| state.lobby.lang());
    for action in pressed.into_iter().chain(escape) {
        if page.preview.is_some() {
            look::answer(&mut page, &action, state.as_deref());
            return;
        }
        let act = match action {
            Action::Look(preview) => {
                if !page.asks_something() && !page.right_ended() {
                    page.preview = Some(preview);
                    page.zoom = 0;
                }
                return;
            }
            Action::Visit(_) | Action::Dismiss | Action::Zoom(_) | Action::Nothing => continue,
            Action::Close => {
                page.close();
                return;
            }
            Action::Refresh => {
                if !page.asks_something()
                    && !page.right_ended()
                    && let Some(sheet) = page.sheet().cloned()
                {
                    page.desk.refresh(&sheet);
                }
                continue;
            }
            Action::Pointed(chart) => match page.opens(chart) {
                Some(act) => act,
                None => continue,
            },
            Action::Do(act) => act,
        };
        let text = fields
            .iter()
            .find(|(_, field)| **field == Field::Reason)
            .map_or_default(|(field, _)| field.value.clone());
        let clock = page.clock();
        let receipt = act == Act::CopyReceipt;
        for effect in page.desk.press(act, &text, lang, clock, now) {
            match effect {
                Effect::Copy(value) if receipt => {
                    // A one-time reply must never wait in the lobby's output queue.
                    let copied = clipboard
                        .as_deref_mut()
                        .is_some_and(|c| c.set_text(value).is_ok());
                    let (message, tone) = if copied {
                        (baylee_client_core::i18n::Phrase::ExportCopied, Tone::Good)
                    } else {
                        (
                            baylee_client_core::i18n::Phrase::ReportCopyFailed,
                            Tone::Bad,
                        )
                    };
                    page.desk.say(message.text(lang).into(), tone, now);
                }
                Effect::Cleared => {
                    for (mut field, which) in &mut fields {
                        if *which == Field::Find && !field.value.is_empty() {
                            field.value.clear();
                        }
                    }
                }
                Effect::Typed(text) => {
                    for (mut field, which) in &mut fields {
                        if *which == Field::Find {
                            field.value.clone_from(&text);
                        }
                    }
                }
                effect => carry_out(&mut page, state.as_deref_mut(), effect, now),
            }
        }
    }
}

/// Does what a press came to.
fn carry_out(page: &mut Page, state: Option<&mut LobbyState>, effect: Effect, now: f64) {
    let lang = state.as_ref().map_or_default(|state| state.lobby.lang());
    match (effect, state) {
        (Effect::Copy(text), Some(state)) => state.clipboard_out = Some(text),
        (Effect::Link(link), Some(state)) => super::source::open_address(link, state),
        (Effect::Do(deed), _) => {
            if page.is_made_up() && page.worker.is_none() {
                page.desk.carried(Ok(()), lang, now);
            } else if !page.asks(Ask::Do(deed)) {
                page.desk.carried(Err(Trouble::Unreachable), lang, now);
            }
        }
        (Effect::Follow(game), _) => {
            // One at a time.
            if page.following.is_none() {
                if page.asks(Ask::Follow { game: game.clone() }) {
                    page.following = Some(game);
                } else {
                    fails(page, Trouble::Unreachable, lang, now);
                }
            }
        }
        _ => {}
    }
}

fn fails(page: &mut Page, trouble: Trouble, lang: Lang, now: f64) {
    let text = trouble.phrase().text(lang).to_owned();
    page.desk.say(text, Tone::Bad, now);
}

/// What is typed: the search follows it, and the text under a question stays
/// within what its server takes.
fn typed(
    time: Res<Time>,
    mut fields: Query<(&mut ShellField, &Field), Changed<ShellField>>,
    mut page: ResMut<Page>,
) {
    if !page.open {
        return;
    }
    for (mut field, which) in &mut fields {
        match which {
            Field::Find => {
                if page.desk.find() != field.value {
                    let now = time.elapsed_secs_f64();
                    page.desk.typed(&field.value, now);
                }
            }
            Field::Reason => {
                let most = page.desk.asked().map_or(0, Asked::most);
                if field.value.chars().count() > most {
                    field.value = field.value.chars().take(most).collect();
                }
            }
            Field::Source => {
                if let Some((end, _)) = field.value.char_indices().nth(4_000) {
                    field.value.truncate(end);
                }
            }
        }
    }
}

/// Keeps when the page was looked at, and tells it since when it has not been.
fn note_the_visit(
    state: Option<Res<LobbyState>>,
    settings: Option<ResMut<ClientSettings>>,
    mut page: ResMut<Page>,
) {
    let (Some(state), Some(mut settings)) = (state, settings) else {
        return;
    };
    if !page.open || page.is_made_up() || !page.desk.rights().gateway {
        return;
    }
    let now = wallclock::unix();
    if page.noted.is_some_and(|at| now < at + NOTED_EVERY) {
        return;
    }
    let kept = settings.manage_visits.get(&state.gateway).copied();
    let kept = kept.unwrap_or_default();
    let visit = kept.looking(now);
    let page = page.bypass_change_detection();
    page.noted = Some(now);
    page.desk.last_here(visit.since());
    if visit != kept {
        settings.manage_visits.insert(state.gateway.clone(), visit);
        settings.save();
    }
}

/// Says the page, and asks for what it wants to know and is due.
fn ask(time: Res<Time>, state: Option<Res<LobbyState>>, right: Res<Right>, mut page: ResMut<Page>) {
    let Some(state) = state.filter(|_| page.open) else {
        return;
    };
    let now = time.elapsed_secs_f64();
    let lang = state.lobby.lang();
    let page = page.bypass_change_detection();
    page.desk.tick(now);
    #[cfg(any(test, feature = "dev-control"))]
    page.made_up_answers(now);
    page.say(lang, now);
    if page.right_ended() {
        page.preview = None;
    }
    if page.is_made_up() {
        return;
    }
    if page.worker.is_none()
        && let Some((central, gateway)) = &right.whose
    {
        page.worker = Worker::start(AtGateway::new(central.clone(), gateway.clone()));
    }
    let Some(sheet) = page.sheet().cloned() else {
        return;
    };
    for wanted in page.desk.due(&sheet.wants, now) {
        let since = page.desk.measured_until();
        let ask = Ask::Read {
            wanted: wanted.clone(),
            since,
        };
        // What finds its queue full is asked for again in the next frame.
        if page.asks(ask) {
            page.desk.sent(&wanted);
        }
    }
}

/// Takes in what came back.
fn hear(
    mut commands: Commands,
    time: Res<Time>,
    state: Option<ResMut<LobbyState>>,
    mut page: ResMut<Page>,
) {
    let now = time.elapsed_secs_f64();
    let mut state = state;
    let lang = state.as_deref().map_or_default(|state| state.lobby.lang());
    while let Some(said) = page
        .bypass_change_detection()
        .worker
        .as_mut()
        .and_then(Worker::said)
    {
        if let Some(session) = take(&mut page, state.as_deref_mut(), lang, now, said) {
            commands.insert_resource(session);
        }
    }
}

/// Takes in one answer; the session behind a game followed from here on.
fn take(
    page: &mut Page,
    state: Option<&mut LobbyState>,
    lang: Lang,
    now: f64,
    said: Said,
) -> Option<Administrators> {
    match said {
        Said::Read(wanted, answer) => page.desk.take(&wanted, answer, now),
        Said::Done(done) => page.desk.carried(done, lang, now),
        Said::Receipt(reply) => page.desk.received(reply, lang, page.clock(), now),
        Said::Followed(game, ticket) => {
            if page.following.as_deref() != Some(game.as_str()) {
                return None;
            }
            page.following = None;
            match ticket {
                Ok(following) => return sit_unseen(page, state, now, &game, following),
                Err(trouble) => fails(page, trouble, lang, now),
            }
        }
    }
    None
}

/// Opens the followed game's table; the session behind it.
fn sit_unseen(
    page: &mut Page,
    state: Option<&mut LobbyState>,
    now: f64,
    game: &str,
    following: Following,
) -> Option<Administrators> {
    let (state, worker) = (state?, page.worker.as_ref()?);
    let (asks, session) = (worker.acts(), worker.session());
    if state.lobby.watch_table(game) {
        state.unseen = Some(followed(game, following, asks));
        Some(session)
    } else {
        fails(page, Trouble::Busy, state.lobby.lang(), now);
        None
    }
}
