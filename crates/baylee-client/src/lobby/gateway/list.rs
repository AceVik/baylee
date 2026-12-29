//! The saved gateways, of which only the rows in sight are drawn.

#[allow(clippy::wildcard_imports)] // the lobby widget vocabulary
use super::*;

/// How tall a gateway row is: two lines and the room around them, and a
/// finger's height on a phone.
pub(super) fn row_height(metrics: Metrics) -> f32 {
    if metrics.frame == Frame::Compact {
        metrics.tap + 12.0
    } else {
        44.0
    }
}

/// Height of a collapsible compatibility group header.
const GROUP_HEADER_HEIGHT: f32 = 28.0;

/// Extra vertical breathing room before a non-first compatibility section.
const GROUP_SECTION_GAP: f32 = 8.0;

/// The room between two rows.
const ROW_GAP: f32 = 4.0;

/// How many rows are in sight before the list scrolls.
pub(in crate::lobby) const ROWS_IN_SIGHT: usize = 4;

/// Extra items mounted above and below the visible viewport in the lazy
/// gateway list so wheel/thumb scrolling never exposes an unmounted gap.
const OVERSCAN_ITEMS: usize = 6;

/// The side of a row's bin.
pub(super) fn bin_side(metrics: Metrics) -> f32 {
    if metrics.frame == Frame::Compact {
        30.0
    } else {
        24.0
    }
}

/// One item in the virtualized gateway list.
#[derive(Clone, Debug, PartialEq, Eq)]
enum VirtualGatewayItem {
    GroupHeader {
        group: gateway_list::GatewayGroup,
        count: usize,
        collapsed: bool,
        first: bool,
    },
    Row {
        index: usize,
        url: String,
    },
}

/// Lazy/virtualized mounting state for [`List::Gateways`]: only the slice of
/// items intersecting the scroll viewport (plus [`OVERSCAN_ITEMS`]) is
/// mounted in `window_box`, while `top_spacer` and `bottom_spacer` preserve
/// the exact total scroll height for the native scrollbar.
#[derive(Component)]
pub(in crate::lobby) struct GatewayVirtualList {
    items: Vec<VirtualGatewayItem>,
    tops: Vec<f32>,
    heights: Vec<f32>,
    viewport_height: f32,
    metrics: Metrics,
    window_start: usize,
    window_end: usize,
    top_spacer: Entity,
    window_box: Entity,
    bottom_spacer: Entity,
}

pub(super) fn group_of(probe: Option<&Probe>) -> gateway_list::GatewayGroup {
    gateway_list::GatewayGroup::of(
        probe,
        baylee_protocol::PROTOCOL_VERSION,
        baylee_view::VIEW_VERSION,
    )
}

fn group_phrase(group: gateway_list::GatewayGroup) -> Phrase {
    match group {
        gateway_list::GatewayGroup::Compatible => Phrase::GatewayGroupCompatible,
        gateway_list::GatewayGroup::Incompatible => Phrase::GatewayGroupIncompatible,
        gateway_list::GatewayGroup::Offline => Phrase::GatewayGroupOffline,
    }
}

fn group_stop_id(group: gateway_list::GatewayGroup) -> &'static str {
    match group {
        gateway_list::GatewayGroup::Compatible => "group-compatible",
        gateway_list::GatewayGroup::Incompatible => "group-incompatible",
        gateway_list::GatewayGroup::Offline => "group-offline",
    }
}

fn group_dot_color(look: &crate::shellkit::look::Look, group: gateway_list::GatewayGroup) -> Color {
    match group {
        gateway_list::GatewayGroup::Compatible => look.ready,
        gateway_list::GatewayGroup::Incompatible => palette::ACTIVE,
        gateway_list::GatewayGroup::Offline => palette::DANGER,
    }
}

