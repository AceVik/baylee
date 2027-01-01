//! The composer: who a line goes to, the field and its placeholder.

#[allow(clippy::wildcard_imports)] // the window's own vocabulary
use super::*;

mod draft;
mod mounted;
mod sharing;
pub(super) use mounted::Mounted;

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
        // A group past the ninth has no number: the tab names it.
        Target::Group(GroupRef::Current) | Target::Sticky => {
            let view = machine.panel().1.map(ChatView::of);
            let (name, ink) = view.map_or_else(
                || ("…".to_owned(), inks.soft),
                |view| (view_name(machine, &view, lang), rows::GROUP_INK),
            );
            (name, ink, inks)
        }
        Target::Unaddressed(tab) => (tab_name(*tab, lang).to_owned(), inks.soft, inks),
    }
}

/// Both lower rows share this height. The top rule adds one more unit.
pub(super) fn row_height() -> Val {
    zpx(super::super::zoom::by_layout(43., [55., 45., 37.]))
}

/// Mount the chrome only when a new conversation, locale or access mode requires it.
#[allow(clippy::too_many_lines)]
fn mount(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    machine: &Social,
    frame: Frame,
) -> (Entity, Option<mounted::Editor>) {
    let inks = frame.inks();
    let c = machine.composer();
    let (chip_text, chip_ink, _) = target_label(machine, c.target(), lang);
    // On a phone the line is a text field's height, and what stands in it
    // lies inside its border.
    let phone = super::super::zoom::a_sheet();
    let control = super::super::zoom::by_layout(40., [40., 34., 29.]);
    // Keep a single line easy to tap inside the phone's 40-unit frame.
    let field_padding = super::super::zoom::by_layout(8., [4., 3., 2.]);
    let chip = commands
        .spawn((
            UiButton,
            ChatPress::Chip,
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                max_width: Val::Percent(38.0),
                min_width: zpx(0.0),
                overflow: Overflow::clip(),
                column_gap: zpx(4.0),
                padding: UiRect::axes(zpx(7.0), zpx(2.0)),
                height: zpx(control - 8.),
                margin: UiRect::horizontal(zpx(4.)),
                border_radius: BorderRadius::all(Val::Px(crate::shellkit::tokens::RADIUS_CONTROL)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(chip_ink.with_alpha(0.14)),
            Feel::new(chip_ink.with_alpha(0.14)),
            super::super::hint_bundle(chip_text.clone()),
            children![
                (
                    Text::new(chip_text),
                    tf_bold(fonts, z(11.5)),
                    TextLayout::no_wrap(),
                    Node {
                        min_width: zpx(0.0),
                        overflow: Overflow::clip(),
                        ..default()
                    },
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
                margin: UiRect::right(zpx(4.)),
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
            column_gap: zpx(8.),
            padding: UiRect::horizontal(zpx(if phone { 4. } else { 8. })),
            min_height: row_height(),
            ..default()
        },))
        .id();
    let frame = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                min_width: zpx(0.0),
                min_height: zpx(control),
                max_height: zpx(inks.pt * crate::hud::UI_SCALE * 6. + 12.),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                // The plus and the words share one gap, the plus's own.
                column_gap: px(0),
                padding: UiRect::ZERO,
                border: UiRect::all(zpx(1.0)),
                border_radius: BorderRadius::all(Val::Px(crate::shellkit::tokens::RADIUS_CONTROL)),
                overflow: Overflow::clip(),
                ..default()
            },
            // Opaque: what is typed is read on the field alone. At half
            // strength the lobby's version chip, which the docked window
            // stands over, was read through it under the caret.
            BackgroundColor(inks.field),
            BorderColor::all(inks.line),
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
        return (row, None);
    }
    let field = commands
        .spawn((
            UiButton,
            ChatPress::Field,
            crate::shellkit::pointer::Writable,
            ComposerTextBox,
            bevy::ui::RelativeCursorPosition::default(),
            Text::default(),
            tf(fonts, z(inks.pt)),
            TextColor(inks.ink),
            Node {
                flex_grow: 1.0,
                min_width: zpx(0.0),
                padding: UiRect::axes(zpx(2.), zpx(field_padding)),
                width: percent(100),
                flex_shrink: 0.,
                ..default()
            },
        ))
        .id();
    let icon = commands
        .spawn((
            Text::new(glyph::SEND.to_string()),
            icon_tf(fonts, z(12.0)),
            Pickable::IGNORE,
        ))
        .id();
    let send = commands
        .spawn((
            UiButton,
            Node {
                width: zpx(control),
                height: zpx(control),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(Val::Px(crate::shellkit::tokens::RADIUS_CONTROL)),
                flex_shrink: 0.0,
                ..default()
            },
        ))
        .add_child(icon)
        .id();
    let viewport = commands
        .spawn((
            Node {
                flex_grow: 1.,
                min_width: px(0),
                max_height: zpx(inks.pt * crate::hud::UI_SCALE * 6. + 2. * field_padding),
                overflow: Overflow {
                    x: OverflowAxis::Clip,
                    y: OverflowAxis::Scroll,
                },
                flex_direction: FlexDirection::Column,
                ..default()
            },
            ScrollPosition::default(),
        ))
        .add_child(field)
        .id();
    if !machine.me().guest {
        let add = commands
            .spawn((
                UiButton,
                ChatPress::Share,
                Node {
                    // The sign stands as far from the words as from the rim.
                    width: zpx(if phone { control } else { control * 0.75 }),
                    height: zpx(control),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border_radius: BorderRadius::all(zpx(7.)),
                    flex_shrink: 0.,
                    ..default()
                },
                BackgroundColor(Color::NONE),
                Feel::tinting_to(Color::NONE, inks.accent.with_alpha(0.13)),
                super::super::hint_bundle(ChatPhrase::ShareInChat.text(lang)),
                children![(
                    Text::new(glyph::PLUS.to_string()),
                    icon_tf(fonts, z(12.)),
                    TextColor(inks.soft),
                    Pickable::IGNORE
                )],
            ))
            .id();
        commands.entity(frame).add_child(add);
    }
    commands
        .entity(frame)
        .add_children(&[chip, sep, viewport, send]);
    commands.entity(row).add_child(frame);
    (
        row,
        Some(mounted::Editor::new(frame, field, send, icon, chip, sep)),
    )
}

