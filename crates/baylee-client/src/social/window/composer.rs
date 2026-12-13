//! The composer: who a line goes to, the field and its placeholder.

#[allow(clippy::wildcard_imports)] // the window's own vocabulary
use super::*;

mod draft;

/// What the chip says for a target.
pub(crate) fn target_label(machine: &Social, target: &Target, lang: Lang) -> (String, Color, Inks) {
    let inks = TABLE_INKS;
    match target {
        Target::Global => (
            ChatPhrase::TabGlobal.text(lang).to_string(),
            rows::GLOBAL_INK,
            inks,
        ),
        Target::Table => (ChatPhrase::TabTable.text(lang).to_string(), inks.ink, inks),
        Target::Team => (
            ChatPhrase::TabTeam.text(lang).to_string(),
            rows::TEAM_INK,
            inks,
        ),
        Target::Whisper(handle) => (
            ChatPhrase::ToTarget.fill(lang, &[handle]),
            rows::WHISPER_INK,
            inks,
        ),
        Target::Group(GroupRef::Number(n)) => {
            let name = machine
                .contacts()
                .groups
                .get(usize::from(*n).saturating_sub(1))
                .map_or_else(|| format!("/{n}"), |g| g.name.clone());
            (name, rows::GROUP_INK, inks)
        }
        Target::Group(GroupRef::Current) => (
            ChatPhrase::TabGroup.text(lang).to_string(),
            rows::GROUP_INK,
            inks,
        ),
        Target::Sticky => ("…".to_string(), inks.soft, inks),
    }
}

