//! A chat line's menu and its name (the chat window design §5, §6): a
//! right-press opens Copy · Reply · Whisper · Join table or Watch game · Add friend · Ignore
//! · Block (Retry and Remove on a line that failed to send); a press on a
//! sender's name writes to them.

use super::friend_table::Visit;
use super::zoom::{fpx, least, z, zpx};
use crate::ui_button::{Clicks, TouchHelp, UiButton};
use baylee_client_core::i18n::Lang;
use baylee_client_core::social::{ChatPhrase, Intent, LineKey, LineKind, LineState, Reaction};
use bevy::picking::events::PointerClick;
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use super::rows::{ChatName, ChatRow, LOBBY_INKS, TABLE_INKS};
use super::window::ChatSurface;
use super::{ChatUi, Field, SocialHost};
use crate::ambience::Feel;
use crate::hud::{UiFonts, glyph, icon_tf, palette, tf_bold};

/// The row menu's root.
#[derive(Component)]
pub(crate) struct RowMenu;

/// A press in the row menu.
#[derive(Component, Clone, Debug, PartialEq, Eq)]
#[require(crate::ui_button::Reachable)]
pub(crate) enum RowPress {
    CopyShare,
    Watch,
    /// Take the invitation this line is.
    Accept,
    /// To the list of gateways, with this one marked: its table is there.
    GoThere(String),
    Options(LineKey),
    Quote,
    React(Reaction),
    Faces,
    Invite(String),
    Visit(Visit),
    Copy,
    Profile(String),
    Whisper(String),
    AddFriend(String),
    Ignore(String),
    Block(String),
    Retry,
    Remove,
    /// Report the line's file, or take it back for everybody.
    File(bool),
    /// A line that only says why: it closes the menu and does nothing else.
    Said,
}

/// Where the menu stands, in logical window pixels.
#[derive(Resource, Default)]
pub(crate) struct MenuAt(Vec2);

/// Consume the tap outside a floating menu. It must not also tap a card or
/// the game controls behind it. Mouse users keep their one-click switching.
#[derive(Component, Clone, PartialEq, Eq)]
struct DismissMenu;

fn touch_backdrop(
    mut commands: Commands,
    touch: Res<TouchHelp>,
    lines: Query<(), With<RowMenu>>,
    contacts: Query<(), With<super::drawer::DrawerContextMenu>>,
    shields: Query<Entity, With<DismissMenu>>,
) {
    if lines.is_empty() && contacts.is_empty() {
        for shield in &shields {
            commands.entity(shield).try_despawn();
        }
    } else if touch.active() && shields.is_empty() {
        commands.spawn((
            UiButton,
            DismissMenu,
            ChatSurface,
            RelativeCursorPosition::default(),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            super::window::stacked(59),
        ));
    }
}

fn dismiss(mut clicks: Clicks<DismissMenu>, mut ui: ResMut<ChatUi>) {
    if !clicks.read().is_empty() {
        ui.row_menu = None;
        ui.drawer_menu = None;
    }
}

/// Installs the row menu and the history's selection.
pub(crate) fn install(app: &mut App) {
    crate::ui_button::install(app);
    crate::ui_button::know::<ChatName>(app.world_mut());
    app.init_resource::<MenuAt>()
        .init_resource::<Selected>()
        .add_systems(PostUpdate, touch_backdrop.before(super::window::restack))
        .add_systems(
            Update,
            (
                dismiss,
                clicks_on_lines,
                presses,
                sync,
                select_lines.run_if(resource_exists::<Messages<PointerPress>>),
                paint_selection,
                copy_selection,
            )
                .chain()
                .run_if(resource_exists::<UiFonts>),
        );
}

/// A line of the history as copy takes it (§6): chat lines and log lines
/// alike, in the list's order.
#[derive(Component, Clone, Debug)]
pub(crate) struct Copyable {
    /// Its place in the list.
    pub order: usize,
    /// What copy puts on the clipboard for it.
    pub text: String,
    /// Its ground before it was selected.
    base: Option<Color>,
}

