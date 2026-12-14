//! The drawer's indexed rows.
#[allow(clippy::wildcard_imports)] // the drawer's vocabulary
use super::*;
use baylee_client_core::interaction::piles::TOGGLE;

fn spoken(option: &crate::choices::ChoiceOption) -> bevy::a11y::AccessibilityNode {
    let mut node = accesskit::Node::new(accesskit::Role::Button);
    if let Some(picture) = &option.picture
        && picture.copies > 1
    {
        node.set_label(format!("{} ×{}", option.label, picture.copies));
    } else {
        node.set_label(option.label.clone());
    }
    bevy::a11y::AccessibilityNode(node)
}

/// Restore the unfiltered list of individual members on demand.
pub(super) fn detail_switch(
    rows: &mut Vec<crate::choices::ChoiceOption>,
    lang: Lang,
    visible: bool,
    detailed: bool,
) {
    if visible {
        let (words, icon) = if detailed {
            (Phrase::BuildCollapseAll, glyph::LIBRARY)
        } else {
            (Phrase::BuildExpandAll, glyph::EXPAND)
        };
        rows.push(
            crate::choices::ChoiceOption::text(TOGGLE, words.text(lang).into())
                .marked(icon, None)
                .chosen(detailed),
        );
    }
}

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
    faces: &[SelectedTarget],
    (decision_id, controls): (
        Option<baylee_client_core::interaction::DecisionId>,
        Controls,
    ),
) -> Entity {
    let row = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                column_gap: px(baylee_client_core::ledge::BUTTON_GAP),
                row_gap: px(if controls.roomy() { 4. } else { ROW_GAP }),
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
    let detailed = rows.iter().any(|r| r.index == TOGGLE && r.chosen);
    let mut grid = None;
    for option in rows {
        if let Some(heading) = &option.heading {
            grid = None;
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
                    icon_tf(fonts, controls.size(12.0)),
                    TextColor(palette::CANDLE),
                    Pickable::IGNORE,
                ))
                .id();
            let label = commands
                .spawn((
                    Text::new(heading.label.clone()),
                    tf_bold(fonts, controls.size(HINT_PT)),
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
        let action = ChoiceButton {
            decision_id,
            index: option.index,
        };
        if let Some(spec) = &option.picture
            && let Some(face) = faces.iter().find(|f| f.object == spec.object)
        {
            let mark = if on || option.assigned {
                glyph::CHECK
            } else {
                option
                    .glyph
                    .as_ref()
                    .map_or(glyph::BULLSEYE, |mark| mark.glyph)
            };
            let button = cards::tile(
                commands,
                fonts,
                face,
                &spec.detail,
                (mark, detailed.then_some(option.index + 1)),
                (fill, edge),
                controls,
            );
            commands.entity(button).insert((
                action,
                crate::ui_button::UiButton,
                Feel::new(fill),
                spoken(option),
            ));
            // Full-width card runs keep the controls centred on a separate
            // line. Adding a pile never pushes just one action to a new line.
            let cards = *grid.get_or_insert_with(|| {
                let area = commands
                    .spawn((
                        Node {
                            width: percent(100),
                            flex_wrap: FlexWrap::Wrap,
                            row_gap: px(ROW_GAP),
                            column_gap: px(baylee_client_core::ledge::BUTTON_GAP),
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .id();
                commands.entity(row).add_child(area);
                area
            });
            commands.entity(cards).add_child(button);
            continue;
        }
        grid = None;
        let bulk = option.glyph.as_ref().is_some_and(|g| {
            g.caption.is_some() && matches!(g.glyph, glyph::SEND | glyph::ARROW_LEFT)
        });
        let button = commands
            .spawn((
                action,
                crate::ui_button::UiButton,
                Pickable::default(),
                Node {
                    padding: UiRect::axes(px(BUTTON_PAD_X), px(5)),
                    min_height: if controls.hit > 0. {
                        px(controls.hit)
                    } else if bulk {
                        px(35)
                    } else {
                        Val::Auto
                    },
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
                    min_width: px(controls.hit),
                    justify_content: JustifyContent::Center,
                    flex_wrap: FlexWrap::Wrap,
                    ..default()
                },
                BackgroundColor(fill),
                BorderColor::all(if bulk {
                    palette::CANDLE.with_alpha(0.65)
                } else {
                    edge
                }),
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
                    icon_tf(fonts, controls.size(if bulk { 16.0 } else { 12.0 })),
                    TextColor(palette::CANDLE),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(button).add_child(icon);
            if mark.caption.is_some() {
                commands
                    .entity(button)
                    .insert((crate::hud::Hint(option.label.clone()), spoken(option)));
            }
        }
        if option.assigned {
            let check = commands
                .spawn((
                    Text::new(glyph::CHECK.to_string()),
                    icon_tf(fonts, controls.size(11.0)),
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
            let text =
                crate::manaui::spawn_rich(commands, fonts, label, controls.size(LABEL_PT), ink);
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
