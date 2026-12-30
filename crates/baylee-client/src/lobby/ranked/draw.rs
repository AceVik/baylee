//! Retained board body. The scroll region, its scrollbar, and its top/bottom
//! scroll-edge indicators survive network refreshes.
use super::board::{SelfBoardRow, board_row, filters, header_filters};
use super::{
    Action, Format, Kit, Lang, League, List, Live, LobbyState, Metrics, ORDER, Phrase, Press,
    Scrolled, Track, Ui, Weight, api, board, controls, format_name, orders, parts, rank_name,
    tokens,
};
use crate::ambience::{ClickPulse, Feel, FeelBorder, FeelShadow};
use crate::hud::{glyph, icon_tf, tf, tf_bold};
use crate::lobby::{Scrollable, hint::HoverHint, scrollbars};
use crate::shellkit::{Role, ShellMetrics, px_fixed, sheen::Sheen, surfaces};
use bevy::prelude::*;
use bevy::ui::{BackgroundGradient, ColorStop, InterpolationColorSpace, LinearGradient};
use std::f32::consts::TAU;

#[derive(Component)]
pub(super) struct Page {
    metrics: ShellMetrics,
    title: Entity,
    formats: Entity,
    board: Board,
}

struct Board {
    header_controls: Entity,
    filters: Entity,
    list: Entity,
    pager: Entity,
}

/// Animated glyph inside the icon-only Reload button in the leaderboard header.
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct RefreshIcon {
    button: Entity,
    angle: f32,
    target_spin: f32,
    hover_tilt: f32,
    seen_seq: u64,
    was_busy: bool,
}

/// Top or bottom scroll-edge fade + subtle chevron overlay pinned inside the
/// leaderboard viewport (`Pickable::IGNORE`).
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct ScrollEdge {
    pub(crate) target: Entity,
    pub(crate) top: bool,
    rim: Entity,
    badge: Entity,
    chevron: Entity,
    shown: Option<f32>,
}

impl ScrollEdge {
    #[cfg(test)]
    #[must_use]
    pub(crate) fn opacity(&self) -> f32 {
        self.shown.unwrap_or(0.0)
    }
}

type PaintedRows = (
    Vec<api::Row>,
    usize,
    Option<Phrase>,
    Option<api::Id>,
    Option<String>,
);

#[derive(Default)]
pub(super) struct Painted {
    key: Option<(Entity, u64, u64)>,
    scroll: Option<Viewport>,
    format: Option<Format>,
    header_filters: Option<(Track, api::ai::BoardPlayers)>,
    filters: Option<(Track, League, Option<u8>)>,
    rows: Option<PaintedRows>,
    seasons: Option<(Vec<api::Season>, bool, bool)>,
    pager: Option<Pager>,
    /// The title the page wears: Ranked play for an account that can queue,
    /// Leaderboards for a guest reading the ladder.
    title: Option<Phrase>,
}

#[derive(PartialEq, Eq)]
struct Viewport {
    format: Format,
    track: Track,
    league: League,
    division: Option<u8>,
    players: api::ai::BoardPlayers,
    season: Option<api::Id>,
    page: usize,
    season_page: Option<usize>,
}

#[derive(Clone, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
struct Pager {
    page: usize,
    known_pages: usize,
    total_known: bool,
    previous: bool,
    next: bool,
    busy: bool,
    browsing_seasons: bool,
    self_rank: Option<String>,
}

/// Whether the pager has a page to go to: a second page known, or one
/// before or after this one. Its arrows and numbers stand only then.
fn offers_pages(pager: &Pager) -> bool {
    pager.previous || pager.next || pager.page > 1 || pager.known_pages > 1
}

/// Returns up to 5 contiguous 1-based page numbers centered around `current`.
#[must_use]
pub(crate) fn page_window(current: usize, max_known: usize) -> std::ops::RangeInclusive<usize> {
    let max_known = max_known.max(current).max(1);
    let current = current.clamp(1, max_known);
    if max_known <= 5 {
        return 1..=max_known;
    }
    let mut start = current.saturating_sub(2).max(1);
    let end = (start + 4).min(max_known);
    start = end.saturating_sub(4).max(1);
    start..=end
}