impl Copyable {
    /// A row at `order` that copies as `text`.
    pub(crate) fn new(order: usize, text: String) -> Self {
        Self {
            order,
            text,
            base: None,
        }
    }
}

/// The history's selection (SOCIAL §11.10, by whole lines in v1): a press
/// on a line anchors it, dragging over others extends it, `Ctrl`/`Cmd`+`C`
/// copies it.
#[derive(Resource, Default, Debug)]
pub(crate) struct Selected {
    /// The list it is in.
    list: Option<Entity>,
    /// Where the press landed, and where the drag is.
    span: Option<(usize, usize)>,
    /// The primary button is down on the history.
    dragging: bool,
}

impl Selected {
    fn range(&self) -> Option<std::ops::RangeInclusive<usize>> {
        self.span.map(|(a, b)| a.min(b)..=a.max(b))
    }
}

/// The copyable row (and its list) a picked entity is in.
fn row_of(
    entity: Entity,
    rows: &Query<&Copyable>,
    parents: &Query<&ChildOf>,
) -> Option<(Entity, usize)> {
    let (row, order) = std::iter::once(entity)
        .chain(parents.iter_ancestors(entity))
        .find_map(|at| rows.get(at).ok().map(|row| (at, row.order)))?;
    Some((parents.get(row).ok()?.parent(), order))
}

/// Press and drag over the history's lines.
#[allow(clippy::too_many_arguments)] // a Bevy system: the pointer's messages
fn select_lines(
    mut presses: MessageReader<bevy::picking::events::PointerPress>,
    mut overs: MessageReader<bevy::picking::events::PointerOver>,
    rows: Query<&Copyable>,
    parents: Query<&ChildOf>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    mut selected: ResMut<Selected>,
    mut ui: ResMut<ChatUi>,
) {
    for press in presses.read() {
        // A finger down on a message may become a scroll. Text selection
        // is a mouse gesture. Touch users copy through the row's menu.
        if press.button != PointerButton::Primary || press.pointer.id.is_touch() {
            continue;
        }
        if let Some((list, order)) = row_of(press.entity, &rows, &parents) {
            let again = selected.list == Some(list) && selected.span == Some((order, order));
            selected.list = Some(list);
            // A second press on the one selected line lets it go.
            selected.span = (!again).then_some((order, order));
            selected.dragging = !again;
            // Selecting lines in the history takes focus from the composer box
            // so Cmd/Ctrl+C copies the selected history lines.
            if !again && ui.typing && ui.field == Field::Composer {
                ui.typing = false;
            }
        }
    }
    let held = mouse.is_some_and(|m| m.pressed(MouseButton::Left));
    if selected.dragging {
        for over in overs.read() {
            if let Some((list, order)) = row_of(over.entity, &rows, &parents)
                && selected.list == Some(list)
                && let Some((anchor, _)) = selected.span
            {
                selected.span = Some((anchor, order));
            }
        }
        if !held {
            selected.dragging = false;
        }
    } else {
        overs.clear();
    }
    // A tab switched or the panel shut: the lines it named are gone.
    if !ui.open && selected.span.is_some() {
        selected.span = None;
    }
}

/// What the selection was last painted as: its list and its span.
type Painted = (Option<Entity>, Option<(usize, usize)>);

