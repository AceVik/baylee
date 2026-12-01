//! Retained board body. The scroll region and its scrollbar survive network refreshes.
use super::board::{board_row, filters};
use super::{
    Action, Format, Kit, Lang, League, List, Live, LobbyState, Metrics, ORDER, Phrase, Press,
    Scrolled, Track, Ui, Weight, api, board, controls, format_name, orders, parts, tokens,
};
use crate::hud::glyph;
use crate::lobby::{Scrollable, scrollbars};
use crate::shellkit::{ShellMetrics, surfaces};
use bevy::prelude::*;

#[derive(Component)]
pub(super) struct Page {
    metrics: ShellMetrics,
    title: Entity,
    formats: Entity,
    board: Board,
}

struct Board {
    filters: Entity,
    loading: Entity,
    list: Entity,
    pager: Entity,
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
    filters: Option<(Track, League, Option<u8>, api::ai::BoardPlayers)>,
    rows: Option<PaintedRows>,
    seasons: Option<(Vec<api::Season>, bool, bool)>,
    pager: Option<Pager>,
    busy: Option<bool>,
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

#[derive(PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // four independent switches of one strip
struct Pager {
    season: String,
    browsing_seasons: bool,
    page: usize,
    previous: bool,
    next: bool,
    busy: bool,
}

pub(super) fn column(commands: &mut Commands, parent: Entity, kit: Kit) -> Entity {
    let id = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                min_width: px(0),
                row_gap: kit.m.space(1),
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
                width: percent(100),
                max_width: px(kit.m.body_max),
                min_height: px(0),
                flex_grow: 1.0,
                align_self: AlignSelf::Center,
                margin: UiRect::horizontal(Val::Auto),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(kit.m.body)),
                row_gap: kit.m.space(2),
                overflow: if compact {
                    Overflow::scroll_y()
                } else {
                    Overflow::clip()
                },
                ..default()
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
            node.padding = UiRect::axes(kit.m.space(2), kit.m.space(1));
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
                column_gap: kit.m.space(2),
                row_gap: kit.m.space(2),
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
            kit.m.px(420.0)
        },
    );
    commands
        .entity(desk)
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.flex_shrink = 0.0;
            n.min_height = px(0);
            n.row_gap = kit.m.space(1);
            if !compact {
                n.overflow = Overflow::clip();
                n.padding = UiRect {
                    left: crate::shellkit::px_fixed(kit.m.pad),
                    top: crate::shellkit::px_fixed(kit.m.pad),
                    bottom: crate::shellkit::px_fixed(kit.m.pad),
                    right: crate::shellkit::px_fixed(4.0),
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
                    row_gap: kit.m.space(1),
                    min_height: px(0),
                    padding: UiRect::right(crate::shellkit::px_fixed((kit.m.pad - 8.0).max(0.0))),
                    ..default()
                },
                surfaces::SheetScroller,
                Scrollable(List::RankedDesk),
                ScrollPosition(Vec2::new(0.0, scrolled.get(List::RankedDesk))),
                crate::shellkit::Role::Scroll,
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

fn board_header(commands: &mut Commands, board: Entity, kit: Kit, right_inset: Val) -> Entity {
    let head = parts::row(commands, kit, true);
    pad_right(commands, head, right_inset);
    let title = parts::marked_line(
        commands,
        kit,
        glyph::TROPHY,
        Phrase::RankedStandings.text(kit.lang()),
        kit.m.head,
        tokens::INK,
    );
    let space = parts::grow(commands);
    let loading = parts::line(
        commands,
        kit,
        Phrase::RankedBoardLoading.text(kit.lang()),
        kit.m.small,
        tokens::MUTED,
    );
    commands.entity(loading).insert(Visibility::Hidden);
    let refresh = controls::button_compact(
        commands,
        kit,
        Some(glyph::REFRESH),
        Phrase::Refresh.text(kit.lang()),
        Weight::Ghost,
        Live::Yes,
        Press::Ranked(Action::Refresh),
    );
    orders::stop(commands, refresh, &ORDER, "refresh");
    commands
        .entity(head)
        .add_children(&[title, space, loading, refresh]);
    commands.entity(board).add_child(head);
    loading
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
    let right_inset = crate::shellkit::px_fixed((kit.m.pad - 4.0).max(0.0));
    commands
        .entity(board)
        .entry::<Node>()
        .and_modify(move |mut n| {
            n.flex_grow = 1.0;
            n.min_height = px(0);
            n.min_width = px(0);
            n.row_gap = kit.m.space(2);
            n.padding = UiRect {
                left: crate::shellkit::px_fixed(kit.m.pad),
                top: crate::shellkit::px_fixed(kit.m.pad),
                bottom: crate::shellkit::px_fixed(kit.m.pad),
                right: crate::shellkit::px_fixed(4.0),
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
    let loading = board_header(commands, board, kit, right_inset);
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
            crate::shellkit::Role::Scroll,
            Pickable::default(),
        ))
        .id();
    scrollbars::attach_slim_stable(commands, board, list, metrics);
    let pager = parts::row(commands, kit, true);
    pad_right(commands, pager, right_inset);
    commands.entity(board).add_child(pager);
    Board {
        filters,
        loading,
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
        german: state.lobby.lang() == Lang::De,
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
    let filter = (ui.track, ui.league, ui.division, ui.players);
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
    if painted.busy != Some(net.board_busy) {
        painted.busy = Some(net.board_busy);
        commands.entity(board.loading).insert(if net.board_busy {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    // Keep the complete view in place, including its empty state and pager,
    // even when several filters change before a reply comes back.
    if net.board_busy && (painted.rows.is_some() || painted.seasons.is_some()) {
        return;
    }
    let (season, entries, next) = match &net.board {
        Some(api::Response::Board {
            season,
            entries,
            next,
        }) => (season.name.as_str(), entries.as_slice(), next.is_some()),
        _ => ("", &[][..], false),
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
                board_row(commands, board.list, kit, row, offset + i + 1, i, is_self);
            }
            painted.rows = Some((entries.to_vec(), offset, notice, own_id, own_handle));
            painted.seasons = None;
        }
    }
    let pager = if ui.browsing_seasons {
        Pager {
            season: Phrase::RankedSeasons.text(lang).to_owned(),
            browsing_seasons: true,
            page: ui.season_pages.len() + 1,
            previous: !ui.season_pages.is_empty(),
            next: matches!(
                net.board,
                Some(api::Response::Seasons { next: Some(_), .. })
            ),
            busy: net.board_busy,
        }
    } else {
        Pager {
            season: season.to_owned(),
            browsing_seasons: false,
            page: ui.pages.len() + 1,
            previous: !ui.pages.is_empty(),
            next,
            busy: net.board_busy,
        }
    };
    if painted.pager.as_ref() != Some(&pager) {
        paint_pager(commands, board.pager, kit, &pager);
        painted.pager = Some(pager);
    }
}

fn paint_pager(commands: &mut Commands, container: Entity, kit: Kit, pager: &Pager) {
    let lang = kit.lang();
    commands.entity(container).despawn_children();
    let words = Phrase::RankedPage.fill(lang, &[&pager.page.to_string()]);
    label(commands, container, kit, &words, kit.m.small, tokens::MUTED);
    let season_button = parts::menu_button_open(
        commands,
        kit,
        if pager.season.is_empty() {
            Phrase::RankedSeasons.text(lang)
        } else {
            &pager.season
        },
        Weight::Ghost,
        pager.browsing_seasons,
        Press::Ranked(Action::Seasons),
    );
    orders::stop(commands, season_button, &ORDER, "season");
    commands.entity(container).add_child(season_button);
    let grow = parts::grow(commands);
    commands.entity(container).add_child(grow);
    // A single page turns nowhere: no arrows to read and refuse.
    if !pager.previous && !pager.next {
        return;
    }
    for (i, (on, forward, icon, txt)) in [
        (
            pager.previous,
            false,
            glyph::ARROW_LEFT,
            Phrase::ChallengePrevious,
        ),
        (pager.next, true, glyph::ARROW_RIGHT, Phrase::ChallengeNext),
    ]
    .into_iter()
    .enumerate()
    {
        let b = controls::button_compact(
            commands,
            kit,
            Some(icon),
            txt.text(lang),
            Weight::Ghost,
            if on && !pager.busy {
                Live::Yes
            } else {
                Live::No(Phrase::RankedNoPage.text(lang))
            },
            Press::Ranked(Action::Page(forward)),
        );
        if on && !pager.busy {
            orders::item(commands, b, &ORDER, "pager", i);
        }
        commands.entity(container).add_child(b);
    }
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

/// Scrolls the Ranked leaderboard list once after layout so the signed-in
/// player's resolved row is immediately visible in the viewport.
pub(super) fn scroll_self_into_view(
    mut state: ResMut<LobbyState>,
    pages: Query<&Page>,
    self_rows: Query<(&ComputedNode, &UiGlobalTransform), With<super::board::SelfBoardRow>>,
    mut lists: Query<(&ComputedNode, &UiGlobalTransform, &mut ScrollPosition)>,
    mut scrolled: ResMut<Scrolled>,
) {
    if state.hub != super::Hub::Ranked || !state.ranked.scroll_to_self {
        return;
    }
    let Ok(page) = pages.single() else {
        return;
    };
    let Some((row_node, row_at)) = self_rows.iter().next() else {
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