fn build_virtual_items(
    state: &LobbyState,
    metrics: Metrics,
) -> (Vec<VirtualGatewayItem>, Vec<f32>, Vec<f32>, usize) {
    let gateways = state.displayed_gateways();
    let query = state.lobby.field(Field::GatewaySearch);
    let row_h = row_height(metrics);
    let mut items = Vec::new();
    let mut tops = Vec::new();
    let mut heights = Vec::new();
    let mut y = 0.0f32;
    let mut visible_rows = 0usize;
    let mut has_any = false;

    let mut push_item = |item: VirtualGatewayItem, h: f32, extra_gap: f32| {
        if !items.is_empty() {
            y += ROW_GAP + extra_gap;
        }
        tops.push(y);
        heights.push(h);
        y += h;
        items.push(item);
    };

    for group in gateway_list::GatewayGroup::ALL {
        if !state.gateway_filter.matches(group) {
            continue;
        }
        let mut indices: Vec<usize> = gateways
            .iter()
            .enumerate()
            .filter(|(_, url)| {
                let probe = state.probes.get(*url);
                group_of(probe) == group && gateway_list::matches_query(url, probe, query)
            })
            .map(|(index, _)| index)
            .collect();
        if indices.is_empty() {
            continue;
        }
        gateway_list::sort_indices(
            &mut indices,
            gateways,
            |u| state.probes.get(u),
            state.gateway_sort,
        );
        let collapsed = state.gateway_filter == gateway_list::GatewayFilter::All
            && state.gateway_collapsed[group.index()];
        let first = !has_any;
        has_any = true;
        push_item(
            VirtualGatewayItem::GroupHeader {
                group,
                count: indices.len(),
                collapsed,
                first,
            },
            GROUP_HEADER_HEIGHT,
            if first { 0.0 } else { GROUP_SECTION_GAP },
        );
        if !collapsed {
            for index in indices {
                visible_rows += 1;
                push_item(
                    VirtualGatewayItem::Row {
                        index,
                        url: gateways[index].clone(),
                    },
                    row_h,
                    0.0,
                );
            }
        }
    }

    (items, tops, heights, visible_rows)
}

fn compute_window_bounds(
    tops: &[f32],
    heights: &[f32],
    offset: f32,
    viewport_height: f32,
) -> (usize, usize, f32, f32) {
    let n = tops.len();
    if n == 0 {
        return (0, 0, 0.0, 0.0);
    }
    let from = offset.max(0.0);
    let to = (from + viewport_height).max(from);
    let first_vis = tops
        .iter()
        .zip(heights)
        .position(|(t, h)| t + h > from)
        .unwrap_or(0);
    let last_vis = tops.iter().position(|t| *t >= to).unwrap_or(n);
    let start = first_vis.saturating_sub(OVERSCAN_ITEMS);
    let end = (last_vis + OVERSCAN_ITEMS).min(n).max(start);

    let total_height = tops.last().zip(heights.last()).map_or(0.0, |(t, h)| t + h);
    let top_pad = if start > 0 { tops[start] } else { 0.0 };
    let bottom_pad = if end < n {
        let last_mounted_bottom = if end > 0 {
            tops[end - 1] + heights[end - 1]
        } else {
            0.0
        };
        (total_height - last_mounted_bottom).max(0.0)
    } else {
        0.0
    };
    (start, end, top_pad, bottom_pad)
}

fn spawn_virtual_item(
    commands: &mut Commands,
    state: &LobbyState,
    fonts: &UiFonts,
    metrics: Metrics,
    item: &VirtualGatewayItem,
) -> Entity {
    match item {
        VirtualGatewayItem::GroupHeader {
            group,
            count,
            collapsed,
            first,
        } => group_header(
            commands, state, fonts, metrics, *group, *count, *collapsed, *first,
        ),
        VirtualGatewayItem::Row { index, url } => {
            gateway_row(commands, state, fonts, metrics, *index, url)
        }
    }
}

/// Updates the mounted slice of [`GatewayVirtualList`] when the list's
/// [`ScrollPosition`] moves outside the previously mounted window.
pub(in crate::lobby) fn sync_virtual_rows(
    mut commands: Commands,
    state: Res<LobbyState>,
    fonts: Option<Res<UiFonts>>,
    mut lists: Query<(&ScrollPosition, &mut GatewayVirtualList), Changed<ScrollPosition>>,
    mut nodes: Query<&mut Node>,
    children_q: Query<&Children>,
) {
    let Some(fonts) = fonts else {
        return;
    };
    for (scroll, mut vlist) in &mut lists {
        let (start, end, top_pad, bottom_pad) =
            compute_window_bounds(&vlist.tops, &vlist.heights, scroll.y, vlist.viewport_height);
        if start == vlist.window_start && end == vlist.window_end {
            continue;
        }
        vlist.window_start = start;
        vlist.window_end = end;
        if let Ok(mut node) = nodes.get_mut(vlist.top_spacer) {
            node.height = px(top_pad);
        }
        if let Ok(mut node) = nodes.get_mut(vlist.bottom_spacer) {
            node.height = px(bottom_pad);
        }
        if let Ok(existing) = children_q.get(vlist.window_box) {
            let old: Vec<Entity> = existing.iter().collect();
            for child in old {
                commands.entity(child).try_despawn();
            }
        }
        let mut mounted = Vec::with_capacity(end.saturating_sub(start));
        for item in &vlist.items[start..end] {
            mounted.push(spawn_virtual_item(
                &mut commands,
                &state,
                &fonts,
                vlist.metrics,
                item,
            ));
        }
        commands.entity(vlist.window_box).add_children(&mounted);
    }
}