/// The selected lines wear the selection's ground; the others their own.
fn paint_selection(
    selected: Res<Selected>,
    mut rows: Query<(
        Entity,
        &mut Copyable,
        Option<&mut BackgroundColor>,
        &ChildOf,
    )>,
    mut commands: Commands,
    mut painted: Local<Option<Painted>>,
) {
    let now = (selected.list, selected.span);
    // Rows drawn since (a rebuilt list) are painted too.
    let fresh = rows.iter_mut().any(|(_, row, _, _)| row.is_added());
    if *painted == Some(now) && !fresh {
        return;
    }
    *painted = Some(now);
    let range = selected.range();
    let lit = crate::shellkit::tokens::SELECTED.with_alpha(0.5);
    for (entity, mut row, ground, parent) in &mut rows {
        let on = selected.list == Some(parent.parent())
            && range.as_ref().is_some_and(|r| r.contains(&row.order));
        match ground {
            // A row's own ground (a mention's light) is what it wore before
            // it was selected; a row never selected is left alone.
            Some(mut ground) if on => {
                if ground.0 != lit {
                    row.base = Some(ground.0);
                }
                ground.set_if_neq(BackgroundColor(lit));
            }
            Some(mut ground) => {
                if ground.0 == lit {
                    ground.set_if_neq(BackgroundColor(row.base.unwrap_or(Color::NONE)));
                }
            }
            None if on => {
                row.base = Some(Color::NONE);
                commands.entity(entity).try_insert(BackgroundColor(lit));
            }
            None => {}
        }
    }
}

/// `Ctrl`/`Cmd`+`C` copies the selected lines, one to a line, while the
/// box does not have the caret.
fn copy_selection(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    selected: Res<Selected>,
    rows: Query<(&Copyable, &ChildOf)>,
    ui: Res<ChatUi>,
    mut host: ResMut<SocialHost>,
) {
    let Some(keys) = keys else {
        return;
    };
    let command = crate::shellkit::keys::command_held(&keys);
    if !command || !keys.just_pressed(KeyCode::KeyC) || ui.typing {
        return;
    }
    let Some(range) = selected.range() else {
        return;
    };
    let mut lines: Vec<(usize, &str)> = rows
        .iter()
        .filter(|(row, parent)| {
            selected.list == Some(parent.parent()) && range.contains(&row.order)
        })
        .map(|(row, _)| (row.order, row.text.as_str()))
        .collect();
    lines.sort_by_key(|(order, _)| *order);
    if !lines.is_empty() {
        host.copy = Some(
            lines
                .into_iter()
                .map(|(_, text)| text)
                .collect::<Vec<_>>()
                .join("\n"),
        );
    }
}

/// The row (or name) a picked entity belongs to, up its parents. However deep it
/// lies: what is picked on a message's words is a span within the bubble's text.
fn lineage<T: Component + Clone>(
    entity: Entity,
    found: &Query<&T>,
    parents: &Query<&ChildOf>,
) -> Option<T> {
    std::iter::once(entity)
        .chain(parents.iter_ancestors(entity))
        .find_map(|at| found.get(at).ok().cloned())
}

/// Route a stationary hold through the same action as right-click. Wait
/// for the accepted release so a swipe or second finger can still cancel.
pub(super) fn held(click: &PointerClick, help: Option<&TouchHelp>) -> bool {
    click.button == PointerButton::Primary && crate::ui_button::held_long(click, help)
}

/// A right-press on a line opens its menu; a press on a name writes to
/// them; a left press anywhere but the menu shuts it.
#[allow(clippy::too_many_arguments)] // a Bevy system: the pointer and what it lands on
fn clicks_on_lines(
    mut clicks: MessageReader<PointerClick>,
    rows: Query<&ChatRow>,
    names: Query<&ChatName>,
    parents: Query<&ChildOf>,
    mut host: ResMut<SocialHost>,
    mut ui: ResMut<ChatUi>,
    mut at: ResMut<MenuAt>,
    menus: Query<&RelativeCursorPosition, With<RowMenu>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    help: Option<Res<TouchHelp>>,
) {
    if ui.row_menu.is_some()
        && mouse.is_some_and(|m| m.just_pressed(MouseButton::Left))
        && !menus.iter().any(RelativeCursorPosition::cursor_over)
    {
        ui.row_menu = None;
    }
    for click in clicks.read() {
        let button = if held(click, help.as_deref()) {
            PointerButton::Secondary
        } else {
            click.button
        };
        match button {
            PointerButton::Secondary => {
                if lineage(click.entity, &names, &parents).is_some_and(|name| {
                    !name.guest && crate::shellkit::avatar::valid_handle(&name.handle)
                }) {
                    continue;
                }
                if let Some(row) = lineage(click.entity, &rows, &parents) {
                    ui.row_menu = Some(row.key);
                    at.0 = click.pointer.position;
                }
            }
            PointerButton::Primary => {
                if lineage(click.entity, &rows, &parents).is_some() {
                    at.0 = click.pointer.position;
                }
                if let Some(name) = lineage(click.entity, &names, &parents) {
                    // No whisper reaches a guest: its line's menu says why.
                    if name.guest {
                        if let Some(row) = lineage(click.entity, &rows, &parents) {
                            ui.row_menu = Some(row.key);
                            at.0 = click.pointer.position;
                        }
                        continue;
                    }
                    host.act(Intent::Whisper { tag: name.tag });
                    ui.typing = true;
                    ui.field = Field::Composer;
                }
            }
            PointerButton::Middle => {}
        }
    }
}

