//! Shared measurements for the bell, contacts and passing notices.
use super::NoticePress;
use crate::hud::{UiFonts, icon_tf, tf_bold};
use crate::shellkit::{controls::Kit, tokens};
use crate::ui_button::UiButton;
use bevy::prelude::*;

/// A straight inlay inside the rounded surface. A coloured border would
/// also paint both corners.
pub(crate) fn edge(commands: &mut Commands, kit: Kit, root: Entity, ink: Color) {
    let edge = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::ZERO,
                top: kit.m.px(9.),
                bottom: kit.m.px(9.),
                width: kit.m.px(3.),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(ink),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(root).add_child(edge);
}

pub(crate) fn count_label(n: u32) -> String {
    if n > 99 { "99+".into() } else { n.to_string() }
}

pub(crate) fn count(
    commands: &mut Commands,
    fonts: &UiFonts,
    scale: f32,
    n: u32,
) -> (Entity, Entity) {
    let text = commands
        .spawn((
            Text::new(count_label(n)),
            tf_bold(fonts, 10.5 * scale),
            TextLayout::no_wrap(),
            TextColor(tokens::OPAQUE),
            Pickable::IGNORE,
        ))
        .id();
    let pill = commands
        .spawn((
            Node {
                width: px(28. * scale),
                height: px(19. * scale),
                flex_shrink: 0.,
                border_radius: BorderRadius::MAX,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(tokens::GOLD),
            Pickable::IGNORE,
        ))
        .add_child(text)
        .id();
    (pill, text)
}

pub(crate) fn icon(
    commands: &mut Commands,
    kit: Kit,
    mark: char,
    ink: Color,
    tip: &str,
    press: NoticePress,
) -> Entity {
    let side = kit.m.px(if kit.m.touch() { 40. } else { 32. });
    let rest = if matches!(press, NoticePress::Decide(..)) {
        ink.with_alpha(0.115)
    } else {
        Color::NONE
    };
    commands
        .spawn((
            UiButton,
            press,
            crate::social::hint_bundle(tip),
            Node {
                width: side,
                height: side,
                flex_shrink: 0.,
                border_radius: BorderRadius::all(kit.m.px(8.)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(rest),
            crate::ambience::Feel::tinting_to(rest, tokens::HOVER),
            children![(
                Text::new(mark.to_string()),
                icon_tf(kit.fonts, kit.m.scaled(14.)),
                TextColor(ink),
                Pickable::IGNORE,
            )],
        ))
        .id()
}
