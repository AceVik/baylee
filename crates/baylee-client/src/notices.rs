//! The lane of notices: the one place where something comes up by itself,
//! in the lobby and at a table, with one card for all of it. What a notice
//! is, how the ones about the same thing become one, and when the lane
//! stands back is `baylee_client_core::notices`; the bell lists the same
//! things ([`go`] is where a press on either leads).
//!
//! In the lobby the lane stands in the bottom-right corner, on the update
//! card ([`place`]). At a table it stands where the chat's lines used to
//! peek, one card at a time, and never while the player owes the table a
//! decision, a ranked game found and trouble excepted.

mod age;
pub(crate) mod bubble;
pub(crate) use age::Stamp;
mod card;
mod movement;
pub(crate) mod parts;
pub(crate) use card::disc;
#[cfg(feature = "dev-control")]
pub(crate) use movement::Plate as NoticeCard;
/// Kept in layout, excluded from drawing and picking until a slot opens.
#[derive(Component)]
pub(crate) struct Folded;
mod countdown;
mod press;
pub(crate) use press::NoticePress;
use press::{go, presses};
mod reply;
pub(crate) use reply::{Reply, answer};
pub(crate) mod place;
pub(crate) use card::conversation;
#[cfg(test)]
mod tests;

use baylee_client_core::i18n::Lang;
use baylee_client_core::lobby::strips::BellItem;
use baylee_client_core::lobby::{Screen, Tone};
use baylee_client_core::manage::notices::Weight;
use baylee_client_core::notices::{About, Kind, Lane, Levels};
use baylee_client_core::social::{ChatCue, ChatToast};
use baylee_client_kit::keyed;
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use crate::hud::UiFonts;
use crate::lobby::LobbyState;
use crate::shellkit::controls::Kit;
use crate::shellkit::{Frame, ShellMetrics, px_fixed, tokens};
use crate::social::{ChatUi, SocialHost, UiAsk};
use crate::ui_button::Clicks;
use crate::{Duel, DuelPhase};
use place::{LaneRest, ModalStateQuery, ToastLane, UpdateCards, modal_state, update_card_corner};

/// How many cards stand at once in the lobby, and at a table.
const IN_THE_LOBBY: usize = 3;
const AT_A_TABLE: usize = 1;

/// How many cards there is room for.
fn visible(place: Place, phone: bool, drawer: bool) -> usize {
    room(place).min(if phone {
        1
    } else if drawer {
        2
    } else {
        IN_THE_LOBBY
    })
}

fn room(place: Place) -> usize {
    if place == Place::Lobby {
        IN_THE_LOBBY
    } else {
        AT_A_TABLE
    }
}
/// Over a table the lane stands above the HUD's own layers, as the update
/// card does.
const TABLE_Z: i32 = 40;

/// What a notice in the lane says.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum What {
    /// Something of the chat's: a message, a request, an invitation.
    Social(ChatToast),
    /// The lobby's own line: what it did, or why not.
    Said(Tone, String),
    /// News of the player's waiting table.
    Table(BellItem),
    /// Their ranked search found a game while they sit elsewhere.
    Ranked,
    /// The ranked match they play goes on with one of its two hosts.
    OneHost,
    /// What the gateway's administration tells everybody.
    Announced(Weight, String),
    /// What it said to the player's table.
    ToTheTable(String),
    /// A private administration notice. There is no chat to reply to.
    Private(String),
}

/// Where the player is, as far as the lane is concerned.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Place {
    #[default]
    Lobby,
    Table,
    /// In the Adventure, whose screen is its own.
    Away,
}

/// The lane and what it has heard so far.
#[derive(Resource, Default)]
pub(crate) struct Notices {
    pub(crate) lane: Lane<What>,
    /// How often the bell had rung, and which match the ranked search had
    /// found, when last looked at.
    rung: u64,
    found: Option<uuid::Uuid>,
    /// The match at whose table they were told that it is on one host.
    one_host: Option<uuid::Uuid>,
    last_status: String,
    place: Place,
    /// It stands back: a decision, a sheet, the Adventure.
    held: bool,
    /// A very small viewport can leave no safe rectangle for a card.
    obscured: Option<Entity>,
    hidden_bubble: Option<Entity>,
    /// Cues of the kinds that are not the chat's.
    cues: Vec<ChatCue>,
    pub(crate) last_modal_foot: Option<f32>,
    drawn: Option<Drawn>,
    cards: keyed::List<u64, card::Card>,
    stack: Option<Entity>,
    on_glass: bool,
    clocks: Vec<Clock>,
    more: Option<(Entity, Entity)>,
    swept: Option<u64>,
    pressed: Option<(u64, Vec2)>,
    /// The ids of what the administration said and the player was told of,
    /// for as long as the gateway lists them.
    told: Vec<String>,
}