fn shared_action(
    host: &mut SocialHost,
    ui: &mut ChatUi,
    lobby: Option<&mut crate::lobby::LobbyState>,
    key: &LineKey,
    copy: bool,
) {
    use baylee_client_core::social::Attachment;
    let Some(attachment) = host
        .machine()
        .and_then(|m| m.conversation(&key.conv))
        .and_then(|conv| conv.line(&key.id))
        .filter(|l| !l.hidden)
        .and_then(baylee_client_core::social::ChatLine::body)
        .and_then(|body| body.attachment.as_ref())
    else {
        return;
    };
    if copy {
        host.copy = match attachment {
            Attachment::Deck { .. } => super::share::decklist(attachment),
            Attachment::Replay { game, .. } => Some(game.clone()),
            _ => None,
        };
    } else if let Attachment::Replay {
        link: Some(link),
        turn,
        ..
    } = attachment
        && let Some(lobby) = lobby.as_deref()
        && ui.watch_link.is_none()
        && let Some(job) = crate::lobby::replays::links::redeem(lobby, link)
    {
        ui.watch_link = Some((job, *turn));
    } else if let Attachment::Replay {
        game,
        link: None,
        turn,
    } = attachment
        && let Some(lobby) = lobby
        && let Some(i) = super::share::playable(lobby, &key.conv, game)
    {
        crate::lobby::replays::reference(lobby, i, *turn);
        ui.open = false;
        ui.typing = false;
    } else if ui.watch_link.is_none() {
        ui.hint = Some((ChatPhrase::LinkUnavailable, 0.));
    }
}

