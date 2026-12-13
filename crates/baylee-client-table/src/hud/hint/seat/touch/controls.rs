//! A full-window input shield and thumb-sized controls for the same
//! detailed portrait that mouse and keyboard users see.
use super::{Action, Duel, PlayerId};
use crate::ambience::{ClickPulse, Feel};
use crate::hud::{UiFonts, glyph, palette, table_icon_tf, tf_bold};
use baylee_client_core::i18n::{Lang, Phrase};
use bevy::prelude::*;

pub(in super::super) fn backdrop(commands: &mut Commands) -> Entity {
    commands
        .spawn((
            Name::new("SeatDetailsShade"),
            Action::Dismiss,
            crate::table::DuelStage,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            BackgroundColor(Color::NONE),
            GlobalZIndex(super::super::super::G_HINT),
            Pickable::default(),
        ))
        .id()
}

fn indicator(commands: &mut Commands, parent: Entity, duel: &Duel, player: PlayerId) {
    if let Some(view) = &duel.view {
        let progress = commands
            .spawn((
                ChildOf(parent),
                Node {
                    margin: UiRect::vertical(px(5)),
                    column_gap: px(6),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        for seat in &view.seats {
            let selected = seat.player == player;
            commands.spawn((
                ChildOf(progress),
                Node {
                    width: px(if selected { 22 } else { 6 }),
                    height: px(6),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(if selected {
                    palette::CANDLE
                } else {
                    palette::LEDGE_SOFT.with_alpha(0.44)
                }),
                Pickable::IGNORE,
            ));
        }
    }
}

pub(in super::super) fn navigation(
    commands: &mut Commands,
    parent: Entity,
    fonts: &UiFonts,
    lang: Lang,
    duel: &Duel,
    player: PlayerId,
) {
    indicator(commands, parent, duel, player);
    let row = commands
        .spawn((
            ChildOf(parent),
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                column_gap: px(10),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for (action, name, icon, text) in [
        (
            Action::Previous,
            "SeatDetailsPrevious",
            glyph::ARROW_LEFT,
            Phrase::ActFocusPrevSeat,
        ),
        (
            Action::Dismiss,
            "SeatDetailsClose",
            glyph::CLOSE,
            Phrase::SheetClose,
        ),
        (
            Action::Next,
            "SeatDetailsNext",
            glyph::ARROW_RIGHT,
            Phrase::ActFocusNextSeat,
        ),
    ] {
        let close = matches!(action, Action::Dismiss);
        let words = text.text(lang);
        let mut spoken = accesskit::Node::new(accesskit::Role::Button);
        spoken.set_label(words.to_owned());
        let ink = if close {
            palette::CANDLE
        } else {
            palette::DIALOG_INK
        };
        let ground = ink.with_alpha(0.07);
        let button = commands
            .spawn((
                action,
                Name::new(name),
                ChildOf(row),
                crate::ui_button::UiButton,
                bevy::a11y::AccessibilityNode(spoken),
                crate::shellkit::pointer::Clickable,
                Node {
                    flex_grow: if close { 1. } else { 0. },
                    flex_shrink: 0.,
                    min_width: px(86),
                    min_height: px(80),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(17)),
                    column_gap: px(9),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(ground),
                BorderColor::all(ink.with_alpha(0.30)),
                Feel::tinting_to(ground, ink.with_alpha(0.15)),
                ClickPulse::subtle(
                    ink.with_alpha(0.22),
                    ink.with_alpha(0.9),
                    ink.with_alpha(0.3),
                ),
                Pickable::default(),
            ))
            .id();
        commands.spawn((
            ChildOf(button),
            Text::new(icon.to_string()),
            table_icon_tf(fonts, icon, if close { 17. } else { 20. }),
            TextColor(ink),
            Pickable::IGNORE,
        ));
        if close {
            commands.spawn((
                ChildOf(button),
                Text::new(words),
                tf_bold(fonts, 15.),
                TextColor(ink),
                Pickable::IGNORE,
            ));
        }
    }
}