pub(super) fn column(commands: &mut Commands, parent: Entity, kit: Kit) -> Entity {
    let id = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                min_width: px(0),
                row_gap: kit.m.px(6.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(parent).add_child(id);
    id
}

pub(in crate::lobby) fn draw(
    commands: &mut Commands,
    root: Entity,
    metrics: Metrics,
    kit: Kit,
    scrolled: &Scrolled,
    kept: Option<&crate::shellkit::retain::Kept>,
) {
    super::picker::layer(commands, root, kit);
    if let Some(kept) = kept {
        kept.attach(commands, root);
        return;
    }
    let compact = !matches!(
        kit.m.frame,
        crate::shellkit::Frame::Wide | crate::shellkit::Frame::Vast
    );
    let page = page_root(commands, root, kit, compact);
    let (title, formats) = masthead(commands, page, kit);
    let band = desk_and_board(commands, page, kit, compact, scrolled);
    let board = board_panel(commands, band, kit, metrics, compact, scrolled);
    commands.entity(page).insert(Page {
        metrics: kit.m,
        title,
        formats,
        board,
    });
}

fn page_root(commands: &mut Commands, root: Entity, kit: Kit, compact: bool) -> Entity {
    let page = commands
        .spawn((
            Node {
                padding: UiRect::axes(px(kit.m.body), kit.m.px(10.0)),
                row_gap: kit.m.px(10.0),
                overflow: if compact {
                    Overflow::scroll_y()
                } else {
                    Overflow::clip()
                },
                ..surfaces::page_column(px(kit.m.body_max))
            },
            Pickable::default(),
        ))
        .id();
    let desk = if compact {
        // Small windows scroll the entire desk; the leaderboard has its own bounded viewport.
        commands
            .entity(page)
            .insert((ScrollPosition::default(), surfaces::SheetScroller));
        let band = scrollbars::band_slim_stable(commands, page, true);
        commands
            .entity(band)
            .entry::<Node>()
            .and_modify(|mut n| n.flex_grow = 1.0);
        commands.entity(root).add_child(band);
        band
    } else {
        commands.entity(root).add_child(page);
        page
    };
    commands
        .entity(desk)
        .insert(crate::lobby::shell::RankedDesk(kit.m, kit.lang()));
    page
}

fn masthead(commands: &mut Commands, page: Entity, kit: Kit) -> (Entity, Entity) {
    let top = surfaces::panel(commands, kit, percent(100));
    commands
        .entity(top)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.flex_direction = FlexDirection::Row;
            node.flex_wrap = FlexWrap::Wrap;
            node.align_items = AlignItems::Center;
            node.column_gap = kit.m.space(1);
            node.padding = UiRect::axes(kit.m.space(2), kit.m.px(6.0));
        });
    commands.entity(page).add_child(top);
    let back = controls::button_compact(
        commands,
        kit,
        Some(glyph::ARROW_LEFT),
        Phrase::Back.text(kit.lang()),
        Weight::Ghost,
        Live::Yes,
        Press::Ranked(Action::Back),
    );
    orders::stop(commands, back, &ORDER, "back");
    // The head the sign-in card wears (`parts::title_lockup`); its words
    // are rewritten in place as the account signs in or out.
    let (lockup, title) = parts::title_lockup(
        commands,
        kit,
        glyph::TROPHY,
        Phrase::RankedBoard.text(kit.lang()),
    );
    let grow = parts::grow(commands);
    let formats = parts::row(commands, kit, true);
    commands
        .entity(formats)
        .entry::<Node>()
        .and_modify(|mut n| {
            n.justify_content = JustifyContent::Center;
        });
    commands
        .entity(top)
        .add_children(&[back, lockup, grow, formats]);
    (title, formats)
}

/// The page's body: the account's desk (its standing and the queue) beside
/// the public ladder on a wide window, above it on a narrow one. The desk
/// keeps one width whatever it says, so the ladder beside it never moves.
fn desk_and_board(
    commands: &mut Commands,
    page: Entity,
    kit: Kit,
    compact: bool,
    scrolled: &Scrolled,
) -> Entity {
    let band = commands
        .spawn((
            Node {
                width: percent(100),
                flex_grow: if compact { 0.0 } else { 1.0 },
                flex_shrink: if compact { 0.0 } else { 1.0 },
                min_height: px(0),
                flex_direction: if compact {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                },
                column_gap: kit.m.px(12.0),
                row_gap: kit.m.px(12.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(page).add_child(band);
    let desk = surfaces::panel(
        commands,
        kit,
        if compact {
            percent(100)
        } else {
            kit.m.px(396.0)
        },
    );
    commands
        .entity(desk)
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.flex_shrink = 0.0;
            n.min_height = px(0);
            n.row_gap = kit.m.px(8.0);
            if !compact {
                n.overflow = Overflow::clip();
                n.padding = UiRect {
                    left: px_fixed((kit.m.pad - 2.0).max(10.0)),
                    top: px_fixed((kit.m.pad - 4.0).max(10.0)),
                    bottom: px_fixed((kit.m.pad - 4.0).max(10.0)),
                    right: px_fixed(4.0),
                };
            }
        });
    commands.entity(desk).insert(Pickable::default());
    commands.entity(band).add_child(desk);
    let content = if compact {
        desk
    } else {
        let scroller = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    overflow: Overflow::scroll_y(),
                    row_gap: kit.m.px(7.0),
                    min_height: px(0),
                    padding: UiRect::right(px_fixed((kit.m.pad - 8.0).max(0.0))),
                    ..default()
                },
                surfaces::SheetScroller,
                Scrollable(List::RankedDesk),
                ScrollPosition(Vec2::new(0.0, scrolled.get(List::RankedDesk))),
                Role::Scroll,
                Pickable::default(),
            ))
            .id();
        scrollbars::attach_slim_when_needed(commands, desk, scroller, false);
        scroller
    };
    super::inline::desk(commands, desk, content, kit);
    band
}

fn pad_right(commands: &mut Commands, entity: Entity, right: Val) {
    commands
        .entity(entity)
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.padding = UiRect::right(right);
        });
}