fn presses(
    mut clicks: Clicks<RowPress>,
    mut profile: Option<ResMut<crate::lobby::ranked_profile::Page>>,
    mut host: ResMut<SocialHost>,
    mut ui: ResMut<ChatUi>,
    selected: Option<Res<Selected>>,
    rows: Query<(&Copyable, &ChildOf)>,
    mut lobby: Option<ResMut<crate::lobby::LobbyState>>,
) {
    let clicked: Vec<RowPress> = clicks.read();
    if let Some(key) = ui.bypass_change_detection().replay.take() {
        shared_action(&mut host, &mut ui, lobby.as_deref_mut(), &key, false);
        return;
    }
    if let Some(RowPress::Options(key)) = clicked.iter().find(|p| matches!(p, RowPress::Options(_)))
    {
        ui.row_menu = Some(key.clone());
        return;
    }
    let Some(key) = ui.row_menu.clone() else {
        return;
    };
    for press in clicked {
        match press {
            RowPress::CopyShare | RowPress::Watch => {
                shared_action(
                    &mut host,
                    &mut ui,
                    lobby.as_deref_mut(),
                    &key,
                    press == RowPress::CopyShare,
                );
            }
            RowPress::Quote => {
                host.act(Intent::Quote(key.clone()));
                ui.history_find = None;
                ui.typing = true;
                ui.field = Field::Composer;
                ui.follow = true;
            }
            RowPress::React(mark) => host.act(Intent::React(key.clone(), mark)),
            RowPress::Faces => {
                super::attach::open(
                    &mut host,
                    &mut ui,
                    lobby.as_deref(),
                    baylee_client_core::social::compose::Kind::Face,
                );
                if let Some(m) = host.machine.as_mut() {
                    m.composer_mut().react_to(key.clone());
                }
            }
            RowPress::GoThere(origin) => host.asks.push(super::UiAsk::Gateways { origin }),
            RowPress::Accept => host.act(Intent::AnswerInvite {
                id: key.id.clone(),
                accept: true,
            }),
            RowPress::Visit(visit) => visit.press(&mut host, lobby.as_deref(), ui.at_table),
            RowPress::Invite(tag) => host.act(Intent::InviteToTable { tag }),
            RowPress::Profile(handle) => {
                if let Some(profile) = profile.as_deref_mut() {
                    profile.open(&handle);
                }
            }
            RowPress::Copy => {
                let multi = selected.as_ref().and_then(|sel| {
                    let range = sel.range().filter(|r| r.start() < r.end())?;
                    let mut lines: Vec<(usize, &str)> = rows
                        .iter()
                        .filter(|(row, parent)| {
                            sel.list == Some(parent.parent()) && range.contains(&row.order)
                        })
                        .map(|(row, _)| (row.order, row.text.as_str()))
                        .collect();
                    lines.sort_by_key(|(order, _)| *order);
                    (!lines.is_empty()).then(|| {
                        lines
                            .into_iter()
                            .map(|(_, text)| text)
                            .collect::<Vec<_>>()
                            .join("\n")
                    })
                });
                let text = multi.or_else(|| {
                    host.machine().and_then(|m| {
                        m.conversation(&key.conv)
                            .and_then(|c| c.line(&key.id))
                            .map(|l| super::rows::plain_text(m, &key.conv, l))
                    })
                });
                host.copy = text;
            }
            RowPress::Whisper(tag) => {
                host.act(Intent::Whisper { tag });
                ui.typing = true;
                ui.field = Field::Composer;
            }
            RowPress::AddFriend(handle) => host.act(Intent::AddFriend { handle }),
            RowPress::Ignore(tag) => host.act(Intent::Ignore { tag }),
            RowPress::Block(tag) => {
                ui.sheet = Some(super::sheet::Sheet::Confirm(super::sheet::Ask::Block(tag)));
            }
            RowPress::File(report) => super::media::question(&mut host, &key, report, &mut ui),
            RowPress::Retry => host.act(Intent::Retry { line: key.clone() }),
            RowPress::Remove => host.act(Intent::Forget { line: key.clone() }),
            RowPress::Options(_) | RowPress::Said => {}
        }
        ui.row_menu = None;
    }
}