/// The saved gateways, grouped by compatibility and online status.
///
/// Four rows are in sight. A fifth and more scroll lazily inside the same
/// height, with a native scrollbar beside them, so a long list cannot grow
/// the card it stands on; the wheel, a finger and the arrow keys all move
/// it, and the row the arrows are on is kept in sight.
pub(in crate::lobby) fn list(
    commands: &mut Commands,
    state: &LobbyState,
    fonts: &UiFonts,
    metrics: Metrics,
    scrolled_to: &Scrolled,
) -> Entity {
    let row = row_height(metrics);
    let in_sight = ROWS_IN_SIGHT as f32;
    let height = in_sight * row + (in_sight - 1.0) * ROW_GAP + GROUP_HEADER_HEIGHT + ROW_GAP;
    let (items, tops, heights, visible_rows) = build_virtual_items(state, metrics);
    let scrolls = visible_rows > ROWS_IN_SIGHT;
    let offset = in_view(
        scrolled_to.get(List::Gateways),
        state.gateway_cursor,
        &items,
        &tops,
        &heights,
        height,
    );
    let list = commands
        .spawn((
            Scrollable(List::Gateways),
            ScrollPosition(Vec2::new(0.0, offset)),
            Node {
                width: percent(100),
                flex_grow: 1.0,
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                row_gap: px(0),
                overflow: Overflow::scroll_y(),
                ..default()
            },
        ))
        .id();

    if items.is_empty() {
        let empty = empty_matches(commands, state, fonts, metrics);
        commands.entity(list).add_child(empty);
        return list;
    }

    let (start, end, top_pad, bottom_pad) = compute_window_bounds(&tops, &heights, offset, height);
    let top_spacer = vspacer(commands, top_pad);
    let window_box = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: px(ROW_GAP),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let bottom_spacer = vspacer(commands, bottom_pad);

    let mut mounted = Vec::with_capacity(end.saturating_sub(start));
    for item in &items[start..end] {
        mounted.push(spawn_virtual_item(commands, state, fonts, metrics, item));
    }
    commands.entity(window_box).add_children(&mounted);
    commands
        .entity(list)
        .add_children(&[top_spacer, window_box, bottom_spacer])
        .insert(GatewayVirtualList {
            items,
            tops,
            heights,
            viewport_height: height,
            metrics,
            window_start: start,
            window_end: end,
            top_spacer,
            window_box,
            bottom_spacer,
        });

    if !scrolls {
        return list;
    }
    // The frame holds the height; the scrollbar's host fills it and puts the
    // track beside the rows.
    let frame = commands
        .spawn((
            Node {
                width: percent(100),
                height: px(height),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let _ = super::scrollbars::attach(commands, frame, list, metrics);
    frame
}

fn vspacer(commands: &mut Commands, height: f32) -> Entity {
    commands
        .spawn((
            Node {
                width: percent(100),
                height: px(height),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// The list's scroll offset with the row at `cursor` in sight: unchanged
/// when it already is, else just far enough to show the whole row (and the
/// top group header when `cursor` reaches the very first visible row).
fn in_view(
    offset: f32,
    cursor: Option<usize>,
    items: &[VirtualGatewayItem],
    tops: &[f32],
    heights: &[f32],
    height: f32,
) -> f32 {
    let Some(target) = cursor else {
        return offset;
    };
    let first_row = items
        .iter()
        .position(|item| matches!(item, VirtualGatewayItem::Row { .. }));
    let Some(pos) = items
        .iter()
        .position(|item| matches!(item, VirtualGatewayItem::Row { index, .. } if *index == target))
    else {
        return offset;
    };
    let top = if Some(pos) == first_row {
        0.0
    } else {
        tops[pos]
    };
    let bottom = tops[pos] + heights[pos];
    if top < offset {
        top
    } else if bottom > offset + height {
        bottom - height
    } else {
        offset
    }
}

fn empty_matches(
    commands: &mut Commands,
    state: &LobbyState,
    fonts: &UiFonts,
    metrics: Metrics,
) -> Entity {
    let lang = state.lobby.lang();
    let no_gateways = state.displayed_gateways().is_empty();
    let look = metrics.hour.look();
    let box_node = commands
        .spawn((
            Node {
                width: percent(100),
                padding: UiRect::axes(px(18), px(18)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(6),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(10)),
                ..default()
            },
            BackgroundColor(look.plate.pane[1]),
            BorderColor::all(look.plate.rim),
            Pickable::IGNORE,
        ))
        .id();

    let badge = commands
        .spawn((
            Node {
                width: px(36),
                height: px(36),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px(18)),
                border: UiRect::all(px(1)),
                margin: UiRect::bottom(px(2)),
                ..default()
            },
            BackgroundColor(look.accent.with_alpha(0.14)),
            BorderColor::all(look.accent.with_alpha(0.35)),
            Pickable::IGNORE,
        ))
        .id();
    let glyph = if no_gateways { '\u{f1eb}' } else { '\u{f002}' };
    let icon = commands
        .spawn((
            Text::new(glyph.to_string()),
            crate::hud::icon_tf(fonts, metrics.text),
            TextColor(metrics.hour.look().accent),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(badge).add_child(icon);

    let (heading_str, sub_str) = if no_gateways {
        (
            Phrase::GatewayNoneSaved.text(lang),
            Phrase::GatewayNoneSavedHint.text(lang),
        )
    } else {
        (
            Phrase::GatewayNoMatches.text(lang),
            Phrase::GatewayClearSearch.text(lang),
        )
    };

    let heading = commands
        .spawn((
            Text::new(heading_str.to_string()),
            crate::hud::tf_bold(fonts, metrics.text),
            TextColor(metrics.hour.look().ink),
            TextLayout::justify(Justify::Center),
            Pickable::IGNORE,
        ))
        .id();
    let sub = commands
        .spawn((
            Text::new(sub_str.to_string()),
            tf(fonts, metrics.small),
            TextColor(metrics.hour.look().muted),
            TextLayout::justify(Justify::Center),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .entity(box_node)
        .add_children(&[badge, heading, sub]);
    box_node
}

/// Collapsible section header for one [`gateway_list::GatewayGroup`].
#[allow(clippy::too_many_arguments)]
fn group_header(
    commands: &mut Commands,
    state: &LobbyState,
    fonts: &UiFonts,
    metrics: Metrics,
    group: gateway_list::GatewayGroup,
    count: usize,
    collapsed: bool,
    first: bool,
) -> Entity {
    let lang = state.lobby.lang();
    let look = metrics.hour.look();
    let chevron = if collapsed { "\u{f054}" } else { "\u{f078}" };
    let dot_color = group_dot_color(metrics.hour.look(), group);
    let header = commands
        .spawn((
            Node {
                width: percent(100),
                height: px(GROUP_HEADER_HEIGHT),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::axes(px(10), px(4)),
                margin: if first {
                    UiRect::ZERO
                } else {
                    UiRect::top(px(GROUP_SECTION_GAP))
                },
                border_radius: BorderRadius::all(px(6)),
                column_gap: px(8),
                ..default()
            },
            BackgroundColor(look.plate.rest),
            crate::shellkit::surfaces::elevation_control(),
            Press::Front(FrontPress::ToggleGatewayGroup(group)),
            super::front::keys::stop(state, group_stop_id(group)),
            crate::ambience::Feel::tinting_to(look.plate.rest, look.plate.hot),
            crate::ambience::FeelShadow,
        ))
        .id();
    let left = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: px(8),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let arrow = commands
        .spawn((
            Text::new(chevron),
            crate::hud::icon_tf(fonts, metrics.small),
            TextColor(metrics.hour.look().muted),
            Pickable::IGNORE,
        ))
        .id();
    let status_dot = commands
        .spawn((
            Node {
                width: px(7),
                height: px(7),
                border_radius: BorderRadius::all(px(4)),
                ..default()
            },
            BackgroundColor(dot_color),
            Pickable::IGNORE,
        ))
        .id();
    let label = commands
        .spawn((
            Text::new(group_phrase(group).text(lang).to_string()),
            crate::hud::tf_bold(fonts, metrics.small),
            TextColor(metrics.hour.look().ink),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .entity(left)
        .add_children(&[arrow, status_dot, label]);

    let badge = group_count_badge(commands, fonts, metrics, dot_color, count);
    commands.entity(header).add_children(&[left, badge]);
    header
}

fn group_count_badge(
    commands: &mut Commands,
    fonts: &UiFonts,
    metrics: Metrics,
    dot_color: Color,
    count: usize,
) -> Entity {
    let badge = commands
        .spawn((
            Node {
                min_width: px(24),
                height: px(18),
                padding: UiRect::axes(px(7), px(1)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(9)),
                ..default()
            },
            BackgroundColor(dot_color.with_alpha(0.14)),
            BorderColor::all(dot_color.with_alpha(0.35)),
            Pickable::IGNORE,
        ))
        .id();
    let count_text = commands
        .spawn((
            Text::new(count.to_string()),
            crate::hud::tf_bold(fonts, (metrics.small - 1.0).max(10.0)),
            TextColor(metrics.hour.look().ink),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(badge).add_child(count_text);
    badge
}