struct Clock {
    id: u64,
    count: u32,
    start: i64,
    elapsed: f32,
}

/// What the lane was last drawn from.
#[derive(Clone, Debug, PartialEq)]
struct Drawn {
    cards: Vec<(u64, u32, What)>,
    extra: usize,
    folded: bool,
    undo: Option<String>,
    place: Place,
    lang: Lang,
    quote: bool,
    m: ShellMetrics,
}

impl Drawn {
    fn shows(&self, id: u64) -> bool {
        self.cards.iter().any(|(key, ..)| *key == id)
    }
    /// Whether everything around the cards is as it was.
    fn but_for_the_cards(&self, now: &Self) -> bool {
        self.undo == now.undo
            && self.place == now.place
            && self.lang == now.lang
            && self.quote == now.quote
            && self.m == now.m
    }
}

/// The question the player owes the table, by the view's `seq`; `None`
/// while nothing is asked of them. A replay's and a watched game's questions
/// are somebody else's.
pub(crate) fn asked(duel: &Duel) -> Option<u64> {
    if duel.watching || duel.replay.is_some() {
        return None;
    }
    let seq = duel.view.as_ref().map_or(0, |view| view.seq);
    let awaited = duel
        .view
        .as_ref()
        .is_some_and(|view| view.awaiting == Some(view.seat))
        || duel
            .interaction
            .as_ref()
            .is_some_and(baylee_client_core::interaction::Interaction::is_mine);
    awaited.then_some(seq)
}

/// The lane's systems. The lobby draws between the two: a press on a line of
/// its bell has to be heard before the list is drawn anew, and the lane
/// follows what the lobby has just said.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum LaneSystems {
    /// Answers the presses.
    Hears,
    /// Takes in what is new and draws it.
    Shows,
}

/// Installs the lane. The chat and the lobby both ask for it.
pub(crate) fn install(app: &mut App) {
    if app.world().contains_resource::<Notices>() {
        return;
    }
    crate::ui_button::install(app);
    app.init_resource::<Notices>()
        .configure_sets(Update, LaneSystems::Hears.before(LaneSystems::Shows))
        .init_resource::<bubble::Bubble>()
        .add_systems(
            Update,
            (movement::swipe, presses, bubble::presses)
                .chain()
                .in_set(LaneSystems::Hears),
        )
        .add_systems(
            Update,
            (
                gather,
                draw,
                place::stand_over_the_update_card,
                card::tick,
                movement::swing,
                crate::social::fade::tick,
                bubble::step,
                bubble::draw,
                bubble::fade,
                countdown::draw,
                sounds,
            )
                .chain()
                .in_set(LaneSystems::Shows)
                .run_if(resource_exists::<UiFonts>),
        )
        .add_systems(
            PostUpdate,
            (
                place::stand_over_the_update_card,
                movement::glide,
                place::clear_controls,
            )
                .chain()
                .after(bevy::ui::UiSystems::Layout)
                .before(bevy::ui::UiSystems::PostLayout)
                .before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate),
        );
}

