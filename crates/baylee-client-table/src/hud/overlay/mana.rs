//! Source options left after a proposed payment. The preview stays inert.
use crate::{
    hud::{UiFonts, palette, tf, tf_bold},
    mana_ai::Preview,
};
use baylee_client_core::{Lang, i18n::Phrase, manapip};
use baylee_view::PlayerView;
use bevy::prelude::*;

pub(super) const HEIGHT: f32 = 52.0;

pub(super) fn spawn(
    commands: &mut Commands,
    fonts: &UiFonts,
    preview: &Preview,
    view: &PlayerView,
    lang: Lang,
    width: f32,
) -> Entity {
    let frame = commands
        .spawn((
            Node {
                width: px(width),
                height: px(HEIGHT),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: px(3),
                overflow: Overflow::clip(),
                border_radius: BorderRadius::all(px(7)),
                border: UiRect::top(px(1)),
                ..default()
            },
            BorderColor::all(palette::DOCK_EDGE),
            BackgroundColor(palette::DOCK_GROUND),
            Pickable::IGNORE,
        ))
        .id();
    let row = commands
        .spawn((
            Node {
                column_gap: px(5),
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let size = (width / 16.0).clamp(10.0, 16.0);
    if let Some(tap) = manapip::symbol("T") {
        let icon = crate::manaui::spawn_pip(commands, fonts, tap, size);
        commands.entity(row).add_child(icon);
    }
    let count = commands
        .spawn((
            Text::new(format!(
                "{}    →    {} {}",
                preview.plan.taps(),
                preview.free,
                Phrase::ManaLeftSources.text(lang)
            )),
            tf_bold(fonts, size * 0.88),
            TextColor(palette::DOCK_INK),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(row).add_child(count);
    for color in preview.options() {
        let pip = crate::manaui::spawn_pip(commands, fonts, manapip::of_mana(color), size);
        commands.entity(row).add_child(pip);
    }
    let hand = baylee_client_core::decision::hand(view);
    let next = preview
        .follow
        .iter()
        .filter_map(|id| hand.iter().find(|h| h.id == *id))
        .map(|h| h.name.as_str())
        .collect::<Vec<_>>();
    let hint = if next.is_empty() {
        Phrase::ManaUnusedHint.text(lang).to_owned()
    } else {
        format!(
            "{} · {}",
            Phrase::ManaPossibleFollow.text(lang),
            next.join(" · ")
        )
    };
    let label = commands
        .spawn((
            Text::new(hint),
            tf(fonts, 13.0),
            TextColor(palette::ACCENT),
            TextLayout::no_wrap(),
            Node {
                max_width: px(width - 12.0),
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(frame).add_children(&[row, label]);
    frame
}