/// The composer: the chip, the box, the hint and send; the suggestions
/// stand above it.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // one part, top to bottom
pub(super) fn composer_parts(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    machine: &Social,
    ui: &ChatUi,
    suggest: &[String],
    highlight: usize,
    frame: Frame,
) -> Vec<Entity> {
    let inks = frame.inks();
    let c = machine.composer();
    let focused = ui.typing && ui.field == Field::Composer;
    let (chip_text, chip_ink, _) = target_label(machine, c.target(), lang);
    let chip = commands
        .spawn((
            UiButton,
            ChatPress::Chip,
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                align_self: AlignSelf::FlexEnd,
                margin: UiRect::bottom(zpx(1.0)),
                column_gap: zpx(4.0),
                padding: UiRect::axes(zpx(7.0), zpx(2.0)),
                height: zpx(22.0),
                border_radius: BorderRadius::all(Val::Px(crate::shellkit::tokens::RADIUS_CONTROL)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(chip_ink.with_alpha(0.14)),
            Feel::new(chip_ink.with_alpha(0.14)),
            children![
                (
                    Text::new(chip_text),
                    tf_bold(fonts, z(11.0)),
                    TextColor(chip_ink),
                    Pickable::IGNORE,
                ),
                (
                    Text::new(glyph::CHEVRON_DOWN.to_string()),
                    icon_tf(fonts, z(7.0)),
                    TextColor(chip_ink.with_alpha(0.85)),
                    Pickable::IGNORE,
                ),
            ],
        ))
        .id();
    let sep = commands
        .spawn((
            Node {
                width: zpx(1.0),
                height: zpx(14.0),
                align_self: AlignSelf::Center,
                margin: UiRect::ZERO,
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(inks.line),
            Pickable::IGNORE,
        ))
        .id();
    let row = commands
        .spawn((Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: zpx(6.0),
            padding: UiRect::axes(zpx(8.0), zpx(5.0)),
            min_height: zpx(38.0),
            ..default()
        },))
        .id();
    let frame = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                min_width: zpx(0.0),
                min_height: zpx(28.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: zpx(4.0),
                padding: UiRect::axes(zpx(4.0), zpx(2.0)),
                border: UiRect::all(zpx(1.0)),
                border_radius: BorderRadius::all(Val::Px(crate::shellkit::tokens::RADIUS_CONTROL)),
                overflow: Overflow::clip(),
                ..default()
            },
            // Opaque: what is typed is read on the field alone. At half
            // strength the lobby's version chip, which the docked window
            // stands over, was read through it under the caret.
            BackgroundColor(Color::srgb(0.015, 0.036, 0.054)),
            BorderColor::all(if focused {
                inks.accent.with_alpha(0.88)
            } else {
                rows::GLASS_RULE
            }),
            Pickable::IGNORE,
        ))
        .id();
    // A guest reads the lobby's chat and does not write in it: the box gives
    // way to the reason, and the chip still reaches a table's chat.
    if machine.me().guest && machine.target_conv(c.target()) == Some(Conv::Global) {
        let why = commands
            .spawn((
                Text::new(ChatPhrase::GuestNoLobbyChat.text(lang)),
                tf_italic(fonts, z(inks.pt)),
                TextColor(inks.soft),
                Node {
                    flex_grow: 1.0,
                    min_width: zpx(0.0),
                    padding: UiRect::new(zpx(0.0), zpx(4.0), zpx(3.0), zpx(3.0)),
                    ..default()
                },
                super::super::hint_bundle(ChatPhrase::GuestNoLobbyChat.text(lang)),
            ))
            .id();
        commands.entity(frame).add_children(&[chip, sep, why]);
        commands.entity(row).add_child(frame);
        return vec![row];
    }
    let text = c.text();
    let field = commands
        .spawn((
            UiButton,
            ChatPress::Field,
            ComposerTextBox,
            bevy::ui::RelativeCursorPosition::default(),
            Text::default(),
            tf(fonts, z(inks.pt)),
            TextColor(inks.ink),
            Node {
                flex_grow: 1.0,
                min_width: zpx(0.0),
                padding: UiRect::new(zpx(0.0), zpx(4.0), zpx(3.0), zpx(3.0)),
                ..default()
            },
        ))
        .id();
    draft::draw(commands, field, fonts, machine, lang, focused, inks);
    let count = c.chars();
    let hint_text = if count >= 900 {
        Some(format!("{count} / 1000"))
    } else {
        ui.hint.map(|(phrase, _)| phrase.text(lang).to_string())
    };
    let hint = hint_text.map(|text| {
        commands
            .spawn((
                Text::new(text),
                tf(fonts, z(10.5)),
                TextColor(if ui.hint.is_some() {
                    palette::DANGER
                } else {
                    inks.soft
                }),
                Node {
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id()
    });
    let can_send = !text.trim().is_empty();
    let send_bg = if can_send {
        inks.accent.with_alpha(0.16)
    } else {
        Color::NONE
    };
    let mut send_cmd = commands.spawn((
        Node {
            width: zpx(24.0),
            height: zpx(22.0),
            align_self: AlignSelf::FlexEnd,
            margin: UiRect::bottom(zpx(1.0)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(Val::Px(crate::shellkit::tokens::RADIUS_CONTROL)),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(send_bg),
        children![(
            Text::new(glyph::SEND.to_string()),
            icon_tf(fonts, z(10.0)),
            TextColor(if can_send {
                inks.accent
            } else {
                inks.soft.with_alpha(0.55)
            }),
            Pickable::IGNORE,
        )],
    ));
    if can_send {
        send_cmd.insert((UiButton, ChatPress::Send, Feel::new(send_bg)));
    } else {
        send_cmd.insert(super::super::hint_bundle(placeholder(
            machine,
            c.target(),
            lang,
        )));
    }
    let send = send_cmd.id();
    let light = commands
        .spawn(crate::social::glass::layer(
            crate::social::glass::Glass::Field,
            Val::Px(crate::shellkit::tokens::RADIUS_CONTROL),
        ))
        .id();
    let mut inner = vec![chip, sep, field];
    inner.extend(hint);
    inner.push(send);
    inner.push(light);
    commands.entity(frame).add_children(&inner);
    commands.entity(row).add_child(frame);
    let mut out = vec![row];
    if !suggest.is_empty() {
        let pop = commands
            .spawn((
                ChatSurface,
                Node {
                    position_type: PositionType::Absolute,
                    bottom: zpx(40.0),
                    left: zpx(60.0),
                    width: zpx(320.0),
                    flex_direction: FlexDirection::Column,
                    // A menu of the kit's: its radius, ground and rim.
                    padding: UiRect::all(zpx(6.0)),
                    border: UiRect::all(zpx(1.0)),
                    border_radius: BorderRadius::all(Val::Px(
                        crate::shellkit::tokens::RADIUS_PANEL,
                    )),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                crate::shellkit::glass::ground(crate::shellkit::glass::Density::Solid),
                crate::shellkit::glass::rim(),
                crate::shellkit::surfaces::elevation_popover(),
                stacked(30),
            ))
            .id();
        for (i, label) in suggest.iter().take(6).enumerate() {
            let lit = i == highlight;
            let row = commands
                .spawn((
                    UiButton,
                    ChatPress::Suggestion(i),
                    Node {
                        padding: UiRect::axes(zpx(8.0), zpx(3.0)),
                        border_radius: BorderRadius::all(Val::Px(
                            crate::shellkit::tokens::RADIUS_CONTROL,
                        )),
                        ..default()
                    },
                    BackgroundColor(if lit { inks.lit } else { Color::NONE }),
                    children![(
                        Text::new(format!("{}{label}", if lit { "\u{25b8} " } else { "  " })),
                        tf(fonts, z(12.0)),
                        TextColor(if lit { inks.ink } else { inks.soft }),
                        Pickable::IGNORE,
                    )],
                ))
                .id();
            commands.entity(pop).add_child(row);
        }
        out.push(pop);
    }
    out
}

/// The box's placeholder (§8).
fn placeholder(machine: &Social, target: &Target, lang: Lang) -> String {
    let write = match target {
        Target::Whisper(handle) => ChatPhrase::WriteWhisper.fill(lang, &[handle]),
        Target::Sticky => ChatPhrase::TypeWhisper.text(lang).to_string(),
        other => {
            let (name, _, _) = target_label(machine, other, lang);
            ChatPhrase::WriteTo.fill(lang, &[&name])
        }
    };
    format!("{write} · {}", ChatPhrase::ComposeHint.text(lang))
}

/// Marker on the composer's editable text node for mouse cursor placement and drag selection.
#[derive(Component)]
pub(super) struct ComposerTextBox;

/// How far across the box the pointer is, 0 at its left edge and 1 at its
/// right, clamped. Bevy's `normalized` has the node's centre at 0 and its
/// edges at ±0.5 (`ComputedNode::normalize_point`).
pub(super) fn across(rel: &bevy::ui::RelativeCursorPosition) -> f32 {
    rel.normalized.map_or(0.0, |p| (p.x + 0.5).clamp(0.0, 1.0))
}

/// Places the caret or extends the selection when clicking and dragging inside the composer box.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub(super) fn composer_cursor_drag(
    buttons: Option<Res<ButtonInput<MouseButton>>>,
    mut host: ResMut<SocialHost>,
    mut ui: ResMut<ChatUi>,
    boxes: Query<(&bevy::ui::RelativeCursorPosition, &ComputedNode), With<ComposerTextBox>>,
    mut anchor: Local<Option<usize>>,
) {
    let Some(buttons) = buttons else {
        return;
    };
    if !buttons.pressed(MouseButton::Left) {
        *anchor = None;
        return;
    }
    let Ok((rel, computed)) = boxes.single() else {
        *anchor = None;
        return;
    };
    let Some(machine) = host.machine.as_mut() else {
        return;
    };
    let width = (computed.size().x * computed.inverse_scale_factor()).max(1.0);
    let x = across(rel) * width;
    let char_w = (z(TABLE_INKS.pt) * 0.52).max(1.0);
    let char_idx = (x / char_w).round() as usize;
    let text = machine.composer().text();
    let byte = text
        .char_indices()
        .nth(char_idx)
        .map_or(text.len(), |(b, _)| b);
    if buttons.just_pressed(MouseButton::Left) && rel.cursor_over() {
        ui.typing = true;
        ui.field = Field::Composer;
        *anchor = Some(byte);
        machine.composer_mut().place(byte, None);
    } else if let Some(start) = *anchor
        && (machine.composer().buffer().cursor() != byte
            || machine.composer().buffer().selection().is_some() != (start != byte))
    {
        machine.composer_mut().place(byte, Some(start));
    }
}