/// Top header row of the leaderboard panel:
/// `Rangliste` title — `Spieler / Decks` & `Alle / Menschen / KIs` toggles — icon-only Reload button.
fn board_header(commands: &mut Commands, board: Entity, kit: Kit, right_inset: Val) -> Entity {
    let head = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(8.0),
                row_gap: kit.m.px(6.0),
                padding: UiRect::right(right_inset),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let title = parts::marked_line(
        commands,
        kit,
        glyph::TROPHY,
        Phrase::RankedStandings.text(kit.lang()),
        kit.m.head * 0.94,
        tokens::INK,
    );
    let space = parts::grow(commands);
    let header_controls = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(8.0),
                row_gap: kit.m.px(4.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let refresh = spawn_refresh_icon_button(commands, kit);
    commands
        .entity(head)
        .add_children(&[title, space, header_controls, refresh]);
    commands.entity(board).add_child(head);
    header_controls
}

/// Icon-only `glyph::REFRESH` button with `HoverHint` tooltip and crisp
/// hover/click spin + pulse animation.
fn spawn_refresh_icon_button(commands: &mut Commands, kit: Kit) -> Entity {
    let lang = kit.lang();
    let rest_bg = tokens::CONTROL.with_alpha(0.62);
    let hot_bg = tokens::ACCENT.with_alpha(0.20);
    let rest_rim = tokens::BORDER.with_alpha(0.75);
    let hot_rim = tokens::ACCENT.with_alpha(0.90);
    let button = commands
        .spawn((
            Role::Button,
            Node {
                width: kit.m.px(32.0),
                min_width: kit.m.px(32.0),
                height: kit.m.px(32.0),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(7.0)),
                ..default()
            },
            BackgroundColor(rest_bg),
            BorderColor::all(rest_rim),
            Feel::tinting_to(rest_bg, hot_bg),
            FeelBorder {
                rest: rest_rim,
                hot: hot_rim,
                press: tokens::ACCENT.with_alpha(0.55),
            },
            FeelShadow,
            ClickPulse::secondary(&crate::shellkit::look::TAVERN),
            Sheen,
            HoverHint(Phrase::Refresh.text(lang).to_owned()),
            Press::Ranked(Action::Refresh),
        ))
        .id();
    orders::stop(commands, button, &ORDER, "refresh");
    let icon = commands
        .spawn((
            RefreshIcon {
                button,
                angle: 0.0,
                target_spin: 0.0,
                hover_tilt: 0.0,
                seen_seq: 0,
                was_busy: false,
            },
            Text::new(glyph::REFRESH.to_string()),
            icon_tf(kit.fonts, kit.m.small * 1.02),
            TextColor(tokens::INK),
            UiTransform::default(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(button).add_child(icon);
    button
}

/// Spawns top and bottom non-scrolling scroll-edge fade + subtle chevron
/// overlays (`Pickable::IGNORE`) inside `viewport` targeting `list`.
fn spawn_scroll_edges(commands: &mut Commands, viewport: Entity, list: Entity, kit: Kit) {
    for top in [true, false] {
        let gradient = scroll_edge_gradient(top, 0.0);
        let rim = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: kit.m.px(8.0),
                    right: kit.m.px(8.0),
                    top: if top { px_fixed(0.0) } else { Val::Auto },
                    bottom: if top { Val::Auto } else { px_fixed(0.0) },
                    height: px_fixed(1.5),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(tokens::ACCENT.with_alpha(0.0)),
                Pickable::IGNORE,
            ))
            .id();
        let chevron = commands
            .spawn((
                Text::new(if top {
                    glyph::CHEVRON_UP.to_string()
                } else {
                    glyph::CHEVRON_DOWN.to_string()
                }),
                icon_tf(kit.fonts, kit.m.small * 0.80),
                TextColor(tokens::ACCENT.with_alpha(0.0)),
                Pickable::IGNORE,
            ))
            .id();
        let badge = commands
            .spawn((
                Node {
                    padding: UiRect::axes(kit.m.px(10.0), px_fixed(2.0)),
                    border: UiRect::all(px_fixed(1.0)),
                    border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.035, 0.065, 0.10, 0.0)),
                BorderColor::all(tokens::ACCENT.with_alpha(0.0)),
                Pickable::IGNORE,
            ))
            .add_child(chevron)
            .id();
        let edge = commands
            .spawn((
                ScrollEdge {
                    target: list,
                    top,
                    rim,
                    badge,
                    chevron,
                    shown: None,
                },
                Node {
                    position_type: PositionType::Absolute,
                    left: px_fixed(0.0),
                    right: kit.m.px(10.0),
                    top: if top { px_fixed(0.0) } else { Val::Auto },
                    bottom: if top { Val::Auto } else { px_fixed(0.0) },
                    height: kit.m.px(32.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: if top {
                        JustifyContent::FlexStart
                    } else {
                        JustifyContent::FlexEnd
                    },
                    padding: if top {
                        UiRect::top(px_fixed(2.0))
                    } else {
                        UiRect::bottom(px_fixed(2.0))
                    },
                    ..default()
                },
                gradient,
                ZIndex(3),
                Visibility::Hidden,
                Pickable::IGNORE,
            ))
            .add_children(&[rim, badge])
            .id();
        commands.entity(viewport).add_child(edge);
    }
}

fn scroll_edge_gradient(top: bool, alpha: f32) -> BackgroundGradient {
    let veil = Color::srgb(0.035, 0.062, 0.095);
    let stops = vec![
        ColorStop::new(veil.with_alpha(0.96 * alpha), Val::Percent(0.0)),
        ColorStop::new(veil.with_alpha(0.62 * alpha), Val::Percent(46.0)),
        ColorStop::new(veil.with_alpha(0.0), Val::Percent(100.0)),
    ];
    let linear = if top {
        LinearGradient::to_bottom(stops)
    } else {
        LinearGradient::to_top(stops)
    }
    .in_color_space(InterpolationColorSpace::Srgba);
    BackgroundGradient::from(linear)
}

fn board_panel(
    commands: &mut Commands,
    content: Entity,
    kit: Kit,
    metrics: Metrics,
    compact: bool,
    scrolled: &Scrolled,
) -> Board {
    let board = surfaces::panel(
        commands,
        kit,
        if compact { percent(100) } else { Val::Auto },
    );
    let right_inset = px_fixed((kit.m.pad - 4.0).max(0.0));
    commands
        .entity(board)
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.flex_grow = 1.0;
            n.min_height = px(0);
            n.min_width = px(0);
            n.row_gap = kit.m.px(7.0);
            n.padding = UiRect {
                left: px_fixed((kit.m.pad - 2.0).max(10.0)),
                top: px_fixed((kit.m.pad - 4.0).max(10.0)),
                bottom: px_fixed((kit.m.pad - 6.0).max(8.0)),
                right: px_fixed(4.0),
            };
            if compact {
                n.flex_shrink = 0.0;
                n.height = Val::Vh(66.0);
                n.min_height = kit.m.px(320.0);
            } else {
                // Beside the desk, the ladder takes the rest of the line.
                n.flex_basis = px(0);
            }
        });
    commands.entity(content).add_child(board);
    let header_controls = board_header(commands, board, kit, right_inset);
    let filters = column(commands, board, kit);
    pad_right(commands, filters, right_inset);
    let list = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                overflow: Overflow::scroll_y(),
                row_gap: kit.m.px(5.0),
                min_height: px(0),
                ..default()
            },
            Scrollable(List::Ranked),
            ScrollPosition(Vec2::new(0.0, scrolled.get(List::Ranked))),
            Role::Scroll,
            Pickable::default(),
        ))
        .id();
    let (viewport, _bar) = scrollbars::attach_slim_stable_viewport(commands, board, list, metrics);
    spawn_scroll_edges(commands, viewport, list, kit);

    let pager = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                column_gap: kit.m.px(8.0),
                row_gap: kit.m.px(4.0),
                padding: UiRect {
                    top: kit.m.px(6.0),
                    right: right_inset,
                    bottom: px_fixed(0.0),
                    left: px_fixed(0.0),
                },
                border: UiRect::top(px_fixed(1.0)),
                flex_shrink: 0.0,
                ..default()
            },
            BorderColor::all(tokens::BORDER.with_alpha(0.35)),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(board).add_child(pager);
    Board {
        header_controls,
        filters,
        list,
        pager,
    }
}

