//! Authoritative gateway totals and opportunities on the current table page.

use super::{
    HeaderPress, Kit, Lang, Live, LobbyState, Phrase, Press, Probe, Reach, SharedPress, ShellFrame,
    Weight, controls, kit_header, px_fixed, strips, surfaces, tokens,
};
use crate::hud::{glyph, icon_tf, tf, tf_bold};
use crate::lobby::gateway::card::{self, Card};
use crate::shellkit::{Role, glass};
use baylee_client_kit::scroll::WheelScrolls;
use bevy::prelude::*;

pub(in crate::lobby) fn reach(state: &LobbyState) -> Reach {
    if state.lobby.offline() || state.central_without_gateway() {
        Reach::Offline
    } else if state.feed_down || state.lobby.unreachable() {
        Reach::Down
    } else {
        Reach::Up
    }
}

impl LobbyState {
    /// The open menu of the header already says that the gateway does not
    /// answer: a toast over it would say it twice.
    pub(crate) fn menu_says_it(&self) -> bool {
        self.header_menu == Some(super::HeaderMenu::Gateway)
            && reach(self) == Reach::Down
            && self.lobby.status() == Phrase::GatewayUnreachable.text(self.lobby.lang())
    }
}

pub(in crate::lobby) fn name(state: &LobbyState) -> String {
    let lang = state.lobby.lang();
    if reach(state) == Reach::Offline {
        return Phrase::ChallengeConnection.text(lang).to_owned();
    }
    state
        .gateway_name()
        .unwrap_or_else(|| Phrase::RowGateway.text(lang).to_owned())
}

/// The panel keeps its scroll position, focus and animation while these
/// values change. Unlike the compact control, it always shows exact counts.
#[derive(Component, Clone, Copy)]
pub(super) enum Detail {
    Online,
    Waiting,
    Running,
    Presence,
    Joinable,
    Seats,
    Watchable,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Snapshot {
    stats: Option<strips::LobbyStats>,
    listed: Option<strips::ListedActivity>,
    lang: Lang,
}

impl Snapshot {
    fn new(state: &LobbyState, expanded: bool) -> Self {
        let stats = state.lobby.stats().copied();
        let games = state.lobby.games();
        Self {
            stats,
            listed: (expanded && (stats.is_some() || !games.is_empty()))
                .then(|| strips::listed_activity(games)),
            lang: state.lobby.lang(),
        }
    }