/// Takes in what is new, takes out what is done with, and lets the rest age
/// where it can be seen.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // every source of notices, one after the other
pub(crate) fn gather(
    time: Res<Time>,
    lobby: Option<Res<LobbyState>>,
    mut host: Option<ResMut<SocialHost>>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    duel: Option<Res<Duel>>,
    phase: Option<Res<State<DuelPhase>>>,
    destination: Option<Res<State<crate::lobby::destination::Destination>>>,
    modals: ModalStateQuery,
    mut chat: Option<ResMut<ChatUi>>,
    hover: Query<&RelativeCursorPosition, With<movement::Plate>>,
    (mut notices, mut bubble): (ResMut<Notices>, ResMut<bubble::Bubble>),
) {
    let notices = &mut *notices;
    let at_table = phase.is_some_and(|p| *p.get() != DuelPhase::Closed);
    let place = if at_table {
        Place::Table
    } else if crate::lobby::destination::away(destination) {
        Place::Away
    } else {
        Place::Lobby
    };
    let (modal_up, foot) = modal_state(&modals);
    // The chat's own sheets are drawn by the chat.
    let sheet_up = modal_up || chat.as_ref().is_some_and(|ui| ui.sheet.is_some());
    notices.last_modal_foot = if modal_up {
        foot.or(notices.last_modal_foot)
    } else {
        None
    };
    let deciding = at_table && duel.as_deref().and_then(asked).is_some();
    notices.held = sheet_up || deciding || place == Place::Away;
    if notices.place != place {
        notices.place = place;
        if place == Place::Table {
            // What the lobby said is stale by the time the player is back
            // (owner, 22.10.2026), and a game found has its table now.
            notices
                .lane
                .settle(|item| matches!(item.what, What::Said(..) | What::Table(_) | What::Ranked));
        }
    }
    if let Some(lobby) = lobby.as_deref() {
        let levels = prefs.map_or_else(Levels::default, |p| p.all().chat.notices.clone());
        from_the_lobby(notices, lobby, &levels);
        from_the_administration(notices, lobby);
    }
    if let Some(host) = host.as_mut() {
        from_the_chat(
            notices,
            &mut bubble,
            host.bypass_change_detection(),
            deciding,
        );
    }
    if let Some(lobby) = lobby.as_deref() {
        behind_the_bell(notices, lobby);
    }
    if let Some(ui) = chat.as_deref_mut()
        && ui.answered.is_some()
        && let Some(id) = ui.answered.take()
    {
        notices.lane.take(id);
    }
    let most = visible(
        notices.place,
        notices.on_glass,
        chat.as_ref().is_some_and(|ui| ui.drawer),
    );
    if let Some(ui) = chat.as_deref_mut()
        && ui.reply.as_ref().is_some_and(|r| {
            at_table
                || !notices.lane.up(false).any(|i| i.id == r.id)
                || ui.field != crate::social::Field::Reply
                || !ui.typing
        })
    {
        ui.reply = None;
        if ui.field == crate::social::Field::Reply {
            ui.typing = false;
            ui.field = crate::social::Field::Composer;
        }
    }
    if notices.pressed.is_some_and(|(id, _)| {
        id != bubble::TABLE_MESSAGE && !notices.lane.up(notices.held).any(|i| i.id == id)
    }) {
        notices.pressed = None;
    }
    let paused = notices.obscured.is_some()
        || chat.as_ref().is_some_and(|ui| ui.typing)
        || hover.iter().any(RelativeCursorPosition::cursor_over)
        || notices.pressed.is_some();
    let dt = if paused { 0. } else { time.delta_secs() };
    notices.clocks.retain(|c| {
        notices
            .lane
            .up(false)
            .any(|i| i.id == c.id && i.count == c.count)
    });
    for (index, item) in notices.lane.up(notices.held).enumerate() {
        let clock = if let Some(c) = notices.clocks.iter_mut().find(|c| c.id == item.id) {
            c
        } else {
            notices.clocks.push(Clock {
                id: item.id,
                count: item.count,
                start: crate::wallclock::unix(),
                elapsed: 0.,
            });
            notices.clocks.last_mut().expect("clock just added")
        };
        if index < most && !item.asks {
            clock.elapsed += dt;
        }
    }
    notices.lane.step(dt, notices.held, most);
}

