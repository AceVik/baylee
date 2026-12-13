//! The floating mana next to a seat.
#[allow(clippy::wildcard_imports)]
use super::*;

/// The plate's third line: every seat's floating mana is public. The same
/// colour/count and restricted-mana convention the owed strip's pips use,
/// in the Mana font as everywhere a symbol is drawn.
pub(super) fn spawn_seat_pool(
    commands: &mut Commands,
    fonts: &UiFonts,
    pool: &[baylee_client_core::manapool::Floating],
) -> Entity {
    let row = commands
        .spawn((
            Node {
                height: px(LINE_3),
                margin: UiRect {
                    left: px(-40),
                    right: px(-40),
                    top: px(5),
                    ..default()
                },
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::MAX,
                column_gap: px(4),
                overflow: Overflow::clip_x(),
                ..default()
            },
            TurnedClip(Overflow::clip_x()),
            BackgroundColor(PLATE_GROUND),
            Pickable::IGNORE,
        ))
        .id();
    for mana in pool {
        let group = commands
            .spawn((
                Node {
                    flex_shrink: 0.0,
                    align_items: AlignItems::Center,
                    column_gap: px(2),
                    padding: UiRect::axes(px(1), px(0)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(3)),
                    ..default()
                },
                BorderColor::all(if mana.restricted {
                    palette::DIALOG_SOFT
                } else {
                    Color::NONE
                }),
                Pickable::IGNORE,
            ))
            .id();
        let pip = crate::manaui::spawn_pip(commands, fonts, mana.pip, 12.0);
        commands.entity(pip).insert(Pickable::IGNORE);
        let count = commands
            .spawn((
                Text::new(format!("\u{00d7}{}", mana.count)),
                tf_bold(fonts, 10.5),
                TextColor(palette::DIALOG_INK),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(group).add_children(&[pip, count]);
        commands.entity(row).add_child(group);
    }
    row
}