fn suggestions(
    commands: &mut Commands,
    fonts: &UiFonts,
    suggest: &[&str],
    highlight: usize,
    inks: Inks,
) -> Entity {
    let pop = commands
        .spawn((
            ChatSurface,
            crate::hud::Scrolls,
            ScrollPosition::default(),
            Pickable::default(),
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Percent(100.0),
                max_height: Val::Vh(44.),
                overflow: Overflow::scroll_y(),
                left: zpx(10.0),
                width: zpx(320.0),
                max_width: Val::Percent(93.0),
                flex_direction: FlexDirection::Column,
                // A menu of the kit's: its radius, ground and rim.
                padding: UiRect::all(zpx(6.0)),
                border: UiRect::all(zpx(1.0)),
                border_radius: BorderRadius::all(Val::Px(crate::shellkit::tokens::RADIUS_PANEL)),
                ..default()
            },
            BackgroundColor(inks.ground.with_alpha(1.0)),
            crate::shellkit::glass::ground_of(
                inks.hour.look(),
                crate::shellkit::glass::Density::Solid,
            ),
            crate::shellkit::glass::rim_of(inks.hour.look()),
            crate::shellkit::surfaces::elevation_popover(),
            stacked(30),
        ))
        .id();
    for (i, label) in suggest.iter().take(6).enumerate() {
        let lit = i == highlight;
        let row = commands
            .spawn((
                UiButton,
                ChatPress::Suggestion((*label).to_owned()),
                Node {
                    height: zpx(40.),
                    flex_shrink: 0.,
                    overflow: Overflow::clip(),
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(zpx(8.0), zpx(3.0)),
                    border_radius: BorderRadius::all(Val::Px(
                        crate::shellkit::tokens::RADIUS_CONTROL,
                    )),
                    ..default()
                },
                BackgroundColor(if lit { inks.lit } else { Color::NONE }),
                children![(
                    Text::new(*label),
                    TextLayout::no_wrap(),
                    tf(fonts, z(12.0)),
                    TextColor(if lit { inks.ink } else { inks.soft }),
                    Pickable::IGNORE,
                )],
            ))
            .id();
        commands.entity(pop).add_child(row);
    }
    pop
}

