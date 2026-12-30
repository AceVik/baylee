//! The cards beside and under each other, and the one that adds a gateway.

#[allow(clippy::wildcard_imports)] // the lobby widget vocabulary
use super::*;
use crate::hud::{glyph, icon_tf, tf_bold};
use crate::shellkit::controls::Kit;
use crate::shellkit::metrics::px_fixed;
use crate::shellkit::{Frame as Class, tokens};

/// How many rows of cards are in sight before the list scrolls.
pub(in crate::lobby) const ROWS_IN_SIGHT: usize = 3;

/// The least height of a window that has room for all of them over the
/// community's doors and the legal lines.
const THREE_ROWS_FROM: f32 = 960.0;

/// The room a card's shadow and its ring need inside a list that clips.
const AIR: f32 = 4.0;

/// The least width, at the plain text size, that holds what a card says on a
/// phone in every language, and what the list's bar takes beside the cards.
const CARD_ON_A_PHONE: f32 = 290.0;
const BAR: f32 = 16.0;

/// How many cards stand beside each other: two, except where a card would be
/// narrower than its own words.
fn columns(kit: Kit, room: face::Room) -> usize {
    let narrow = match room {
        face::Room::Phone { width, .. } => {
            (width - gap(kit, 2) - BAR) * 0.5 < CARD_ON_A_PHONE * kit.m.factor
        }
        face::Room::Desk { .. } => kit.m.frame == Class::Compact,
    };
    if narrow { 1 } else { 2 }
}

/// The room between two cards.
fn gap(kit: Kit, columns: usize) -> f32 {
    kit.m.scaled(if columns == 1 {
        // One under the other: a tab stands out into it.
        14.0
    } else if kit.m.frame == Class::Phone {
        7.0
    } else {
        10.0
    })
}