    fn words(self, metric: Detail) -> String {
        let value = match metric {
            Detail::Online => self.stats.map(|s| u64::from(s.players_online)),
            Detail::Waiting => self.stats.map(|s| u64::from(s.tables_waiting)),
            Detail::Running => self.stats.map(|s| u64::from(s.games_running)),
            Detail::Joinable => self.listed.map(|s| s.joinable as u64),
            Detail::Seats => self.listed.map(|s| s.open_seats as u64),
            Detail::Watchable => self.listed.map(|s| s.watchable as u64),
            Detail::Presence => {
                let hint = if self.stats.is_some() {
                    Phrase::GatewayPresenceHint
                } else {
                    Phrase::GatewayStatsPending
                };
                return hint.text(self.lang).to_owned();
            }
        };
        value.map_or_else(|| "—".to_owned(), |v| self.lang.grouped(v))
    }
}

/// Neither a background lobby page nor the stats fallback needs to rebuild
/// the header. Both can arrive without a change tick on `LobbyState`.
pub(super) fn refresh(
    state: Res<LobbyState>,
    mut last: Local<Option<(u64, Snapshot)>>,
    mut readouts: Query<(&kit_header::GatewayMetric, &mut Text)>,
    mut details: Query<(&Detail, &mut Text), Without<kit_header::GatewayMetric>>,
) {
    let generation = state.lobby.stats_generation();
    if !state.is_changed() && last.is_some_and(|(previous, _)| previous == generation) {
        return;
    }
    let next = Snapshot::new(&state, !details.is_empty());
    let previous = last.replace((generation, next));
    if previous.is_some_and(|(_, prev)| prev == next) {
        return;
    }
    if previous.is_none_or(|(_, prev)| prev.stats != next.stats || prev.lang != next.lang) {
        for (metric, mut label) in &mut readouts {
            label.set_if_neq(Text::new(metric.words(next.stats, next.lang)));
        }
    }
    for (metric, mut label) in &mut details {
        label.set_if_neq(Text::new(next.words(*metric)));
    }
}

/// The menu's panel, and the column in it that scrolls.
fn sheet(commands: &mut Commands, kit: Kit) -> (Entity, Entity) {
    let phone = kit.m.frame == ShellFrame::Phone;
    let card = commands
        .spawn((
            Role::Opaque,
            Node {
                width: kit.m.px(400.),
                max_width: percent(100),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(kit.m.px(if phone { 10. } else { 14. })),
                row_gap: kit.m.px(6.),
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PANEL)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            glass::ground(glass::Density::Solid),
            glass::rim(),
            surfaces::popover_shadow(),
            GlobalZIndex(tokens::z::POPOVER),
            Press::Shared(SharedPress::PickerNothing),
        ))
        .id();
    // Keep the outside pointer above the panel, and the switch action
    // reachable even with large text or a very long server address.
    let content = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                max_height: Val::Vh(if phone { 66. } else { 63. }),
                row_gap: kit.m.px(if phone { 4. } else { 8. }),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            WheelScrolls,
            ScrollPosition::default(),
        ))
        .id();
    commands.entity(card).add_child(content);
    (card, content)
}