/// The lobby's line, the bell and the ranked search.
fn from_the_lobby(notices: &mut Notices, state: &LobbyState, levels: &Levels) {
    let lobby = &state.lobby;
    let on_shell = matches!(lobby.screen(), Screen::Table | Screen::Build)
        || (state.showing_gateway_hub() && lobby.tone() == Tone::Refusal);
    let status = if on_shell && notices.place == Place::Lobby && !state.menu_says_it() {
        lobby.status()
    } else {
        ""
    };
    if status.is_empty() {
        notices.last_status.clear();
    }
    if status.is_empty() || status != notices.last_status {
        notices
            .lane
            .settle(|item| matches!(item.what, What::Said(..)));
    }
    if !status.is_empty() && status != notices.last_status {
        notices.last_status = status.to_string();
        // A line that is no news (signed in, playing offline, a table being
        // arranged) stands where it is said.
        if !lobby.status_quiet() {
            let said = baylee_client_core::i18n::sentence_case(status).into_owned();
            let about = if lobby.tone() == Tone::Refusal {
                About::Trouble
            } else {
                About::Answer
            };
            notices
                .lane
                .file(about, What::Said(lobby.tone(), said), false);
        }
    }
    let rung = state.bell.rung();
    if rung > notices.rung {
        let new = usize::try_from(rung - notices.rung).unwrap_or(usize::MAX);
        notices.rung = rung;
        let level = levels.of(Kind::MyTable);
        if level.shows() && notices.place != Place::Table {
            for item in state.bell.latest(new.min(Lane::<What>::KEPT)) {
                notices
                    .lane
                    .file(About::MyTable, What::Table(item.clone()), false);
            }
        }
        if level.sounds() {
            notices.cues.push(ChatCue::GroupLine);
        }
    } else if state.bell.unread() == 0 {
        // Read in the bell's list.
        notices.lane.settle(|item| item.about == About::MyTable);
    }
    if state.ranked_found != notices.found {
        notices.found = state.ranked_found;
        // Over, called off, or another one in its place.
        notices.lane.settle(|item| item.about == About::Ranked);
        if notices.found.is_some() {
            notices.lane.file(About::Ranked, What::Ranked, true);
            if levels.of(Kind::Ranked).sounds() {
                notices.cues.push(ChatCue::Mention);
            }
        }
    }
    let one_host = state
        .ranked_net
        .one_host()
        .filter(|_| notices.place == Place::Table);
    if one_host != notices.one_host {
        notices.one_host = one_host;
        // Two again, or over.
        notices.lane.settle(|item| item.what == What::OneHost);
        if one_host.is_some() {
            notices.lane.file(About::Ranked, What::OneHost, false);
        }
    }
}

/// The open bell lists what waits and what happened at the player's table,
/// so no card says it a second time beside it.
fn behind_the_bell(notices: &mut Notices, state: &LobbyState) {
    if notices.place == Place::Lobby
        && state.header_menu == Some(crate::lobby::HeaderMenu::Bell)
        && !notices.lane.is_empty()
    {
        notices
            .lane
            .settle(|item| matches!(item.what, What::Social(_) | What::Table(_)));
    }
}

/// What the gateway's administration says: each once, and gone when it is
/// taken back.
fn from_the_administration(notices: &mut Notices, state: &LobbyState) {
    let (announced, lines) = (state.lobby.announcements(), state.lobby.table_lines());
    let lang = state.lobby.lang();
    if announced.is_empty() && lines.is_empty() && notices.told.is_empty() {
        return;
    }
    let listed = |id: &str| {
        announced.iter().any(|said| said.id == id) || lines.iter().any(|line| line.id == id)
    };
    // A line to the table stands out its time: its list keeps it for two
    // minutes, and a card for less.
    notices.lane.settle(|item| match &item.about {
        About::Administration { id, .. } => matches!(item.what, What::Announced(..)) && !listed(id),
        _ => false,
    });
    notices.told.retain(|id| listed(id));
    let news = announced
        .iter()
        .rev()
        .map(|said| {
            let urgent = said.weight != Weight::Note;
            let what = What::Announced(said.weight, said.said(lang).to_owned());
            (&said.id, urgent, what)
        })
        .chain(
            lines
                .iter()
                // What the gateway itself says there is in the player's words.
                .map(|line| {
                    if line.private {
                        use baylee_client_core::i18n::Phrase;
                        let route = Phrase::ManageWriteBack.fill(
                            lang,
                            &[
                                Phrase::ReportButton.text(lang),
                                Phrase::ReportKindFeedback.text(lang),
                            ],
                        );
                        return (
                            &line.id,
                            true,
                            What::Private(format!("{}\n{route}", line.text)),
                        );
                    }
                    let said =
                        baylee_client_core::i18n::server_message(state.lobby.lang(), &line.text);
                    (&line.id, true, What::ToTheTable(said))
                }),
        );
    for (id, urgent, what) in news {
        if notices.told.contains(id) {
            continue;
        }
        notices.told.push(id.clone());
        let about = About::Administration {
            id: id.clone(),
            urgent,
        };
        notices.lane.file(about, what, false);
        if urgent {
            notices.cues.push(ChatCue::Mention);
        }
    }
}

