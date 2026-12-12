//! Language choices on the front door and inside the lobby.
use super::{Lang, LobbyState, Phrase, Press, SharedPress};
use crate::shellkit::controls::{self, Kit};
use crate::shellkit::focus::{Current, Stop};
use crate::shellkit::role::Role;
use crate::shellkit::{px_fixed, surfaces, tokens};
use bevy::prelude::*;

pub(super) fn lang_menu_popover(
    commands: &mut Commands,
    kit: Kit,
    table: &'static str,
    lang: Lang,
    open: bool,
) -> Entity {
    let mut menu_cmd = commands.spawn((
        Role::Opaque,
        Node {
            display: if open { Display::Flex } else { Display::None },
            position_type: PositionType::Absolute,
            top: px_fixed(kit.m.hit + 4.0),
            right: px_fixed(0.0),
            min_width: px_fixed(if Lang::ALL.len() > 6 { 380.0 } else { 184.0 }),
            flex_direction: FlexDirection::Column,
            row_gap: px_fixed(3.0),
            padding: UiRect::all(px_fixed(6.0)),
            border: UiRect::all(px_fixed(1.0)),
            border_radius: BorderRadius::all(px_fixed(12.0)),
            ..default()
        },
        if open {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        },
        BackgroundColor(Color::srgba(0.05, 0.09, 0.14, 0.98)),
        BorderColor::all(tokens::PRIMARY_EDGE.with_alpha(0.65)),
        surfaces::popover_shadow(),
        GlobalZIndex(tokens::z::POPOVER),
        Press::Shared(SharedPress::PickerNothing),
    ));
    if open {
        menu_cmd.insert((
            crate::lobby::menus::Opening::default(),
            UiTransform::from_translation(Val2::new(px_fixed(0.0), px_fixed(-5.0))),
        ));
    }
    let menu = menu_cmd.id();

    let header = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::axes(px_fixed(8.0), px_fixed(4.0)),
                column_gap: px_fixed(6.0),
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let header_icon = commands
        .spawn((
            Text::new("\u{f0ac}"),
            crate::hud::icon_tf(kit.fonts, kit.m.small * 0.78),
            TextColor(tokens::ACCENT),
            Pickable::IGNORE,
        ))
        .id();
    let header_text = commands
        .spawn((
            Text::new(Phrase::Language.text(lang)),
            crate::hud::tf_bold(kit.fonts, kit.m.small * 0.84),
            TextColor(tokens::MUTED),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .entity(header)
        .add_children(&[header_icon, header_text]);
    commands.entity(menu).add_child(header);

    let columns = if Lang::ALL.len() > 6 { 2 } else { 1 };
    for (row_index, row) in Lang::ALL.chunks(columns).enumerate() {
        let line = commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    column_gap: px_fixed(4.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        for (column, &offered) in row.iter().enumerate() {
            let item = lang_menu_item(
                commands,
                kit,
                table,
                row_index * columns + column,
                offered,
                offered == lang,
            );
            commands
                .entity(item)
                .entry::<Node>()
                .and_modify(|mut node| {
                    node.width = Val::Auto;
                    node.flex_grow = 1.0;
                    node.flex_basis = Val::Percent(0.0);
                });
            commands.entity(line).add_child(item);
        }
        commands.entity(menu).add_child(line);
    }
    menu
}

fn lang_menu_item(
    commands: &mut Commands,
    kit: Kit,
    table: &'static str,
    i: usize,
    offered: Lang,
    on: bool,
) -> Entity {
    let row_bg = if on {
        tokens::SELECTED
    } else {
        Color::srgba(1.0, 1.0, 1.0, 0.02)
    };
    let row_border = if on {
        tokens::ACCENT.with_alpha(0.45)
    } else {
        Color::NONE
    };
    let item_face = commands
        .spawn((
            Role::MenuItem,
            Node {
                width: Val::Percent(100.0),
                min_height: px_fixed(kit.m.control * 0.82),
                padding: UiRect::axes(kit.m.px(10.0), px_fixed(0.0)),
                column_gap: kit.m.px(8.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::FlexStart,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(row_bg),
            BorderColor::all(row_border),
            BoxShadow::default(),
            crate::ambience::Feel::tinting_to(row_bg, tokens::HOVER),
            crate::ambience::FeelBorder {
                rest: row_border,
                hot: tokens::ACCENT.with_alpha(0.60),
                press: tokens::ACCENT,
            },
            crate::ambience::ClickPulse::ghost(),
        ))
        .id();
    let item_words = commands
        .spawn((
            Text::new(offered.name()),
            if on {
                crate::hud::tf_bold(kit.fonts, kit.m.small)
            } else {
                crate::hud::tf(kit.fonts, kit.m.small)
            },
            TextColor(if on { tokens::INK } else { tokens::MUTED }),
            TextLayout::no_wrap(),
            Node {
                flex_grow: 1.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let code_pill = commands
        .spawn((
            Text::new(offered.code().to_ascii_uppercase()),
            crate::hud::tf(kit.fonts, kit.m.small * 0.78),
            TextColor(tokens::MUTED.with_alpha(0.75)),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .entity(item_face)
        .add_children(&[item_words, code_pill]);
    if on {
        let check = commands
            .spawn((
                Text::new("\u{f00c}"),
                crate::hud::icon_tf(kit.fonts, kit.m.small * 0.82),
                TextColor(tokens::ACCENT),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(item_face).add_child(check);
    }
    let item = controls::hit(
        commands,
        kit,
        item_face,
        (
            Press::Shared(SharedPress::PickLang(offered)),
            Stop::item(table, "lang", u8::try_from(i).unwrap_or(u8::MAX)),
            Current(on),
        ),
    );
    commands
        .entity(item)
        .entry::<Node>()
        .and_modify(|mut node| node.width = Val::Percent(100.0));
    item
}

/// Builds the language popover card for the Lobby header.
#[allow(clippy::too_many_lines)]
pub(super) fn language_popover(commands: &mut Commands, state: &LobbyState, kit: Kit) -> Entity {
    let lang = state.lobby.lang();
    let card = commands
        .spawn((
            crate::shellkit::role::Role::Opaque,
            Node {
                min_width: kit.m.px(if Lang::ALL.len() > 6 { 400.0 } else { 196.0 }),
                flex_direction: FlexDirection::Column,
                row_gap: kit.m.px(4.0),
                padding: UiRect::all(kit.m.px(8.0)),
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PANEL)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            crate::shellkit::glass::ground(crate::shellkit::glass::Density::Solid),
            crate::shellkit::glass::rim(),
            surfaces::popover_shadow(),
            GlobalZIndex(tokens::z::POPOVER),
            Press::Shared(SharedPress::PickerNothing),
        ))
        .id();
    let head = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::axes(kit.m.px(8.0), kit.m.px(4.0)),
                column_gap: kit.m.px(6.0),
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let head_icon = commands
        .spawn((
            Text::new("\u{f0ac}"),
            crate::hud::icon_tf(kit.fonts, kit.m.small * 0.82),
            TextColor(tokens::ACCENT),
            Pickable::IGNORE,
        ))
        .id();
    let head_title = commands
        .spawn((
            Text::new(Phrase::Language.text(lang)),
            crate::hud::tf_bold(kit.fonts, kit.m.small * 0.88),
            TextColor(tokens::MUTED),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(head).add_children(&[head_icon, head_title]);
    commands.entity(card).add_child(head);
    let columns = if Lang::ALL.len() > 6 { 2 } else { 1 };
    for row in Lang::ALL.chunks(columns) {
        let line = commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    column_gap: kit.m.px(4.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        for &offered in row {
            let on = offered == lang;
            let row_bg = if on {
                tokens::SELECTED
            } else {
                Color::srgba(1.0, 1.0, 1.0, 0.02)
            };
            let row_border = if on {
                tokens::ACCENT.with_alpha(0.45)
            } else {
                Color::NONE
            };
            let face = commands
                .spawn((
                    crate::shellkit::role::Role::MenuItem,
                    Node {
                        width: Val::Percent(100.0),
                        min_height: px_fixed(kit.m.control * 0.82),
                        padding: UiRect::axes(kit.m.px(10.0), px_fixed(0.0)),
                        column_gap: kit.m.px(8.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::FlexStart,
                        border: UiRect::all(px_fixed(1.0)),
                        border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                        ..default()
                    },
                    BackgroundColor(row_bg),
                    BorderColor::all(row_border),
                    crate::ambience::Feel::tinting_to(row_bg, tokens::HOVER),
                    crate::ambience::FeelBorder {
                        rest: row_border,
                        hot: tokens::ACCENT.with_alpha(0.60),
                        press: tokens::ACCENT,
                    },
                ))
                .id();
            let words = commands
                .spawn((
                    Text::new(offered.name()),
                    if on {
                        crate::hud::tf_bold(kit.fonts, kit.m.small)
                    } else {
                        crate::hud::tf(kit.fonts, kit.m.small)
                    },
                    TextColor(if on { tokens::INK } else { tokens::MUTED }),
                    Node {
                        flex_grow: 1.0,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();
            let code = commands
                .spawn((
                    Text::new(offered.code().to_ascii_uppercase()),
                    crate::hud::tf(kit.fonts, kit.m.small * 0.78),
                    TextColor(tokens::MUTED.with_alpha(0.75)),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(face).add_children(&[words, code]);
            if on {
                let check = commands
                    .spawn((
                        Text::new("\u{f00c}"),
                        crate::hud::icon_tf(kit.fonts, kit.m.small * 0.82),
                        TextColor(tokens::ACCENT),
                        Pickable::IGNORE,
                    ))
                    .id();
                commands.entity(face).add_child(check);
            }
            let item = controls::hit(
                commands,
                kit,
                face,
                Press::Shared(SharedPress::PickLang(offered)),
            );
            commands
                .entity(item)
                .entry::<Node>()
                .and_modify(|mut node| {
                    node.width = Val::Auto;
                    node.flex_grow = 1.0;
                    node.flex_basis = Val::Percent(0.0);
                });
            commands.entity(line).add_child(item);
        }
        commands.entity(card).add_child(line);
    }
    card
}
