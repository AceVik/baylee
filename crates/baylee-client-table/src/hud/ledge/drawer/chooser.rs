//! The drawer's indexed rows.
#[allow(clippy::wildcard_imports)] // the drawer's vocabulary
use super::*;

/// The indexed chooser: a colour, a seat, a card, a way to cast.
///
/// Its own row and not one of the shelf's answers, because these are neither
/// "OK" nor things to do while holding priority — they are *the* answer, and
/// picking one sends it. Until this existed a tapped dual land drew "Choose a
/// colour" with nothing under it and the game stopped there.
#[allow(clippy::too_many_lines)] // the indexed chooser's complete row composition
pub(super) fn chooser(
    commands: &mut Commands,
    fonts: &UiFonts,
    rows: &[crate::choices::ChoiceOption],
    picked: Option<usize>,
    previews: &[(usize, ObjectId)],
    (decision_id, phone): (Option<baylee_client_core::interaction::DecisionId>, bool),
) -> Entity {
    let row = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                column_gap: px(baylee_client_core::ledge::BUTTON_GAP),
                row_gap: px(ROW_GAP),
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                // The panel's whole width, not only at most: without a width
                // of its own the wrap was measured as one line and the panel
                // sized to that, and the lines past it hung out of the
                // panel's foot over the shelf's answers
                // (`a_chooser_that_wraps_stays_inside_its_panel`).
                width: percent(100),
                max_width: percent(100),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for option in rows {
        if let Some(heading) = &option.heading {
            let caption = commands
                .spawn((
                    Node {
                        width: percent(100),
                        min_height: px(22),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        column_gap: px(6),
                        padding: UiRect::horizontal(px(6)),
                        border: UiRect::bottom(px(1)),
                        ..default()
                    },
                    BorderColor::all(palette::DIALOG_LINE),
                    Pickable::IGNORE,
                ))
                .id();
            let icon = commands
                .spawn((
                    Text::new(heading.icon.to_string()),
                    icon_tf(fonts, 12.0),
                    TextColor(palette::CANDLE),
                    Pickable::IGNORE,
                ))
                .id();
            let label = commands
                .spawn((
                    Text::new(heading.label.clone()),
                    tf_bold(fonts, HINT_PT),
                    TextColor(palette::DOCK_INK),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(caption).add_children(&[icon, label]);
            commands.entity(row).add_child(caption);
        }
        let on = option.chosen || picked == Some(option.index);
        let (fill, edge, ink) = PANEL_KEY;
        // Taken, rather than louder: a picked row is still one answer among
        // several, so it is washed with the candle instead of being drawn as
        // one. `Weight::Candle` here would put two default answers on one
        // piece of furniture — the row and the shelf's own OK.
        let fill = if on {
            palette::CANDLE.with_alpha(PICKED_WASH)
        } else if option.assigned {
            palette::CANDLE.with_alpha(PICKED_WASH * 0.75)
        } else {
            fill
        };
        let edge = if on {
            palette::CANDLE
        } else if option.assigned {
            palette::CANDLE.with_alpha(0.65)
        } else {
            edge
        };
        let button = commands
            .spawn((
                ChoiceButton {
                    decision_id,
                    index: option.index,
                },
                Node {
                    padding: UiRect::axes(px(BUTTON_PAD_X), px(5)),
                    // A finger's 44 px on a phone.
                    min_height: if phone { px(44) } else { Val::Auto },
                    border: UiRect::all(px(1)),
                    border_radius: btn_radius(),
                    column_gap: px(ROW_INNER_GAP),
                    align_items: AlignItems::Center,
                    // An answer stays on its own panel. The cap is the
                    // drawer's content box and the floor is zero, and both are
                    // needed: without the floor a flex item's automatic
                    // minimum size is its content, so it refuses to shrink and
                    // the cap only moves the overflow; without the cap nothing
                    // bounds a row whose parent is itself sized to fit.
                    //
                    // `Wrap` is about the row's own parts and not about the
                    // sentence: an answer carrying cost marks as well as words
                    // drops the marks onto a second line instead of squeezing
                    // the words into a column beside them. Nothing in the pool
                    // prints both today, so it says what happens when one does.
                    max_width: percent(100),
                    min_width: px(0),
                    flex_wrap: FlexWrap::Wrap,
                    ..default()
                },
                BackgroundColor(fill),
                BorderColor::all(edge),
                Feel::new(fill),
            ))
            .id();
        // A row naming a card opens its preview on hover, as a card named in
        // the log does.
        if option.card.is_some() {
            commands.entity(button).insert(crate::hud::LogLink {
                card: option.card,
                token: None,
            });
        }
        if let Some((_, object)) = previews.iter().find(|(index, _)| *index == option.index) {
            commands
                .entity(button)
                .insert(ChoicePreview { object: *object });
        }
        if let Some(mark) = &option.glyph {
            let icon = commands
                .spawn((
                    Text::new(mark.glyph.to_string()),
                    icon_tf(fonts, 12.0),
                    TextColor(palette::CANDLE),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(button).add_child(icon);
            if mark.caption.is_some() {
                commands
                    .entity(button)
                    .insert(baylee_client_kit::hint::HoverHint(option.label.clone()));
            }
        }
        if option.assigned {
            let check = commands
                .spawn((
                    Text::new(glyph::CHECK.to_string()),
                    icon_tf(fonts, 11.0),
                    TextColor(palette::CANDLE),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(button).add_child(check);
        }
        if let Some(pip) = option.pip {
            let mark = crate::manaui::spawn_pip(commands, fonts, pip, PIP_PT);
            commands.entity(button).add_child(mark);
        }
        let label = option
            .glyph
            .as_ref()
            .and_then(|mark| mark.caption.as_deref())
            .unwrap_or(&option.label);
        if !label.is_empty() {
            // Rich, not plain: a label carries printed symbols in braces and
            // drawing them as letters is what made "Tap for WUBRG" a sentence
            // nobody could read.
            let text = crate::manaui::spawn_rich(commands, fonts, label, LABEL_PT, ink);
            commands.entity(button).add_child(text);
        }
        if let Some(cost) = option.cost {
            for pip in baylee_client_core::manapip::cost(&cost) {
                let mark = crate::manaui::spawn_pip(commands, fonts, pip, COST_PT);
                commands.entity(button).add_child(mark);
            }
        }
        commands.entity(row).add_child(button);
    }
    row
}