pub(super) fn btn(
    commands: &mut Commands,
    parent: Entity,
    kit: Kit,
    words: &str,
    action: Action,
    stop: (
        &'static crate::shellkit::focus::TabOrder,
        &'static str,
        usize,
    ),
    chosen: bool,
) {
    let b = controls::button_compact(
        commands,
        kit,
        None,
        words,
        if chosen {
            Weight::Primary
        } else {
            Weight::Secondary
        },
        Live::Yes,
        Press::Ranked(action),
    );
    orders::item(commands, b, stop.0, stop.1, stop.2);
    commands.entity(parent).add_child(b);
}

pub(super) fn label(
    commands: &mut Commands,
    parent: Entity,
    kit: Kit,
    text: &str,
    size: f32,
    ink: Color,
) {
    let line = parts::line(commands, kit, text, size, ink);
    commands.entity(parent).add_child(line);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn patch(
    mut commands: Commands,
    state: Res<LobbyState>,
    book: Option<Res<crate::lobby::ranked_profile::Book>>,
    fonts: Option<Res<crate::hud::UiFonts>>,
    pages: Query<(Entity, &Page)>,
    mut positions: Query<&mut ScrollPosition>,
    mut scrolled: ResMut<Scrolled>,
    mut painted: Local<Painted>,
) {
    let (Ok((page, slots)), Some(fonts)) = (pages.single(), fonts.as_deref()) else {
        return;
    };
    let net = &state.ranked_net;
    let ui = &state.ranked;
    let book_changed = book.as_ref().is_some_and(Res::is_changed);
    let key = (page, ui.revision, net.revision);
    if painted.key == Some(key) && !state.is_changed() && !book_changed {
        return;
    }
    if painted.key.is_none_or(|k| k.0 != page) {
        *painted = Painted::default();
    }
    painted.key = Some(key);
    let kit = Kit {
        fonts,
        m: slots.metrics,
        language: state.lobby.lang(),
    };
    let viewport = Viewport {
        format: ui.format,
        track: ui.track,
        league: ui.league,
        division: ui.division,
        players: ui.players,
        season: ui.selected_season,
        page: ui.pages.len(),
        season_page: ui.browsing_seasons.then_some(ui.season_pages.len()),
    };
    if !net.board_busy && painted.scroll.as_ref() != Some(&viewport) {
        if painted.scroll.is_some()
            && let Ok(mut scroller) = positions.get_mut(slots.board.list)
        {
            scroller.y = 0.0;
            scrolled.set(List::Ranked, 0.0);
        }
        painted.scroll = Some(viewport);
    }
    let title = if state.has_central_account() {
        Phrase::RankedTitle
    } else {
        Phrase::RankedBoard
    };
    if painted.title != Some(title) {
        painted.title = Some(title);
        commands
            .entity(slots.title)
            .insert(Text::new(title.text(kit.lang())));
    }
    paint_controls(&mut commands, slots, kit, ui, &mut painted);
    paint_board(
        &mut commands,
        &slots.board,
        kit,
        &state,
        book.as_deref(),
        &mut painted,
    );
}

fn paint_controls(commands: &mut Commands, slots: &Page, kit: Kit, ui: &Ui, painted: &mut Painted) {
    let lang = kit.lang();
    if painted.format != Some(ui.format) {
        painted.format = Some(ui.format);
        commands.entity(slots.formats).despawn_children();
        for (i, format) in Format::ALL.into_iter().enumerate() {
            btn(
                commands,
                slots.formats,
                kit,
                format_name(format, lang),
                Action::Format(format),
                (&ORDER, "format", i),
                format == ui.format,
            );
        }
    }
    let head_filter = (ui.track, ui.players);
    if painted.header_filters != Some(head_filter) {
        painted.header_filters = Some(head_filter);
        commands
            .entity(slots.board.header_controls)
            .despawn_children();
        header_filters(commands, slots.board.header_controls, kit, ui);
    }
    let filter = (ui.track, ui.league, ui.division);
    if painted.filters != Some(filter) {
        painted.filters = Some(filter);
        commands.entity(slots.board.filters).despawn_children();
        filters(commands, slots.board.filters, kit, ui);
    }
}

fn own_identity(
    state: &LobbyState,
    book: Option<&crate::lobby::ranked_profile::Book>,
) -> (Option<api::Id>, Option<String>) {
    if !state.has_central_account() {
        return (None, None);
    }
    let own_id = book
        .and_then(crate::lobby::ranked_profile::Book::own_account_id)
        .or_else(|| state.central_handle().and_then(|h| h.public_id));
    let own_handle = state
        .central
        .as_ref()
        .and_then(|c| c.profile_handle.clone());
    (own_id, own_handle)
}

fn is_own_row(row: &api::Row, own_id: Option<api::Id>, own_handle: Option<&str>) -> bool {
    if let Some(id) = own_id.filter(|id| *id != [0; 16]) {
        return row.account == id;
    }
    if let Some(target) = own_handle
        && let (Some(name), Some(tag)) = (&row.name, row.tag)
    {
        return format!("{name}#{tag:04x}").eq_ignore_ascii_case(target);
    }
    false
}

fn paint_board(
    commands: &mut Commands,
    board: &Board,
    kit: Kit,
    state: &LobbyState,
    book: Option<&crate::lobby::ranked_profile::Book>,
    painted: &mut Painted,
) {
    let net = &state.ranked_net;
    let ui = &state.ranked;
    let lang = kit.lang();
    // Keep the complete view in place, including its empty state and pager,
    // even when several filters change before a reply comes back.
    if net.board_busy && (painted.rows.is_some() || painted.seasons.is_some()) {
        return;
    }
    let (entries, next) = match &net.board {
        Some(api::Response::Board { entries, next, .. }) => (entries.as_slice(), next.is_some()),
        _ => (&[][..], false),
    };
    let notice = if net.board_error.is_some() {
        Some(Phrase::RankedBoardFailed)
    } else if entries.is_empty() {
        Some(if net.board_busy {
            Phrase::ChallengeLoading
        } else if ui.players == api::ai::BoardPlayers::Ai {
            Phrase::RankedBoardEmptyAi
        } else {
            Phrase::RankedBoardEmpty
        })
    } else {
        None
    };
    let offset = ui.pages.last().map_or(0, |(_, n)| *n);
    if ui.browsing_seasons {
        let items = match &net.board {
            Some(api::Response::Seasons { items, .. }) => items.as_slice(),
            _ => &[],
        };
        let failed = net.board_error.is_some();
        if painted
            .seasons
            .as_ref()
            .is_none_or(|(old, b, e)| old != items || *b != net.board_busy || *e != failed)
        {
            commands.entity(board.list).despawn_children();
            board::seasons(commands, board.list, kit, items, net.board_busy, failed);
            painted.seasons = Some((items.to_vec(), net.board_busy, failed));
        }
        painted.rows = None;
    } else {
        let (own_id, own_handle) = own_identity(state, book);
        let up_to_date = painted.rows.as_ref().is_some_and(|(r, o, n, id, h)| {
            r.as_slice() == entries
                && *o == offset
                && *n == notice
                && *id == own_id
                && *h == own_handle
        });
        if !up_to_date {
            commands.entity(board.list).despawn_children();
            paint_notice(commands, board.list, kit, notice);
            for (i, row) in entries.iter().enumerate() {
                let is_self = is_own_row(row, own_id, own_handle.as_deref());
                board_row(
                    commands,
                    board.list,
                    kit,
                    row,
                    (offset + i + 1, (!next).then_some(offset + entries.len())),
                    i,
                    is_self,
                );
            }
            painted.rows = Some((entries.to_vec(), offset, notice, own_id, own_handle));
            painted.seasons = None;
        }
    }

    let pager = build_pager(state, book, lang, next);
    if painted.pager.as_ref() != Some(&pager) {
        paint_pager(commands, board.pager, kit, &pager);
        painted.pager = Some(pager);
    }
}

fn build_pager(
    state: &LobbyState,
    book: Option<&crate::lobby::ranked_profile::Book>,
    lang: Lang,
    next: bool,
) -> Pager {
    let net = &state.ranked_net;
    let ui = &state.ranked;
    let self_rank = if state.has_central_account() {
        book.and_then(|b| b.own_standing(ui.format, ui.track))
            .filter(|standing| standing.rank.league != League::Unranked)
            .map(|standing| rank_name(standing.rank, lang))
    } else {
        None
    };
    if ui.browsing_seasons {
        let page = ui.season_pages.len() + 1;
        let has_next = matches!(
            net.board,
            Some(api::Response::Seasons { next: Some(_), .. })
        );
        Pager {
            page,
            known_pages: page + usize::from(has_next),
            total_known: !has_next,
            previous: !ui.season_pages.is_empty(),
            next: has_next,
            busy: net.board_busy,
            browsing_seasons: true,
            self_rank,
        }
    } else {
        let page = ui.pages.len() + 1;
        let known_pages = ui.known_pages(next);
        let total_known = ui.known_total_pages.is_some() || (!next && page == known_pages);
        Pager {
            page,
            known_pages,
            total_known,
            previous: !ui.pages.is_empty(),
            next,
            busy: net.board_busy,
            browsing_seasons: false,
            self_rank,
        }
    }
}

fn tabular_small(kit: Kit, bold: bool) -> TextFont {
    let mut font = if bold {
        tf_bold(kit.fonts, kit.m.small * 0.90)
    } else {
        tf(kit.fonts, kit.m.small * 0.90)
    };
    font.font_features = bevy::text::FontFeatures::builder()
        .enable(bevy::text::FontFeatureTag::LINING_FIGURES)
        .enable(bevy::text::FontFeatureTag::TABULAR_FIGURES)
        .build();
    font
}

/// Compact, rich `QoL` pagination bar without any Season dropdown UI:
/// - Left: compact `Seite X / Y` (or `X / Y+`) status indicator
/// - Center: First (`«`), Prev (`‹`), direct numbered page buttons around current, Next (`›`), Last (`»`)
/// - Right: `"Zu mir"` (`glyph::BULLSEYE` + tooltip) quick-jump button when ranked
#[allow(clippy::too_many_lines)]
fn paint_pager(commands: &mut Commands, container: Entity, kit: Kit, pager: &Pager) {
    let lang = kit.lang();
    commands.entity(container).despawn_children();

    // Left: compact `Seite X / Y` badge.
    let total_label = if pager.total_known {
        pager.known_pages.to_string()
    } else {
        format!("{}+", pager.known_pages)
    };
    let page_words = Phrase::RankedPageOf.fill(lang, &[&pager.page.to_string(), &total_label]);
    let page_pill = commands
        .spawn((
            Node {
                padding: UiRect::axes(kit.m.px(8.0), kit.m.px(3.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(6.0)),
                align_items: AlignItems::Center,
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(tokens::CONTROL.with_alpha(0.38)),
            BorderColor::all(tokens::BORDER.with_alpha(0.42)),
            Pickable::IGNORE,
        ))
        .with_child((
            Text::new(page_words),
            tabular_small(kit, false),
            TextColor(tokens::MUTED),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(container).add_child(page_pill);

    let left_grow = parts::grow(commands);
    commands.entity(container).add_child(left_grow);

    // Center: compact QoL pagination capsule (`« ‹ 1 2 3 4 5 › »`), only
    // where there is a second page (`docs/client-lobby.md`): four greyed
    // arrows round "Page 1 / 1" offered nothing (QA 06.12.2026, #1).
    let capsule = commands
        .spawn((
            Node {
                display: if offers_pages(pager) {
                    Display::Flex
                } else {
                    Display::None
                },
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px_fixed(2.0),
                padding: UiRect::all(px_fixed(2.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(8.0)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(tokens::CONTROL.with_alpha(0.45)),
            BorderColor::all(tokens::BORDER.with_alpha(0.50)),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(container).add_child(capsule);

    let mut order_idx = 0usize;
    let first_enabled = !pager.browsing_seasons && pager.page > 1 && !pager.busy;
    pager_btn(
        commands,
        capsule,
        kit,
        "«",
        Action::JumpPage(1),
        first_enabled,
        false,
        Phrase::RankedFirstPage.text(lang),
        &mut order_idx,
    );

    let prev_enabled = pager.previous && !pager.busy;
    pager_btn(
        commands,
        capsule,
        kit,
        "‹",
        Action::Page(false),
        prev_enabled,
        false,
        Phrase::RankedPrevPage.text(lang),
        &mut order_idx,
    );

    // Direct numbered page buttons centered around the current page.
    if !pager.browsing_seasons {
        let window = page_window(pager.page, pager.known_pages);
        let window_end = *window.end();
        for num in window {
            let active = num == pager.page;
            let enabled = !active && !pager.busy;
            let num_text = num.to_string();
            let tip = Phrase::RankedPage.fill(lang, &[&num_text]);
            pager_btn(
                commands,
                capsule,
                kit,
                &num_text,
                Action::JumpPage(num),
                enabled,
                active,
                &tip,
                &mut order_idx,
            );
        }
        if (!pager.total_known && pager.next) || window_end < pager.known_pages {
            let dots = commands
                .spawn((
                    Text::new("…"),
                    tf(kit.fonts, kit.m.small * 0.88),
                    TextColor(tokens::MUTED),
                    Node {
                        padding: UiRect::horizontal(px_fixed(3.0)),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(capsule).add_child(dots);
        }
    }

    let next_enabled = pager.next && !pager.busy;
    pager_btn(
        commands,
        capsule,
        kit,
        "›",
        Action::Page(true),
        next_enabled,
        false,
        Phrase::RankedNextPage.text(lang),
        &mut order_idx,
    );

    let last_enabled = !pager.browsing_seasons
        && !pager.busy
        && (pager.next || (pager.total_known && pager.page < pager.known_pages));
    pager_btn(
        commands,
        capsule,
        kit,
        "»",
        Action::LastPage,
        last_enabled,
        false,
        Phrase::RankedLastPage.text(lang),
        &mut order_idx,
    );

    let right_grow = parts::grow(commands);
    commands.entity(container).add_child(right_grow);

    // Right: "Zu mir" quick-jump button when the signed-in player has a ranked placement.
    if let Some(rank_label) = &pager.self_rank {
        let live = !pager.busy;
        let rest_bg = tokens::GOLD.with_alpha(if live { 0.14 } else { 0.06 });
        let hot_bg = tokens::GOLD.with_alpha(0.28);
        let rest_rim = tokens::GOLD.with_alpha(if live { 0.58 } else { 0.25 });
        let ink = if live {
            Color::srgb(1.0, 0.90, 0.56)
        } else {
            tokens::DISABLED
        };
        let jump_btn = commands
            .spawn((
                Role::Button,
                Node {
                    height: kit.m.px(26.0),
                    padding: UiRect::axes(kit.m.px(9.0), px_fixed(0.0)),
                    column_gap: kit.m.px(5.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    flex_shrink: 0.0,
                    border: UiRect::all(px_fixed(1.0)),
                    border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                    ..default()
                },
                BackgroundColor(rest_bg),
                BorderColor::all(rest_rim),
                HoverHint(Phrase::RankedJumpToSelfHint.fill(lang, &[rank_label])),
                Press::Ranked(Action::JumpToSelf),
            ))
            .id();
        if live {
            commands.entity(jump_btn).insert((
                Feel::tinting_to(rest_bg, hot_bg),
                FeelBorder {
                    rest: rest_rim,
                    hot: tokens::GOLD,
                    press: tokens::GOLD.with_alpha(0.65),
                },
                ClickPulse::gold(),
            ));
            orders::item(commands, jump_btn, &ORDER, "pager", order_idx);
        } else {
            commands.entity(jump_btn).insert(controls::Disabled);
        }
        let icon = commands
            .spawn((
                Text::new(glyph::BULLSEYE.to_string()),
                icon_tf(kit.fonts, kit.m.small * 0.86),
                TextColor(ink),
                Pickable::IGNORE,
            ))
            .id();
        let caption = commands
            .spawn((
                Text::new(Phrase::RankedJumpToSelf.text(lang)),
                tf_bold(kit.fonts, kit.m.small * 0.88),
                TextColor(ink),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(jump_btn).add_children(&[icon, caption]);
        commands.entity(container).add_child(jump_btn);
    }
}

#[allow(clippy::too_many_arguments)]
fn pager_btn(
    commands: &mut Commands,
    parent: Entity,
    kit: Kit,
    label_txt: &str,
    action: Action,
    enabled: bool,
    active: bool,
    hint: &str,
    order_idx: &mut usize,
) {
    let rest_bg = if active {
        tokens::ACCENT.with_alpha(0.24)
    } else {
        Color::NONE
    };
    let rest_rim = if active {
        tokens::ACCENT.with_alpha(0.85)
    } else {
        Color::NONE
    };
    let ink = if active {
        tokens::INK
    } else if enabled {
        tokens::INK.with_alpha(0.88)
    } else {
        tokens::DISABLED.with_alpha(0.55)
    };
    let label_font = if matches!(label_txt, "«" | "‹" | "›" | "»") {
        tf_bold(kit.fonts, kit.m.small * 1.12)
    } else {
        tabular_small(kit, active)
    };
    let button = commands
        .spawn((
            Role::Button,
            Node {
                min_width: kit.m.px(25.0),
                height: kit.m.px(24.0),
                padding: UiRect::horizontal(kit.m.px(5.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.0,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(6.0)),
                ..default()
            },
            BackgroundColor(rest_bg),
            BorderColor::all(rest_rim),
            HoverHint(hint.to_owned()),
            Press::Ranked(action),
            crate::shellkit::focus::Current(active),
        ))
        .with_child((
            Text::new(label_txt),
            label_font,
            TextColor(ink),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    if enabled {
        commands.entity(button).insert((
            Feel::tinting_to(rest_bg, tokens::ACCENT.with_alpha(0.18)),
            FeelBorder {
                rest: rest_rim,
                hot: tokens::ACCENT.with_alpha(0.75),
                press: tokens::ACCENT.with_alpha(0.45),
            },
            ClickPulse::secondary(&crate::shellkit::look::TAVERN),
        ));
        orders::item(commands, button, &ORDER, "pager", *order_idx);
        *order_idx += 1;
    } else if !active {
        commands.entity(button).insert(controls::Disabled);
    }
    commands.entity(parent).add_child(button);
}

/// What the ladder's list says instead of rows: skeleton rows while they
/// come, the kit's empty state for a group nobody is placed in yet, a
/// failure as a line.
fn paint_notice(commands: &mut Commands, list: Entity, kit: Kit, notice: Option<Phrase>) {
    let lang = kit.lang();
    match notice {
        Some(Phrase::ChallengeLoading) => {
            let rows = crate::shellkit::states::skeleton(commands, kit, 6);
            commands.entity(list).add_child(rows);
        }
        Some(empty @ (Phrase::RankedBoardEmpty | Phrase::RankedBoardEmptyAi)) => {
            let empty = crate::shellkit::states::empty(
                commands,
                kit,
                if empty == Phrase::RankedBoardEmptyAi {
                    glyph::HOUSE
                } else {
                    glyph::TROPHY
                },
                empty.text(lang),
                None,
            );
            commands.entity(empty).entry::<Node>().and_modify(|mut n| {
                n.flex_grow = 1.0;
                n.justify_content = JustifyContent::Center;
            });
            commands.entity(list).add_child(empty);
        }
        Some(msg) => label(
            commands,
            list,
            kit,
            msg.text(lang),
            kit.m.text,
            tokens::MUTED,
        ),
        None => {}
    }
}

/// Smoothly animates the icon-only Reload button's glyph: crisp 360° spin on
/// click, gentle continuous rotation while `board_busy`, and subtle hover
/// anticipation tilt. Writes nothing at rest and stays static under `reduce_motion`.
pub(super) fn animate_refresh_button(
    time: Res<Time>,
    state: Res<LobbyState>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    feels: Query<&Feel>,
    mut icons: Query<(&mut RefreshIcon, &mut UiTransform, &mut TextColor)>,
) {
    if icons.is_empty() {
        return;
    }
    let still = prefs.as_deref().is_some_and(|p| p.all().reduce_motion);
    let busy = state.ranked_net.board_busy;
    let seq = state.ranked.refresh_spin;
    let raw_dt = time.delta_secs();
    let dt = if raw_dt.is_finite() {
        raw_dt.clamp(0.0, 0.1)
    } else {
        0.0
    };
    for (mut icon, mut transform, mut color) in &mut icons {
        if icon.seen_seq != seq {
            icon.seen_seq = seq;
            if !still {
                icon.target_spin += TAU;
            }
        }
        let warmth = feels
            .get(icon.button)
            .map_or(0.0, |f| f.warmth.clamp(0.0, 1.0));
        let desired_ink = if busy || warmth > 0.15 {
            tokens::ACCENT
        } else {
            tokens::INK
        };
        if color.0 != desired_ink {
            color.0 = desired_ink;
        }
        if still {
            if icon.angle != 0.0 || icon.hover_tilt != 0.0 || icon.target_spin != 0.0 {
                icon.angle = 0.0;
                icon.hover_tilt = 0.0;
                icon.target_spin = 0.0;
                transform.rotation = Rot2::IDENTITY;
            }
            icon.was_busy = busy;
            continue;
        }
        let desired_tilt = if busy || (icon.target_spin - icon.angle).abs() > 0.05 {
            0.0
        } else {
            0.46 * warmth
        };
        let tilt_settled = (icon.hover_tilt - desired_tilt).abs() < 0.002;
        let spin_settled = !busy && (icon.target_spin - icon.angle).abs() < 0.002;
        if spin_settled && tilt_settled && icon.was_busy == busy {
            continue;
        }
        icon.was_busy = busy;
        if busy {
            icon.angle = (icon.angle + 4.0 * dt) % TAU;
            icon.target_spin = icon.angle;
        } else if (icon.target_spin - icon.angle).abs() >= 0.002 {
            let step = 1.0 - (-9.5 * dt).exp();
            icon.angle += (icon.target_spin - icon.angle) * step;
            if (icon.target_spin - icon.angle).abs() < 0.004 {
                icon.angle = 0.0;
                icon.target_spin = 0.0;
            }
        }
        if !tilt_settled {
            let step = 1.0 - (-16.0 * dt).exp();
            icon.hover_tilt += (desired_tilt - icon.hover_tilt) * step;
            if (icon.hover_tilt - desired_tilt).abs() < 0.002 {
                icon.hover_tilt = desired_tilt;
            }
        }
        transform.rotation = Rot2::radians(icon.angle + icon.hover_tilt);
    }
}

/// Updates top & bottom leaderboard scroll-edge fade/glow + chevron overlays
/// whenever scrollable entries remain above (`scroll.y > 2.0`) or below
/// (`scroll.y < max_y - 2.0`). Writes nothing when settled at rest.
#[allow(clippy::type_complexity)]
pub(crate) fn update_scroll_edges(
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    lists: Query<(&ComputedNode, &ScrollPosition)>,
    mut edges: Query<(&mut ScrollEdge, &mut Visibility, &mut BackgroundGradient)>,
    mut fills: Query<(&mut BackgroundColor, Option<&mut BorderColor>), Without<ScrollEdge>>,
    mut chevrons: Query<&mut TextColor, Without<ScrollEdge>>,
) {
    if edges.is_empty() {
        return;
    }
    let still = prefs.as_deref().is_some_and(|p| p.all().reduce_motion);
    let raw_dt = time.delta_secs();
    let dt = if raw_dt.is_finite() {
        raw_dt.clamp(0.0, 0.1)
    } else {
        0.0
    };
    let step = if still || dt <= f32::EPSILON {
        1.0
    } else {
        1.0 - (-14.0 * dt).exp()
    };

    for (mut edge, mut vis, mut grad) in &mut edges {
        let Ok((node, scroll)) = lists.get(edge.target) else {
            continue;
        };
        let inv = if node.inverse_scale_factor() > 0.0 {
            node.inverse_scale_factor()
        } else {
            1.0
        };
        let view_h = node.size().y * inv;
        let content_h = node.content_size().y * inv;
        let max_y = (content_h - view_h).max(0.0);
        let target = if max_y <= 2.0 {
            0.0
        } else if edge.top {
            if scroll.y > 2.0 {
                ((scroll.y - 2.0) / 18.0).clamp(0.40, 1.0)
            } else {
                0.0
            }
        } else if scroll.y < max_y - 2.0 {
            ((max_y - 2.0 - scroll.y) / 18.0).clamp(0.40, 1.0)
        } else {
            0.0
        };

        let next = match edge.shown {
            None => target,
            Some(prev) => {
                if (prev - target).abs() < 0.002 {
                    continue;
                }
                let eased = prev + (target - prev) * step;
                if (eased - target).abs() < 0.002 {
                    target
                } else {
                    eased
                }
            }
        };
        edge.shown = Some(next);

        let next_vis = if next > 0.01 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *vis != next_vis {
            *vis = next_vis;
        }
        *grad = scroll_edge_gradient(edge.top, next);
        if let Ok((mut rim_bg, _)) = fills.get_mut(edge.rim) {
            rim_bg.0 = tokens::ACCENT.with_alpha(0.36 * next);
        }
        if let Ok((mut badge_bg, badge_border)) = fills.get_mut(edge.badge) {
            badge_bg.0 = Color::srgba(0.035, 0.065, 0.10, 0.92 * next);
            if let Some(mut border) = badge_border {
                *border = BorderColor::all(tokens::ACCENT.with_alpha(0.38 * next));
            }
        }
        if let Ok(mut chev_ink) = chevrons.get_mut(edge.chevron) {
            chev_ink.0 = tokens::ACCENT.with_alpha(0.92 * next);
        }
    }
}

/// Scrolls the Ranked leaderboard list once after layout so the signed-in
/// player's resolved row is immediately visible in the viewport.
pub(super) fn scroll_self_into_view(
    mut state: ResMut<LobbyState>,
    pages: Query<&Page>,
    self_rows: Query<(&ComputedNode, &UiGlobalTransform, &SelfBoardRow)>,
    mut lists: Query<(&ComputedNode, &UiGlobalTransform, &mut ScrollPosition)>,
    mut scrolled: ResMut<Scrolled>,
) {
    if state.hub != super::Hub::Ranked || !state.ranked.scroll_to_self {
        return;
    }
    let Ok(page) = pages.single() else {
        return;
    };
    let deck = state.ranked.following.and_then(|target| target.deck);
    let Some((row_node, row_at, _)) = self_rows.iter().find(|(_, _, row)| row.0 == deck) else {
        return;
    };
    let Ok((view_node, view_at, mut scroll)) = lists.get_mut(page.board.list) else {
        return;
    };
    if row_node.size().y <= 0.0 || view_node.size().y <= 0.0 {
        return;
    }
    let inv = view_node.inverse_scale_factor();
    let row_top = (row_at.translation.y - row_node.size().y * 0.5) * inv;
    let row_bottom = (row_at.translation.y + row_node.size().y * 0.5) * inv;
    let view_top = (view_at.translation.y - view_node.size().y * 0.5) * inv;
    let view_bottom = (view_at.translation.y + view_node.size().y * 0.5) * inv;
    if row_top < view_top || row_bottom > view_bottom {
        let max_scroll = ((view_node.content_size().y - view_node.size().y) * inv).max(0.0);
        let delta = (row_at.translation.y - view_at.translation.y) * inv;
        scroll.y = (scroll.y + delta).clamp(0.0, max_scroll);
        scrolled.set(List::Ranked, scroll.y);
    }
    state.bypass_change_detection().ranked.scroll_to_self = false;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_window_centers_up_to_five_pages_around_current() {
        assert_eq!(page_window(1, 1), 1..=1);
        assert_eq!(page_window(1, 3), 1..=3);
        assert_eq!(page_window(1, 7), 1..=5);
        assert_eq!(page_window(4, 7), 2..=6);
        assert_eq!(page_window(6, 7), 3..=7);
        assert_eq!(page_window(7, 7), 3..=7);
    }

    /// QA 06.12.2026, #1: Silver II with two rows, "Page 1 / 1", stood
    /// beside four arrows; the arrows come with a second page.
    #[test]
    fn a_single_page_offers_no_arrows() {
        let one = Pager {
            page: 1,
            known_pages: 1,
            total_known: true,
            previous: false,
            next: false,
            busy: false,
            browsing_seasons: false,
            self_rank: None,
        };
        assert!(!offers_pages(&one));
        assert!(offers_pages(&Pager {
            next: true,
            total_known: false,
            ..one.clone()
        }));
        assert!(offers_pages(&Pager {
            known_pages: 2,
            ..one.clone()
        }));
        assert!(offers_pages(&Pager {
            page: 2,
            previous: true,
            known_pages: 2,
            ..one
        }));
    }
}