/// The saved gateways as cards, and the way to another one. Answers with the
/// three dots that the open menu hangs from, if one is open.
///
/// `room` is what a phone's panel has left for them: the title and the search
/// stay where they are, and the cards scroll under them, the way to another
/// one with them. A desk has the room, and a frame of its own height.
pub(super) fn grid(
    commands: &mut Commands,
    state: &LobbyState,
    kit: Kit,
    scrolled_to: &Scrolled,
    room: face::Room,
) -> (Entity, Option<Entity>) {
    let cards = state.gateway_cards();
    let columns = columns(kit, room);
    let gap = gap(kit, columns);
    let size = card::Size::of(kit);
    let high = size.height;
    #[allow(clippy::cast_precision_loss)] // a screenful
    let tall = |rows: usize| rows as f32 * high + (rows.max(1) - 1) as f32 * gap;
    let rows = cards.len().div_ceil(columns);
    let (scrolls, sight) = match room {
        face::Room::Phone { height: room, .. } => {
            let all = (cards.len() + 1).div_ceil(columns);
            // Two rows are the least that is a list: with less room the page
            // scrolls as well.
            (tall(all) > room, room.max(tall(2)))
        }
        face::Room::Desk { height } => {
            let sight = if height < THREE_ROWS_FROM * kit.m.factor {
                ROWS_IN_SIGHT - 1
            } else {
                ROWS_IN_SIGHT
            };
            (rows > sight, tall(sight))
        }
    };
    let cards_even = cards.len().is_multiple_of(columns);
    // The last row has room for one more: that is where another one is added.
    let beside = size.phone || (!scrolls && !cards_even);
    let whole = commands
        .spawn((
            Node {
                width: percent(100),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                row_gap: px(gap),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if cards.is_empty() {
        let none = nothing_found(commands, state, kit);
        commands.entity(whole).add_child(none);
    }
    let list = cells(commands, columns, gap, high);
    let live = picker_ready(state);
    let mut anchor = None;
    for (nth, at) in cards.into_iter().enumerate() {
        let Some(card) = card::Card::of(state, at) else {
            continue;
        };
        let (cell, dots) = card::card(commands, kit, &card, nth, live);
        commands.entity(list).add_child(cell);
        if state.menu == Some(menus::ShellMenu::Gateway(at)) {
            anchor = Some(dots);
        }
    }
    let add = add_card(commands, state, kit, live);
    if beside {
        if cards_even {
            commands
                .entity(add)
                .entry::<Node>()
                .and_modify(move |mut node| {
                    node.grid_column = GridPlacement::span(u16::try_from(columns).unwrap_or(1));
                });
        }
        commands.entity(list).add_child(add);
    } else {
        commands
            .entity(add)
            .entry::<Node>()
            .and_modify(move |mut node| node.height = px(kit.m.control));
    }
    if scrolls {
        let frame = scrolling(commands, kit, list, sight, size.tab, scrolled_to);
        commands.entity(whole).add_child(frame);
    } else {
        commands.entity(whole).add_child(list);
    }
    if !beside {
        commands.entity(whole).add_child(add);
    }
    (whole, anchor)
}

/// Lets the cards of `list` scroll in a frame that shows `sight` of them, and
/// answers with the frame.
fn scrolling(
    commands: &mut Commands,
    kit: Kit,
    list: Entity,
    sight: f32,
    tab: f32,
    scrolled_to: &Scrolled,
) -> Entity {
    commands
        .entity(list)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.flex_grow = 1.0;
            node.padding = UiRect {
                // The first card's tab stands out over its edge.
                top: px(AIR + tab),
                ..UiRect::all(px_fixed(AIR))
            };
            node.overflow = Overflow::scroll_y();
        });
    commands.entity(list).remove::<Pickable>().insert((
        Scrollable(List::Gateways),
        ScrollPosition(Vec2::new(0.0, scrolled_to.get(List::Gateways))),
    ));
    // The frame holds the height; the scrollbar's host fills it and puts the
    // track beside the cards. What the cards need for their shadows is taken
    // from the room around, so that they stand in line with the rest of the
    // panel.
    let frame = commands
        .spawn((
            Node {
                height: px(sight + 2.0 * AIR + tab),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                margin: UiRect {
                    top: px(-AIR - tab),
                    ..UiRect::all(px_fixed(-AIR))
                },
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let _ = super::super::scrollbars::attach(
        commands,
        frame,
        list,
        super::super::front::faces::field_metrics(kit),
    );
    super::super::scrollbars::keep_hour(commands, frame, kit.m.hour);
    frame
}

/// The empty grid the cards go into, `columns` beside each other.
fn cells(commands: &mut Commands, columns: usize, gap: f32, high: f32) -> Entity {
    commands
        .spawn((
            motion::Grid { columns, gap },
            Node {
                display: Display::Grid,
                width: percent(100),
                flex_shrink: 0.0,
                grid_template_columns: vec![RepeatedGridTrack::minmax(
                    u16::try_from(columns).unwrap_or(1),
                    MinTrackSizingFunction::Px(0.0),
                    MaxTrackSizingFunction::Fraction(1.0),
                )],
                grid_auto_rows: vec![GridTrack::px(high)],
                column_gap: px(gap),
                row_gap: px(gap),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// "+ Add a gateway": quieter than a card, for it is none.
fn add_card(commands: &mut Commands, state: &LobbyState, kit: Kit, live: bool) -> Entity {
    let look = kit.look();
    let ink = if live { look.muted } else { look.disabled };
    let ground = look.plate.well.with_alpha(look.plate.well.alpha() * 0.45);
    // While its panel stands open below, the card says so and shuts it.
    let open = state.picker.adding;
    let rim = if open {
        look.accent
    } else {
        look.plate.rim.with_alpha(0.5)
    };
    let add = commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: kit.m.px(9.0),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(ground),
            BorderColor::all(rim),
            super::super::front::keys::stop(state, "add-gateway"),
        ))
        .id();
    if live {
        commands.entity(add).insert((
            Press::Front(FrontPress::AddPanel(!open)),
            Pickable::default(),
            bevy::picking::hover::PickingInteraction::default(),
            crate::ambience::Feel::tinting_to(ground, look.plate.row[1]),
            crate::ambience::FeelBorder {
                rest: rim,
                hot: look.accent.with_alpha(0.9),
                press: look.accent,
            },
            crate::ambience::ClickPulse::secondary(look),
        ));
    } else {
        commands
            .entity(add)
            .insert((Pickable::IGNORE, crate::shellkit::controls::Disabled));
    }
    let plus = commands
        .spawn((
            Text::new(glyph::PLUS.to_string()),
            icon_tf(kit.fonts, kit.m.small),
            TextColor(if live { look.accent } else { ink }),
            Pickable::IGNORE,
        ))
        .id();
    let words = commands
        .spawn((
            Text::new(Phrase::LinkGatewayAdd.text(kit.lang()).to_owned()),
            tf_bold(kit.fonts, kit.m.small + 1.0),
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(add).add_children(&[plus, words]);
    add
}

/// The search fits nothing.
fn nothing_found(commands: &mut Commands, state: &LobbyState, kit: Kit) -> Entity {
    let look = kit.look();
    let none = commands
        .spawn((
            Node {
                width: percent(100),
                height: px(card::Size::of(kit).height),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: kit.m.px(9.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let sign = commands
        .spawn((
            Text::new(glyph::MAGNIFIER.to_string()),
            icon_tf(kit.fonts, kit.m.small),
            TextColor(look.muted),
            Pickable::IGNORE,
        ))
        .id();
    let words = commands
        .spawn((
            Text::new(Phrase::GatewayNoMatches.text(state.lobby.lang()).to_owned()),
            tf(kit.fonts, kit.m.text),
            TextColor(look.muted),
            Node {
                flex_shrink: 1.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(none).add_children(&[sign, words]);
    none
}
