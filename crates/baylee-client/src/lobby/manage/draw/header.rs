//! One fixed line on a phone. Filters and orders scroll with the page.

use super::{Slot, search};
use crate::hud::glyph;
use crate::lobby::manage::{Action, blocks, stops};
use crate::shellkit::controls::{self, Kit, Live, Weight};
use crate::shellkit::px_fixed;
use baylee_client_core::i18n::Phrase;
use baylee_client_core::manage::desk::sheet::Control;
use baylee_client_core::manage::desk::{Act, Sheet};
use baylee_client_kit::elide::ElideText;
use baylee_client_kit::fonts::tf_bold;
use bevy::prelude::*;

pub(super) fn bar(commands: &mut Commands, kit: Kit, name: &str, time: Entity) -> (Entity, Entity) {
    let inside = commands
        .spawn((
            Slot::Header,
            Node {
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                min_width: px_fixed(0.0),
                align_items: AlignItems::Center,
                column_gap: px_fixed(kit.m.gap),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let context = commands
        .spawn((
            Node {
                max_width: percent(24),
                align_items: AlignItems::FlexEnd,
                flex_direction: FlexDirection::Column,
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_child((
            Text::new(name),
            ElideText::new(name),
            tf_bold(kit.fonts, kit.m.small),
            TextLayout::no_wrap(),
            TextColor(kit.look().accent),
            Pickable::IGNORE,
        ))
        .add_child(time)
        .id();
    let bar = commands
        .spawn((
            Node {
                width: percent(100),
                height: px_fixed(kit.m.hit + 1.0),
                padding: UiRect::right(px_fixed(kit.m.pad)),
                align_items: AlignItems::Center,
                column_gap: px_fixed(kit.m.pad),
                border: UiRect::bottom(px_fixed(1.0)),
                flex_shrink: 0.0,
                ..default()
            },
            BorderColor::all(kit.look().border),
            BackgroundColor(kit.look().control.with_alpha(0.5)),
            Pickable::IGNORE,
        ))
        .add_children(&[inside, context])
        .id();
    (bar, inside)
}

fn button(
    commands: &mut Commands,
    kit: Kit,
    sign: char,
    tip: Phrase,
    action: Action,
    id: &'static str,
) -> Entity {
    let button = controls::button_compact_squared(
        commands,
        kit,
        Some(sign),
        "",
        Weight::Ghost,
        Live::Yes,
        (action, stops::on_page(id), controls::FocusTooltip),
    );
    controls::attach_tooltip(commands, button, kit, tip.text(kit.lang()));
    button
}

pub(super) fn refresh(commands: &mut Commands, kit: Kit) -> Entity {
    button(
        commands,
        kit,
        glyph::REFRESH,
        Phrase::ShellKeyRefresh,
        Action::Refresh,
        "refresh",
    )
}

pub(super) fn fill(commands: &mut Commands, at: Entity, kit: Kit, sheet: &Sheet, find: &str) {
    let back = sheet
        .controls
        .iter()
        .any(|c| matches!(c, Control::Press { act: Act::Back, .. }));
    let what = if back {
        Action::Do(Act::Back)
    } else {
        Action::Close
    };
    let back = button(
        commands,
        kit,
        glyph::ARROW_LEFT,
        Phrase::LibraryBack,
        what,
        "close",
    );
    let text = sheet.section.name(kit.lang());
    let title = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                min_width: px_fixed(0.0),
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_child((
            Text::new(text),
            tf_bold(kit.fonts, kit.m.head),
            TextColor(kit.look().ink),
            TextLayout::no_wrap(),
            ElideText::new(text),
            Pickable::IGNORE,
        ))
        .id();
    let refresh = refresh(commands, kit);
    commands.entity(at).add_children(&[back, title, refresh]);
    for control in &sheet.controls {
        if let Control::Find(hint) = control {
            let field = search(commands, kit, find, hint);
            commands.entity(at).add_child(field);
        }
    }
}

pub(super) fn tools(
    commands: &mut Commands,
    at: Entity,
    kit: Kit,
    width: f32,
    controls: &[Control],
) {
    let mut display = Display::None;
    for (n, control) in controls.iter().enumerate() {
        if matches!(
            control,
            Control::Find(_) | Control::Press { act: Act::Back, .. }
        ) {
            continue;
        }
        let (drawn, _) = blocks::control(commands, kit, width, control, stops::tool(n), 0);
        commands.entity(at).add_child(drawn);
        display = Display::Flex;
    }
    commands
        .entity(at)
        .entry::<Node>()
        .and_modify(move |mut node| node.display = display);
}