/// The chat's: what its machine raised, less what it has settled since.
/// What is said at the table goes to its own bubble there ([`bubble`]) and
/// nowhere else.
fn from_the_chat(
    notices: &mut Notices,
    bubble: &mut bubble::Bubble,
    host: &mut SocialHost,
    deciding: bool,
) {
    if let Some(machine) = host.machine.as_mut() {
        machine.set_deciding(deciding);
    }
    let at_table = notices.place == Place::Table;
    for toast in std::mem::take(&mut host.toasts) {
        if at_table && bubble::is_the_tables(&toast.about) {
            bubble.say(toast);
            continue;
        }
        notices.lane.file(
            toast.about.clone(),
            What::Social(toast.clone()),
            toast.until_answered,
        );
    }
    let machine = host.machine();
    bubble.settle(|about| !at_table || machine.is_none_or(|m| m.settled(about)));
    if notices.lane.is_empty() {
        return;
    }
    notices.lane.settle(|item| match &item.what {
        // At a table joining or watching another one answers nothing.
        What::Social(_) if at_table && matches!(item.about, About::TableInvite(_)) => true,
        What::Social(_) => machine.is_none_or(|m| m.settled(&item.about)),
        _ => false,
    });
}

/// Draws the lane where it stands, when what it says changes.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // one lane, read in order
pub(crate) fn draw(
    mut commands: Commands,
    lobby: Option<Res<LobbyState>>,
    host: Option<Res<SocialHost>>,
    mut notices: ResMut<Notices>,
    fonts: Option<Res<UiFonts>>,
    (windows, ui, cards): (Query<&Window>, Option<Res<UiScale>>, UpdateCards),
    input: Option<Res<crate::shellkit::InputClass>>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    lanes: Query<Entity, With<ToastLane>>,
    chat: Option<Res<ChatUi>>,
    bubble: Option<Res<bubble::Bubble>>,
    time: Option<Res<Time>>,
    prefs: Option<Res<crate::prefs::Prefs>>,
) {
    let notices = &mut *notices;
    let lang = settings.as_deref().map_or_else(
        || lobby.as_deref().map_or(Lang::En, |l| l.lobby.lang()),
        |s| Lang::of(&s.lang),
    );
    let machine = host.as_deref().and_then(SocialHost::machine);
    let mut metrics = crate::update::overlay_metrics(
        windows.iter().next(),
        ui.as_deref(),
        settings.as_deref(),
        input.as_deref(),
    );
    notices.on_glass = metrics.on_a_phones_glass();
    if notices.on_glass
        && let Some(scale) = ui.as_deref()
    {
        metrics.factor = 1. / scale.0;
        metrics.small = 11.5 * metrics.factor;
        metrics.text = 15. * metrics.factor;
    }
    let most = visible(
        notices.place,
        notices.on_glass,
        chat.as_ref().is_some_and(|ui| ui.drawer),
    );
    let undo = (!notices.held && notices.place == Place::Lobby)
        .then(|| lobby.as_deref().and_then(LobbyState::undo_words))
        .flatten();
    let reply = chat.as_ref().and_then(|u| u.reply.as_ref());
    // While typing, keep a place for this card even through a burst.
    let up = || {
        let visible = || notices.lane.up(notices.held);
        let pinned = reply.and_then(|r| visible().skip(most).find(|i| i.id == r.id));
        visible()
            .take(most - usize::from(pinned.is_some()))
            .chain(pinned)
    };
    let mut now = Drawn {
        folded: notices.on_glass || chat.as_ref().is_some_and(|ui| ui.drawer),
        extra: if notices.place == Place::Lobby || notices.on_glass {
            let speech =
                notices.on_glass && bubble.as_ref().is_some_and(|b| b.remaining().is_some());
            (notices.lane.up(notices.held).count() + usize::from(speech)).saturating_sub(most)
        } else {
            0
        },
        cards: Vec::new(),
        undo,
        place: notices.place,
        lang,
        quote: machine.is_none_or(|m| m.prefs().toast_text),
        m: metrics,
    };
    let empty = up().next().is_none() && now.undo.is_none();
    // Asked on every frame, so the cards are copied only to be drawn.
    let same = notices.drawn.as_ref().is_some_and(|drawn| {
        let cards = drawn
            .cards
            .iter()
            .map(|(id, count, what)| (*id, *count, what));
        up().map(|i| (i.id, i.count, &i.what)).eq(cards) && drawn.but_for_the_cards(&now)
    });
    let same = same
        && notices
            .drawn
            .as_ref()
            .is_some_and(|old| old.extra == now.extra && old.folded == now.folded);
    if same && (empty || !lanes.is_empty()) {
        if chat.as_ref().is_some_and(DetectChanges::is_changed) {
            for (id, _, _) in &notices.drawn.as_ref().expect("same drawing").cards {
                if let Some((_, card)) = notices.cards.get(id) {
                    card::show_reply(&mut commands, card, reply);
                }
            }
        }
        return;
    }
    now.cards = up().map(|i| (i.id, i.count, i.what.clone())).collect();
    let Some(fonts) = fonts else { return };
    let kit = Kit {
        fonts: &fonts,
        m: now.m,
        language: lang,
    };
    let existing = lanes.iter().next().filter(|_| {
        notices
            .drawn
            .as_ref()
            .is_some_and(|old| old.but_for_the_cards(&now))
    });
    let animate = time.is_some() && !prefs.is_some_and(|p| p.all().reduce_motion);
    if existing.is_none() || empty {
        for lane in &lanes {
            if animate && empty && existing.is_some() && !notices.held {
                commands
                    .entity(lane)
                    .remove::<(ToastLane, LaneRest, crate::social::window::ChatSurface)>();
                for root in notices.cards.entities() {
                    movement::out(&mut commands, *root);
                }
                commands.queue(move |world: &mut World| {
                    if world.get_entity(lane).is_ok() {
                        crate::social::fade::retire(world, lane, 0.18);
                    }
                });
            } else {
                commands.entity(lane).try_despawn();
            }
        }
        notices.cards = default();
        notices.stack = None;
        notices.more = None;
    }
    if empty {
        notices.drawn = Some(now);
        return;
    }
    let lane = existing.unwrap_or_else(|| {
        let lane = spawn_lane(&mut commands, kit, &now, notices.last_modal_foot, &cards);
        if let Some(words) = &now.undo {
            let undo = card::undo(&mut commands, kit, words);
            commands.entity(lane).add_child(undo);
        }
        lane
    });
    let stack = *notices.stack.get_or_insert_with(|| {
        let stack = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px_fixed(kit.m.gap),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(lane).add_child(stack);
        stack
    });
    // Folded cards keep the same parent and identity. Don't mount cards
    // that have never been visible. Absolute placement costs no flex space.
    let mut items: Vec<_> = up().map(|item| (item.id, item)).collect();
    items.extend(
        notices
            .lane
            .up(notices.held)
            .filter(|i| notices.cards.get(&i.id).is_some() && !now.shows(i.id))
            .map(|i| (i.id, i)),
    );
    keyed::sync(
        &mut commands,
        stack,
        &mut notices.cards,
        items,
        |commands, item| {
            let card = card::draw(commands, kit, machine, item, now.place == Place::Lobby);
            commands
                .entity(card.root)
                .insert((movement::Plate(item.id), movement::Slot::default()));
            if animate {
                movement::enter(commands, card.root);
            }
            card::show_reply(commands, &card, reply);
            (card.root, card)
        },
        |commands, root, card, item| {
            let shown = now.shows(item.id);
            if shown != notices.drawn.as_ref().is_some_and(|d| d.shows(item.id)) {
                if shown {
                    commands
                        .entity(root)
                        .remove::<Folded>()
                        .insert(Visibility::Inherited);
                } else {
                    commands.entity(root).insert((Visibility::Hidden, Folded));
                }
                commands
                    .entity(root)
                    .entry::<Node>()
                    .and_modify(move |mut n| {
                        n.position_type = if shown {
                            PositionType::Relative
                        } else {
                            PositionType::Absolute
                        };
                    });
            }
            if shown
                && !notices.drawn.as_ref().is_some_and(|d| {
                    d.cards.iter().any(|(id, count, what)| {
                        *id == item.id && *count == item.count && *what == item.what
                    })
                })
            {
                card::patch(commands, kit, machine, card, item);
            }
            card::show_reply(commands, card, reply);
        },
        |commands, root, card| {
            if animate && !notices.held && notices.drawn.as_ref().is_some_and(|d| d.shows(card.id))
            {
                commands.entity(lane).add_child(root);
                commands
                    .entity(root)
                    .remove::<(movement::Slot, movement::Plate)>();
                movement::leave(commands, root);
            } else {
                commands.entity(root).try_despawn();
            }
        },
    );
    if notices
        .drawn
        .as_ref()
        .is_none_or(|old| old.extra != now.extra || old.folded != now.folded)
        || existing.is_none()
    {
        if now.extra == 0 || now.folded {
            if let Some((root, _)) = notices.more.take() {
                commands.entity(root).try_despawn();
            }
        } else if let Some((_, words)) = notices.more {
            commands
                .entity(words)
                .insert(movement::more_text(kit, now.extra));
        } else {
            let more = movement::more(&mut commands, kit, now.extra);
            commands.entity(lane).add_child(more.0);
            notices.more = Some(more);
        }
    }
    for (index, (id, count, _)) in now.cards.iter().enumerate() {
        if let Some((_, card)) = notices.cards.get(id) {
            let extra = if now.folded && index + 1 == now.cards.len() {
                now.extra
            } else {
                0
            };
            card::fold(
                &mut commands,
                card,
                *count,
                extra,
                now.place == Place::Lobby,
            );
        }
    }
    notices.drawn = Some(now);
}