/// What a line's author offers: a guest nothing, and the reason in its place.
fn ways_to_reach(
    from: &baylee_protocol::social::Person,
    friend: bool,
    i_am_a_guest: bool,
) -> Vec<(ChatPhrase, RowPress)> {
    if from.guest {
        return vec![(ChatPhrase::GuestNoContact, RowPress::Said)];
    }
    let mut ways = vec![(
        ChatPhrase::WhisperButton,
        RowPress::Whisper(from.tag.clone()),
    )];
    if !friend && !i_am_a_guest {
        ways.push((
            ChatPhrase::AddFriendButton,
            RowPress::AddFriend(from.handle.clone()),
        ));
    }
    ways
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn sync(
    mut commands: Commands,
    host: Res<SocialHost>,
    ui: Res<ChatUi>,
    at: Res<MenuAt>,
    fonts: Res<UiFonts>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    scale: Option<Res<UiScale>>,
    roots: Query<Entity, With<RowMenu>>,
    windows: Query<&Window>,
    lobby: Option<Res<crate::lobby::LobbyState>>,
    mut drawn: Local<Option<(LineKey, Option<Visit>)>>,
    zoom: Res<super::zoom::Zoom>,
) {
    let _zoom = super::zoom::Scope::new(*zoom);
    let line = ui.row_menu.as_ref().and_then(|key| {
        host.machine()
            .and_then(|m| {
                m.conversation(&key.conv)
                    .and_then(|c| c.line(&key.id))
                    .cloned()
            })
            .map(|l| (key.clone(), l))
    });
    let Some((key, line)) = line else {
        for root in &roots {
            commands.entity(root).try_despawn();
        }
        *drawn = None;
        return;
    };
    let Some(machine) = host.machine() else {
        return;
    };
    let visit = match &line.kind {
        LineKind::Message {
            from, mine: false, ..
        } if !from.guest => Visit::offered(machine, &from.tag, lobby.as_deref(), ui.at_table),
        _ => None,
    };
    if drawn
        .as_ref()
        .is_some_and(|(old, action)| *old == key && *action == visit)
        && !roots.is_empty()
    {
        return;
    }
    *drawn = Some((key.clone(), visit.clone()));
    for root in &roots {
        commands.entity(root).try_despawn();
    }
    let lang = settings.as_ref().map_or(Lang::En, |s| Lang::of(&s.lang));
    let inks = if ui.at_table { TABLE_INKS } else { LOBBY_INKS };
    let scale = scale.map_or(1.0, |s| s.0);
    let mut items: Vec<(ChatPhrase, RowPress)> = vec![(ChatPhrase::CopyButton, RowPress::Copy)];
    let can_reply = line.body().is_some()
        && !line.hidden
        && line.state == LineState::Final
        && !(machine.me().guest && matches!(line.key.conv, baylee_protocol::social::Conv::Global));
    if can_reply {
        items.insert(0, (ChatPhrase::ReplyButton, RowPress::Quote));
    }
    if !line.hidden
        && let Some(attachment) = line.body().and_then(|b| b.attachment.as_ref())
    {
        use baylee_client_core::social::Attachment;
        match attachment {
            Attachment::Deck { .. } if super::share::decklist(attachment).is_some() => {
                items.insert(0, (ChatPhrase::CopyChatDeck, RowPress::CopyShare));
            }
            Attachment::Replay { game, link, .. } => {
                items.insert(0, (ChatPhrase::CopyChatReplay, RowPress::CopyShare));
                if lobby.as_deref().is_some_and(|l| {
                    link.as_ref().map_or_else(
                        || super::share::playable(l, &line.key.conv, game).is_some(),
                        |link| crate::lobby::replays::links::can_watch(l, link),
                    )
                }) {
                    items.insert(0, (ChatPhrase::WatchButton, RowPress::Watch));
                }
            }
            Attachment::Table(to)
                if !ui.at_table
                    && machine
                        .contacts()
                        .invites
                        .iter()
                        .any(|held| held.id == line.key.id) =>
            {
                let label = match to.offer {
                    baylee_client_core::social::Offer::Watch => ChatPhrase::WatchButton,
                    _ => ChatPhrase::JoinButton,
                };
                items.insert(0, (label, RowPress::Accept));
            }
            Attachment::Table(_) if !ui.at_table => {
                if let Some(there) = machine.invited_elsewhere(&line.key.id)
                    && lobby
                        .as_deref()
                        .is_some_and(|l| l.gateway_at(there).is_some())
                {
                    let go = RowPress::GoThere(there.to_owned());
                    items.insert(0, (ChatPhrase::InvitationGoThere, go));
                }
            }
            _ => {}
        }
    }
    if let LineKind::Message { from, mine, .. } = &line.kind {
        if !from.guest {
            items.push((
                ChatPhrase::PlayerProfile,
                RowPress::Profile(from.handle.clone()),
            ));
        }
        if *mine {
            if line.state == LineState::Failed {
                items.push((ChatPhrase::SendAgain, RowPress::Retry));
                items.push((ChatPhrase::RemoveButton, RowPress::Remove));
            }
        } else {
            let friend = machine.contacts().is_friend(&from.tag);
            items.extend(ways_to_reach(from, friend, machine.me().guest));
            if let Some(visit) = visit {
                items.push((visit.label(), RowPress::Visit(visit)));
            }
            if machine.has_a_chair_to_offer()
                && machine
                    .contacts()
                    .friend(&from.tag)
                    .is_some_and(|f| f.presence.status != baylee_protocol::social::Shown::Offline)
            {
                items.push((
                    if machine.table().is_some_and(|t| t.playing && !t.watching) {
                        ChatPhrase::InviteToWatch
                    } else {
                        ChatPhrase::InviteToTable
                    },
                    RowPress::Invite(from.tag.clone()),
                ));
            }
            items.push((ChatPhrase::IgnoreButton, RowPress::Ignore(from.tag.clone())));
            items.push((ChatPhrase::BlockButton, RowPress::Block(from.tag.clone())));
        }
    }
    if let LineKind::Message { body, mine, .. } = &line.kind
        && !line.hidden
        && let Some(baylee_client_core::social::Attachment::Media(_)) = &body.attachment
    {
        if super::media::caption(&body.text).is_empty() {
            items.retain(|(_, press)| *press != RowPress::Copy);
        }
        if ui.media_ready && line.state == LineState::Final {
            items.push(if *mine {
                (ChatPhrase::MediaDelete, RowPress::File(false))
            } else {
                (ChatPhrase::ReportMessage, RowPress::File(true))
            });
        }
    }
    let bounds = windows
        .iter()
        .next()
        .map_or(Vec2::new(1280., 720.), |w| w.resolution.size() / scale);
    let height = z(26. + items.len() as f32 * 36. + if can_reply { 42. } else { 0. });
    let pos = (at.0 / scale).clamp(
        Vec2::splat(6.),
        (bounds - Vec2::new(z(238.), height)).max(Vec2::splat(6.)),
    );
    let root = commands
        .spawn((
            RowMenu,
            ChatSurface,
            RelativeCursorPosition::default(),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(pos.x),
                top: Val::Px(pos.y),
                width: zpx(226.0),
                max_height: Val::Px((bounds.y - pos.y - 6.).max(40.)),
                flex_direction: FlexDirection::Column,
                row_gap: zpx(2.0),
                // A menu of the kit's (`surfaces::menu`): its padding,
                // radius, ground and rim.
                padding: UiRect::all(zpx(8.0)),
                border: UiRect::all(zpx(1.0)),
                border_radius: BorderRadius::all(Val::Px(crate::shellkit::tokens::RADIUS_PANEL)),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            BackgroundColor(Color::NONE),
            crate::shellkit::glass::ground_of(
                inks.hour.look(),
                crate::shellkit::glass::Density::Solid,
            ),
            crate::shellkit::glass::rim_of(inks.hour.look()),
            crate::shellkit::surfaces::elevation_popover(),
            crate::shellkit::sheen::Sheen,
            crate::shellkit::look::Kept(if ui.at_table {
                crate::shellkit::look::Hour::Dusk
            } else {
                crate::shellkit::look::Hour::Tavern
            }),
            super::window::stacked(60),
        ))
        .id();
    if can_reply {
        let marks = reactions(&mut commands, &fonts);
        commands.entity(root).add_child(marks);
    }
    for (phrase, press) in items {
        let item = spawn_row_menu_item(&mut commands, &fonts, &inks, lang, phrase, press);
        commands.entity(root).add_child(item);
    }
}

pub(super) fn reaction_ink(mark: Reaction) -> (char, Color) {
    match mark {
        Reaction::Heart => (glyph::HEART, Color::srgb(1., 0.46, 0.56)),
        Reaction::Face { sign, .. } => (sign, palette::CANDLE),
        Reaction::Yes => (glyph::CHECK, super::rows::TEAM_INK),
        Reaction::GoodGame => (glyph::TROPHY, palette::CANDLE),
        Reaction::Star => (glyph::DIAMOND, super::rows::GLOBAL_INK),
    }
}

fn reactions(commands: &mut Commands, fonts: &UiFonts) -> Entity {
    let row = commands
        .spawn((
            Node {
                column_gap: zpx(5.),
                flex_shrink: 0.,
                margin: UiRect::bottom(zpx(4.)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for mark in [
        Reaction::Heart,
        Reaction::GoodGame,
        Reaction::Yes,
        Reaction::Star,
    ] {
        let (icon, ink) = reaction_ink(mark);
        let bg = ink.with_alpha(0.10);
        let (text, font) = if mark == Reaction::GoodGame {
            (mark.text(), tf_bold(fonts, z(13.)))
        } else {
            (icon.to_string(), icon_tf(fonts, z(14.)))
        };
        let button = commands
            .spawn((
                UiButton,
                RowPress::React(mark),
                Node {
                    flex_grow: 1.,
                    flex_basis: Val::Px(0.),
                    height: fpx(44.),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border_radius: BorderRadius::all(zpx(8.)),
                    ..default()
                },
                BackgroundColor(bg),
                Feel::tinting_to(bg, ink.with_alpha(0.27)),
                children![(Text::new(text), font, TextColor(ink), Pickable::IGNORE)],
            ))
            .id();
        commands.entity(row).add_child(button);
    }
    let more = commands
        .spawn((
            UiButton,
            RowPress::Faces,
            Node {
                height: fpx(44.),
                width: fpx(44.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            children![(
                Text::new("🙂"),
                tf_bold(fonts, z(18.)),
                TextColor(palette::CANDLE),
                Pickable::IGNORE
            )],
        ))
        .id();
    commands.entity(row).add_child(more);
    row
}

fn spawn_row_menu_item(
    commands: &mut Commands,
    fonts: &UiFonts,
    inks: &super::rows::Inks,
    lang: Lang,
    phrase: ChatPhrase,
    press: RowPress,
) -> Entity {
    let (icon, danger) = match &press {
        RowPress::Quote => (glyph::QUOTE, false),
        RowPress::Invite(_) => (glyph::FRIENDS, false),
        RowPress::Visit(visit) => (visit.icon(), false),
        RowPress::Options(_) | RowPress::React(_) | RowPress::Faces => (glyph::MORE, false),
        RowPress::Copy | RowPress::CopyShare => (glyph::LOG, false),
        RowPress::Watch | RowPress::Accept => (glyph::PLAY, false),
        RowPress::GoThere(_) => (glyph::GLOBE, false),
        RowPress::Whisper(_) => (glyph::CHAT, false),
        RowPress::AddFriend(_) => (glyph::PLUS, false),
        RowPress::Ignore(_) => (glyph::EYE_SLASH, false),
        RowPress::Block(_) => (glyph::EXILE, true),
        RowPress::File(true) => (glyph::FLAG, true),
        RowPress::File(false) => (glyph::TRASH, true),
        RowPress::Retry => (glyph::SEND, false),
        RowPress::Remove => (glyph::MINUS, true),
        RowPress::Profile(_) | RowPress::Said => (glyph::INFO, false),
    };
    let badge_col = if danger { palette::DANGER } else { inks.accent };
    let text_col = if danger { palette::DANGER } else { inks.ink };
    let words = match &press {
        RowPress::Visit(visit) => visit.words(lang),
        _ => phrase.text(lang).to_owned(),
    };
    commands
        .spawn((
            UiButton,
            press,
            Node {
                width: Val::Percent(100.0),
                min_height: least(),
                flex_shrink: 0.,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: zpx(9.0),
                padding: UiRect::axes(zpx(8.0), zpx(5.0)),
                border_radius: BorderRadius::all(Val::Px(crate::shellkit::tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            Feel::tinting_to(Color::NONE, crate::shellkit::tokens::SELECTED),
            children![
                (
                    Node {
                        width: zpx(22.0),
                        height: zpx(22.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border_radius: BorderRadius::all(zpx(5.0)),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    BackgroundColor(badge_col.with_alpha(0.16)),
                    Pickable::IGNORE,
                    children![(
                        Text::new(icon.to_string()),
                        icon_tf(fonts, z(10.5)),
                        TextColor(badge_col),
                        Pickable::IGNORE,
                    )],
                ),
                (
                    Text::new(words),
                    tf_bold(fonts, z(12.0)),
                    TextColor(text_col),
                    Pickable::IGNORE,
                ),
            ],
        ))
        .id()
}

#[cfg(test)]
mod tests;
