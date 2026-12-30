//! Parts that are told line by line, a rule between two: what wants somebody,
//! and what happened.

use super::blocks::{Room, card, control, heading, note};
use super::draw::{figures, ink, wide};
use super::{Action, stops};
use crate::hud::tf;
use crate::shellkit::controls::Kit;
use crate::shellkit::px_fixed;
use baylee_client_core::manage::desk::sheet::{Moment, Timeline, Tone, Want};
use baylee_client_kit::fonts::{icon_tf, tf_bold};
use bevy::prelude::*;

/// A line across a plate, at least `height` high, with a rule under it where it
/// is not the `last`.
pub(super) fn ruled(commands: &mut Commands, kit: Kit, height: f32, last: bool) -> Entity {
    commands
        .spawn((
            Node {
                width: percent(100),
                min_height: px_fixed(height),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(12.0),
                border: UiRect::bottom(px_fixed(if last { 0.0 } else { 1.0 })),
                ..default()
            },
            BorderColor::all(kit.look().border.with_alpha(0.18)),
            Pickable::IGNORE,
        ))
        .id()
}

/// How high a line is that may hold a press.
fn height(kit: Kit) -> f32 {
    if kit.m.touch() {
        kit.m.hit
    } else {
        kit.m.scaled(38.0)
    }
}

/// A plate whose lines follow each other without a gap.
fn plate(commands: &mut Commands, kit: Kit) -> Entity {
    let plate = card(commands, kit);
    commands
        .entity(plate)
        .entry::<Node>()
        .and_modify(|mut node| node.row_gap = px_fixed(0.0));
    plate
}

/// What wants somebody: what it is at the left, the press that helps at the
/// right.
pub(super) fn wanting(
    commands: &mut Commands,
    room: Room,
    wants: &[Want],
    names: stops::Names,
) -> Entity {
    let kit = room.kit;
    let plate = plate(commands, kit);
    let mut item = 0;
    for (n, want) in wants.iter().enumerate() {
        let text = match &want.since {
            Some(since) => format!("{} · {since}", want.text),
            None => want.text.clone(),
        };
        let line = ruled(commands, kit, height(kit), n + 1 == wants.len());
        let words = note(commands, kit, &text, want.tone);
        // It leaves the press its room.
        commands
            .entity(words)
            .entry::<Node>()
            .and_modify(|mut node| {
                node.width = Val::Auto;
                node.flex_grow = 1.0;
                node.flex_basis = px_fixed(0.0);
            });
        commands.entity(line).add_child(words);
        if let Some(press) = &want.press {
            let (drawn, items) = control(commands, kit, room.wide * 0.5, press, names.rows, item);
            item += items;
            commands.entity(line).add_child(drawn);
        }
        commands.entity(plate).add_child(line);
    }
    plate
}

/// What happened, the oldest first: when at the left, what beside it.
pub(super) fn happened(
    commands: &mut Commands,
    room: Room,
    timeline: &Timeline,
    names: stops::Names,
) -> Entity {
    let kit = room.kit;
    let plate = plate(commands, kit);
    let title = heading(commands, kit, &timeline.title);
    commands
        .entity(title)
        .entry::<Node>()
        .and_modify(move |mut node| node.margin.bottom = kit.m.px(4.0));
    commands.entity(plate).add_child(title);
    if timeline.moments.is_empty() {
        let nothing = note(commands, kit, &timeline.empty, Tone::Plain);
        commands.entity(plate).add_child(nothing);
        return plate;
    }
    let size = kit.m.small * 1.04;
    let widest = timeline.moments.iter().map(|moment| wide(&moment.at, size));
    let when = widest.fold(0.0_f32, f32::max) * 1.04;
    let count = timeline.moments.len();
    for (n, moment) in timeline.moments.iter().enumerate() {
        let line = told(commands, kit, moment, when, n + 1 == count);
        if let Some(act) = &moment.opens {
            commands.entity(line).remove::<Pickable>().insert((
                Action::Do(act.clone()),
                stops::nth(names.rows, n),
                BackgroundColor(Color::NONE),
                baylee_client_kit::feel::Feel::tinting_to(Color::NONE, kit.look().hover),
            ));
        }
        commands.entity(plate).add_child(line);
    }
    plate
}

/// One thing that happened.
fn told(commands: &mut Commands, kit: Kit, moment: &Moment, when: f32, last: bool) -> Entity {
    let size = kit.m.small * 1.04;
    let high = if kit.m.touch() && moment.opens.is_none() {
        kit.m.scaled(28.0)
    } else {
        height(kit)
    };
    let line = ruled(commands, kit, high, last);
    let ink = match moment.tone {
        Tone::Plain => kit.look().ink,
        tone => ink(kit, tone),
    };
    commands.entity(line).with_children(|line| {
        line.spawn((
            Text::new(&moment.at),
            figures(tf(kit.fonts, size)),
            TextColor(kit.look().muted),
            TextLayout::no_wrap(),
            Node {
                width: px_fixed(when),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ));
        line.spawn((
            Text::new(&moment.text),
            tf_bold(kit.fonts, size),
            TextColor(ink),
            Node {
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                min_width: px_fixed(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ));
        if moment.opens.is_some() {
            line.spawn((
                Text::new("\u{f054}"),
                icon_tf(kit.fonts, kit.m.small * 0.72),
                TextColor(kit.look().muted),
                Node {
                    margin: UiRect::right(kit.m.px(3.0)),
                    ..default()
                },
                Pickable::IGNORE,
            ));
        }
    });
    line
}