/// The lane itself: in the lobby's corner, under the header on a phone, over
/// the chat's place at a table.
fn spawn_lane(
    commands: &mut Commands,
    kit: Kit,
    now: &Drawn,
    foot: Option<f32>,
    cards: &UpdateCards,
) -> Entity {
    let rest = LaneRest {
        edge: kit.m.body,
        gap: kit.m.gap,
    };
    let phone = kit.m.on_a_phones_glass();
    let hangs = phone || now.place != Place::Table && kit.m.frame == Frame::Phone;
    let (right, bottom) = match now.place {
        _ if phone => (percent(50.), Val::Auto),
        Place::Table => (
            px_fixed(crate::hud::EDGE),
            crate::hud::logpanel::root_node().bottom,
        ),
        _ if hangs => (px_fixed(rest.edge), Val::Auto),
        _ => rest.place_above(update_card_corner(cards), foot),
    };
    let lane = commands
        .spawn((
            ToastLane,
            crate::social::window::ChatSurface,
            RelativeCursorPosition::default(),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Auto,
                right,
                top: if hangs {
                    px_fixed(if now.place == Place::Table {
                        crate::hud::TOP_CLEAR + kit.m.gap
                    } else {
                        kit.m.header + kit.m.gap
                    })
                } else {
                    Val::Auto
                },
                bottom,
                width: kit.m.px(if phone { 280. } else { 360. }),
                margin: UiRect::right(if phone { kit.m.px(-140.) } else { Val::ZERO }),
                flex_direction: FlexDirection::Column,
                row_gap: px_fixed(kit.m.gap),
                ..default()
            },
            Visibility::Inherited,
            GlobalZIndex(if now.place == Place::Table {
                TABLE_Z
            } else {
                tokens::z::TOAST
            }),
            Pickable::IGNORE,
        ))
        .id();
    if !hangs && now.place != Place::Table {
        commands
            .entity(lane)
            .insert((rest, crate::social::drawer::LaneBase { right, bottom }));
    }
    lane
}

/// Plays what the chat and the lane asked for. Drained even without a
/// device; clearing the queues marks nothing as changed.
fn sounds(
    host: Option<ResMut<SocialHost>>,
    mut notices: ResMut<Notices>,
    mut effects: crate::sound::Effects,
) {
    if let Some(mut host) = host
        && !host.sounds.is_empty()
    {
        let cues = &mut host.bypass_change_detection().sounds;
        effects.chat(cues);
        cues.clear();
    }
    if !notices.cues.is_empty() {
        effects.chat(&notices.cues);
        notices.cues.clear();
    }
}
