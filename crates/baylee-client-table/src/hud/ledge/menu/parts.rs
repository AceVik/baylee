//! What the game menu's pages are made of: chips, rows, captions and a body
//! that scrolls.
use super::answer;
use super::{Duel, MenuZoom, UiButton, UiFonts, palette, tf};
use crate::ambience::Feel;
use crate::hud::{ButtonWeight, Scrolls, add_child_if_alive, glyph, icon_tf};
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;

/// What a chip's press may change.
pub(super) struct Pressed<'a> {
    pub(super) duel: &'a mut Duel,
    pub(super) panel: &'a mut MenuZoom,
    pub(super) prefs: Option<&'a mut crate::prefs::Prefs>,
}

pub(super) fn chip(
    commands: &mut Commands,
    parent: Entity,
    fonts: &UiFonts,
    label: &str,
    on: bool,
    press: impl Fn(Pressed<'_>) + Send + Sync + 'static,
) -> Entity {
    let button = loose_chip(commands, fonts, label, on, press);
    add_child_if_alive(commands, parent, button);
    button
}

/// [`chip`] with no place yet.
pub(super) fn loose_chip(
    commands: &mut Commands,
    fonts: &UiFonts,
    label: &str,
    on: bool,
    press: impl Fn(Pressed<'_>) + Send + Sync + 'static,
) -> Entity {
    let fill = if on {
        palette::CANDLE_WASH_LIT
    } else {
        palette::DIALOG_LIT
    };
    let button = commands
        .spawn((
            UiButton,
            Node {
                flex_grow: 1.0,
                flex_shrink: 0.0,
                min_height: px(28),
                max_width: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect::axes(px(7), px(4)),
                column_gap: px(4),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(7)),
                ..default()
            },
            BorderColor::all(if on {
                palette::CANDLE
            } else {
                palette::DIALOG_LINE
            }),
            BackgroundColor(fill),
            Feel::tinting_to(fill, palette::PANEL_HOT),
        ))
        .with_children(|parts| {
            if on {
                parts.spawn((
                    Text::new(glyph::CHECK.to_string()),
                    icon_tf(fonts, 10.0),
                    TextColor(palette::CANDLE),
                    Pickable::IGNORE,
                ));
            }
            // One line: a label left to wrap is broken at its longest word in
            // the row's min-content pass.
            parts.spawn((
                Text::new(label),
                tf(fonts, 11.5),
                TextLayout::no_wrap(),
                TextColor(palette::DIALOG_INK),
                Node {
                    min_width: px(0),
                    ..default()
                },
                Pickable::IGNORE,
            ));
        })
        .id();
    presses(commands, button, press);
    button
}

/// One of a phone's rows: the menu's own button with a chip's press.
pub(super) fn row_button(
    commands: &mut Commands,
    fonts: &UiFonts,
    label: &str,
    press: impl Fn(Pressed<'_>) + Send + Sync + 'static,
) -> Entity {
    let button = answer(commands, fonts, label, ButtonWeight::Secondary, None);
    commands.entity(button).insert(UiButton);
    presses(commands, button, press);
    button
}

/// Answers a press of `button` with `press`.
fn presses(
    commands: &mut Commands,
    button: Entity,
    press: impl Fn(Pressed<'_>) + Send + Sync + 'static,
) {
    commands.entity(button).observe(
        move |mut click: On<PointerClick>,
              mut duel: ResMut<Duel>,
              mut panels: Query<&mut MenuZoom>,
              mut prefs: Option<ResMut<crate::prefs::Prefs>>| {
            click.propagate(false);
            if click.button != PointerButton::Primary
                || !duel.game_menu
                || !super::priority::available(&duel)
            {
                return;
            }
            let Ok(mut panel) = panels.single_mut() else {
                return;
            };
            press(Pressed {
                duel: &mut duel,
                panel: &mut panel,
                prefs: prefs.as_deref_mut(),
            });
        },
    );
}

/// A chip that is its mark alone, with its words in the tooltip. `warns`
/// draws it in the red of what cannot be taken back.
pub(super) fn icon_chip(
    commands: &mut Commands,
    parent: Entity,
    fonts: &UiFonts,
    (mark, hint): (char, String),
    warns: bool,
    press: impl Fn(Pressed<'_>) + Send + Sync + 'static,
) -> Entity {
    let button = chip(commands, parent, fonts, "", false, press);
    let mark = commands
        .spawn((
            Text::new(mark.to_string()),
            icon_tf(fonts, 12.0),
            TextColor(if warns {
                palette::DANGER
            } else {
                palette::DIALOG_INK
            }),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .entity(button)
        .add_child(mark)
        .insert(crate::hud::Hint(hint))
        .entry::<Node>()
        .and_modify(|mut node| {
            node.flex_grow = 0.0;
            node.width = px(30);
            node.padding = UiRect::ZERO;
            node.column_gap = px(0);
        });
    if warns {
        commands
            .entity(button)
            .insert(BorderColor::all(palette::DANGER));
    }
    button
}

pub(super) fn row(commands: &mut Commands, parent: Entity) -> Entity {
    let row = commands
        .spawn((
            Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(4),
                row_gap: px(4),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    add_child_if_alive(commands, parent, row);
    row
}

pub(super) fn caption(commands: &mut Commands, parent: Entity, fonts: &UiFonts, text: &str) {
    let label = commands
        .spawn((
            Text::new(text),
            tf(fonts, 11.0),
            TextColor(palette::DIALOG_SOFT),
            Node {
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(parent).add_child(label);
}

pub(super) fn scroll(commands: &mut Commands, panel: Entity) -> Entity {
    let body = commands
        .spawn((
            Scrolls,
            ScrollPosition::default(),
            Node {
                max_height: Val::Vh(48.0),
                flex_direction: FlexDirection::Column,
                row_gap: px(5),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            Pickable::default(),
        ))
        .id();
    add_child_if_alive(commands, panel, body);
    body
}