/// One of the menu's buttons: an equal part of the row at its foot.
fn act(commands: &mut Commands, foot: Entity, kit: Kit, sign: char, does: Phrase, on: HeaderPress) {
    let button = controls::button_compact_wide(
        commands,
        kit,
        Some(sign),
        does.text(kit.lang()),
        Weight::Secondary,
        Live::Yes,
        Press::Header(on),
    );
    let part = commands
        .spawn((
            Node {
                flex_grow: 1.,
                flex_basis: px_fixed(0.),
                min_width: px_fixed(0.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(button)
        .id();
    commands.entity(foot).add_child(part);
}

/// The real totals come from one snapshot. Do not mix a stale /info
/// probe or a partial list of chairs into the online count.
pub(super) fn popover(commands: &mut Commands, state: &LobbyState, kit: Kit) -> Entity {
    let lang = kit.lang();
    let (card, content) = sheet(commands, kit);
    let here = state
        .displayed_gateways()
        .iter()
        .position(|url| *url == state.gateway)
        .and_then(|at| Card::of(state, at));
    let down = reach(state) == Reach::Down;
    let title = match here {
        Some(card) => {
            let card = if down { card.lost() } else { card };
            card::small(commands, kit, &card, None)
        }
        // Reached by a link and not saved here.
        None => text(
            commands,
            tf_bold(kit.fonts, kit.m.text),
            name(state),
            tokens::INK,
        ),
    };
    commands.entity(content).add_child(title);
    // What the menu does stands side by side at its foot: the room is the
    // cards'.
    let foot = commands
        .spawn((
            Node {
                width: percent(100),
                column_gap: kit.m.px(8.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if down {
        let reconnecting = text(
            commands,
            tf(kit.fonts, kit.m.small),
            Phrase::GatewayUnreachable.text(lang),
            tokens::DANGER,
        );
        commands.entity(content).add_child(reconnecting);
        act(
            commands,
            foot,
            kit,
            glyph::UNDO,
            Phrase::ShellRetryNow,
            HeaderPress::RetryNow,
        );
    } else {
        let snapshot = Snapshot::new(state, true);
        totals(commands, content, kit, snapshot);
        opportunities(commands, content, kit, snapshot);
    }
    if let Some(behind) = state.version_behind().filter(|_| state.covered) {
        let sentence = text(
            commands,
            tf(kit.fonts, kit.m.small),
            behind.strip(state.updating).text(lang),
            tokens::DANGER,
        );
        commands.entity(content).add_child(sentence);
    }
    diagnostics(commands, content, kit, state);
    if !crate::lobby::central::ADMINISTERS {
        let sentence = text(
            commands,
            tf(kit.fonts, kit.m.small),
            Phrase::WebNoAdministration.text(lang),
            tokens::MUTED,
        );
        commands.entity(content).add_child(sentence);
    }
    if state.central_ready() {
        others(commands, content, kit, state);
    }
    administration(commands, foot, kit, state);
    if state.central_ready() {
        act(
            commands,
            foot,
            kit,
            '\u{f0ec}',
            Phrase::ShellSwitchGateway,
            HeaderPress::SwitchGateway,
        );
    }
    commands.entity(card).add_child(foot);
    card
}

/// The ways to an administration that the pill itself does not open.
fn administration(commands: &mut Commands, foot: Entity, kit: Kit, state: &LobbyState) {
    if state.quick().is_some_and(|view| view.unproven) {
        act(
            commands,
            foot,
            kit,
            '\u{f505}',
            Phrase::ManageRoleGateway,
            HeaderPress::CheckAdministration,
        );
    }
    if state.administers_central {
        act(
            commands,
            foot,
            kit,
            glyph::SHIELD,
            Phrase::ManageSectionCentral,
            HeaderPress::Administration,
        );
    }
}

/// How many other gateways the menu names: whole cards in the room it has. All
/// of them stand behind *Switch gateway*.
const OTHERS: usize = 5;
const OTHERS_ON_A_PHONE: usize = 3;

/// The account's other gateways, a press away, the likeliest first.
fn others(commands: &mut Commands, parent: Entity, kit: Kit, state: &LobbyState) {
    let others: Vec<Card> = state
        .gateway_cards()
        .into_iter()
        .filter_map(|at| Card::of(state, at))
        .filter(|card| card.url() != state.gateway)
        .take(if kit.m.frame == ShellFrame::Phone {
            OTHERS_ON_A_PHONE
        } else {
            OTHERS
        })
        .collect();
    for card in others {
        let press = Press::Header(HeaderPress::ToGateway(card.at()));
        let small = card::small(commands, kit, &card, Some(press));
        commands.entity(parent).add_child(small);
    }
}

fn opportunities(commands: &mut Commands, parent: Entity, kit: Kit, snapshot: Snapshot) {
    let caption = text(
        commands,
        tf_bold(kit.fonts, kit.m.small),
        Phrase::GatewayListedTables.text(kit.lang()),
        tokens::INK,
    );
    let opportunities = band(
        commands,
        kit,
        snapshot,
        [
            (
                glyph::VIEW_ROWS,
                Phrase::GatewayJoinableLabel,
                Detail::Joinable,
            ),
            (glyph::CHAIR, Phrase::GatewayOpenPublic, Detail::Seats),
            (glyph::EYE, Phrase::GatewayWatchable, Detail::Watchable),
        ],
        false,
    );
    commands
        .entity(parent)
        .add_children(&[caption, opportunities]);
}

fn diagnostics(commands: &mut Commands, parent: Entity, kit: Kit, state: &LobbyState) {
    let lang = kit.lang();
    let small = tf(kit.fonts, kit.m.small);
    if !state.gateway.is_empty() {
        let address = text(commands, small.clone(), &state.gateway, tokens::MUTED);
        commands.entity(parent).add_child(address);
    }
    let theirs = match state.probes.get(&state.gateway) {
        Some(Probe::Known(info)) if !info.version.is_empty() => {
            (info.short_version(), info.version.clone())
        }
        _ => ("—".to_owned(), "—".to_owned()),
    };
    // The numbers, and pointed at the whole of what a report needs.
    let line = |theirs: &str, ours: &str| {
        format!(
            "{} {theirs}  ·  {} {ours}",
            Phrase::GatewayServerVersion.text(lang),
            Phrase::ShellThisClient.text(lang),
        )
    };
    let versions = text(
        commands,
        small,
        line(theirs.0.trim_start_matches('v'), baylee_build::VERSION),
        tokens::MUTED,
    );
    commands.entity(versions).insert((
        Pickable {
            should_block_lower: false,
            is_hoverable: true,
        },
        super::super::hint::HoverHint(line(&theirs.1, baylee_build::short())),
    ));
    commands.entity(parent).add_child(versions);
}

fn totals(commands: &mut Commands, parent: Entity, kit: Kit, snapshot: Snapshot) {
    let numbers = band(
        commands,
        kit,
        snapshot,
        [
            (glyph::FRIENDS, Phrase::GatewayOnlinePlayers, Detail::Online),
            (glyph::CHAIR, Phrase::GatewayWaitingLabel, Detail::Waiting),
            (glyph::PLAY, Phrase::GatewayRunningLabel, Detail::Running),
        ],
        true,
    );
    let caption = text(
        commands,
        tf(kit.fonts, kit.m.small),
        snapshot.words(Detail::Presence),
        tokens::MUTED,
    );
    commands.entity(caption).insert(Detail::Presence);
    commands.entity(parent).add_children(&[numbers, caption]);
}

fn text(commands: &mut Commands, font: TextFont, words: impl Into<String>, ink: Color) -> Entity {
    commands
        .spawn((
            Node {
                flex_shrink: 0.,
                max_width: percent(100),
                ..default()
            },
            Text::new(words),
            TextLayout::new(Justify::Left, bevy::text::LineBreak::WordOrCharacter),
            font,
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id()
}

fn band(
    commands: &mut Commands,
    kit: Kit,
    snapshot: Snapshot,
    entries: [(char, Phrase, Detail); 3],
    primary: bool,
) -> Entity {
    let band = commands
        .spawn((
            Node {
                width: percent(100),
                flex_shrink: 0.,
                padding: UiRect::axes(kit.m.px(2.), kit.m.px(8.)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(if primary {
                tokens::ACCENT.with_alpha(0.10)
            } else {
                tokens::CONTROL.with_alpha(0.65)
            }),
            Pickable::IGNORE,
        ))
        .id();
    for (i, (mark, label, value)) in entries.into_iter().enumerate() {
        let ink = match (primary, i) {
            (true, 0) => tokens::READY,
            (true, 2) => tokens::GOLD,
            _ => tokens::INK,
        };
        let cell = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.,
                    flex_basis: px_fixed(0.),
                    min_width: px_fixed(0.),
                    row_gap: kit.m.px(2.),
                    padding: UiRect::horizontal(kit.m.px(8.)),
                    border: UiRect::left(px_fixed(if i == 0 { 0. } else { 1. })),
                    ..default()
                },
                BorderColor::all(tokens::BORDER),
                Pickable::IGNORE,
            ))
            .id();
        let head = commands
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: kit.m.px(6.),
                    flex_wrap: FlexWrap::Wrap,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let icon = text(
            commands,
            icon_tf(kit.fonts, kit.m.small),
            mark.to_string(),
            ink,
        );
        let size = if primary { kit.m.head } else { kit.m.text };
        let count = snapshot.words(value);
        let number = text(commands, tf_bold(kit.fonts, size), count, ink);
        commands.entity(number).insert(value);
        let caption = text(
            commands,
            tf(kit.fonts, kit.m.small),
            label.text(kit.lang()),
            tokens::MUTED,
        );
        commands.entity(head).add_children(&[icon, number]);
        commands.entity(cell).add_children(&[head, caption]);
        commands.entity(band).add_child(cell);
    }
    band
}