/// The box's placeholder (§8).
fn placeholder(machine: &Social, target: &Target, lang: Lang) -> String {
    let write = match target {
        Target::Whisper(handle) => ChatPhrase::WriteWhisper.fill(lang, &[handle]),
        // Long enough by itself, and a line has to have somewhere to go
        // before a card or a person can stand in it.
        Target::Unaddressed(_) => return ChatPhrase::WriteInATab.text(lang).to_string(),
        Target::Sticky if machine.panel().1.is_none() => {
            ChatPhrase::TypeWhisper.text(lang).to_string()
        }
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

#[derive(Component)]
pub(super) struct CaretSection(Option<u32>);

/// Only a changed layout or a new caret can change the visible five lines.
#[allow(clippy::type_complexity)]
pub(super) fn reveal_caret(
    fields: Query<
        (&CaretSection, &bevy::text::TextLayoutInfo, &ChildOf),
        Or<(Changed<CaretSection>, Changed<bevy::text::TextLayoutInfo>)>,
    >,
    mut frames: Query<(&ComputedNode, &mut ScrollPosition)>,
) {
    for (caret, layout, parent) in &fields {
        let Ok((area, mut scroll)) = frames.get_mut(parent.parent()) else {
            continue;
        };
        let scale = area.inverse_scale_factor();
        let height = area.size().y;
        let end = (area.content_size().y - height).max(0.);
        let y = if let Some(glyph) = layout
            .glyphs
            .iter()
            .find(|g| Some(g.section_index) == caret.0)
        {
            let margin = (height * 0.5).min(16. / scale);
            (scroll.y / scale).clamp(
                glyph.position.y + margin - height,
                glyph.position.y - margin,
            )
        } else {
            scroll.y / scale
        };
        let next = y.clamp(0., end) * scale;
        if (next - scroll.y).abs() > 0.01 {
            scroll.y = next;
        }
    }
}

/// Places the caret or extends the selection when clicking and dragging inside the composer box.
#[allow(clippy::type_complexity)]
pub(super) fn composer_cursor_drag(
    buttons: Option<Res<ButtonInput<MouseButton>>>,
    mut host: ResMut<SocialHost>,
    mut ui: ResMut<ChatUi>,
    boxes: Query<
        (
            &bevy::ui::RelativeCursorPosition,
            &ComputedNode,
            &bevy::text::ComputedTextBlock,
        ),
        With<ComposerTextBox>,
    >,
    mut anchor: Local<Option<usize>>,
) {
    let Some(buttons) = buttons else {
        return;
    };
    if !buttons.pressed(MouseButton::Left) {
        *anchor = None;
        return;
    }
    let Ok((rel, computed, block)) = boxes.single() else {
        *anchor = None;
        return;
    };
    let Some(machine) = host.machine.as_mut() else {
        return;
    };
    let point = Vec2::new(across(rel), rel.normalized.map_or(0., |p| p.y + 0.5)) * computed.size()
        - computed.padding().min_inset;
    let at = crate::shellkit::entry::byte_at(block, point);
    let buffer = machine.composer().buffer();
    let caret = ui.typing && ui.field == Field::Composer && buffer.selection().is_none();
    // The painted vertical stroke is a separate one-byte span.
    let index = at.saturating_sub(usize::from(caret && at > buffer.cursor()));
    let byte = machine.composer().text().floor_char_boundary(index);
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
