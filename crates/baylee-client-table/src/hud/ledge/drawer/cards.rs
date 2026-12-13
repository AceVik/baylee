//! Card pictures in the drawer.
#[allow(clippy::wildcard_imports)] // the drawer's vocabulary
use super::*;

/// Chosen objects stay visible even when their choice row is on another page.
#[allow(clippy::too_many_lines)] // one selected-object strip in visual order
pub(super) fn selected_targets(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    targets: &[SelectedTarget],
    pictures: &[Option<Handle<Image>>],
) -> Entity {
    let root = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(4),
                padding: UiRect::top(px(5)),
                border: UiRect::top(px(1)),
                ..default()
            },
            BorderColor::all(palette::DIALOG_LINE),
            Pickable::IGNORE,
        ))
        .id();
    let caption_text = Phrase::TargetingSelected
        .fill(lang, &[""])
        .trim_end()
        .to_string();
    let caption = sentence(commands, fonts, &caption_text, HINT_PT, palette::DOCK_INK);
    let row = commands
        .spawn((
            Node {
                max_width: percent(100),
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                column_gap: px(8),
                row_gap: px(6),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for (target, picture) in targets.iter().zip(pictures) {
        let tile = commands
            .spawn((
                ChoicePreview {
                    object: target.object,
                },
                Node {
                    width: px(72),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(3),
                    padding: UiRect::all(px(3)),
                    border: UiRect::all(px(2)),
                    border_radius: btn_radius(),
                    ..default()
                },
                BackgroundColor(palette::CANDLE.with_alpha(PICKED_WASH)),
                BorderColor::all(palette::CANDLE),
            ))
            .id();
        let slot = commands
            .spawn((
                Node {
                    width: px(46),
                    height: px(46.0 * 88.0 / 63.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(3)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(if picture.is_some() {
                    palette::DOCK_GROUND
                } else {
                    crate::face::table_color(target.colors)
                }),
                BorderColor::all(if picture.is_some() {
                    Color::NONE
                } else {
                    palette::DIALOG_LINE
                }),
                Pickable::IGNORE,
            ))
            .id();
        if let Some(image) = picture {
            let art = commands
                .spawn((
                    ImageNode::new(image.clone()),
                    Node {
                        width: percent(100),
                        height: percent(100),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(slot).add_child(art);
        } else {
            // Fallback mini card-face when a token has no printed artwork or
            // its texture is still downloading (report 01a230fd).
            let badge = if let Some((p, t)) = target.pt {
                commands
                    .spawn((
                        Text::new(format!("{p}/{t}")),
                        tf_bold(fonts, 12.0),
                        TextColor(palette::DOCK_INK),
                        Pickable::IGNORE,
                    ))
                    .id()
            } else {
                commands
                    .spawn((
                        Text::new(glyph::DIAMOND.to_string()),
                        icon_tf(fonts, 15.0),
                        TextColor(palette::CANDLE),
                        Pickable::IGNORE,
                    ))
                    .id()
            };
            commands.entity(slot).add_child(badge);
        }
        let name = commands
            .spawn((
                Text::new(target.name.clone()),
                tf_bold(fonts, 10.5),
                TextColor(palette::DOCK_INK),
                Node {
                    height: px(26),
                    overflow: Overflow::clip(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(tile).add_children(&[slot, name]);
        commands.entity(row).add_child(tile);
    }
    commands.entity(root).add_children(&[caption, row]);
    root
}
