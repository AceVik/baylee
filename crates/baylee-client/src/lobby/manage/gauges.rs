//! How full things are: the cores of a machine beside each other, and its
//! memory and disks under each other.

use super::blocks::{card, meter, one_tile};
use super::draw::{figures, ink};
use super::lines::ruled;
use crate::hud::tf;
use crate::shellkit::controls::Kit;
use crate::shellkit::px_fixed;
use baylee_client_core::manage::desk::sheet::{Cores, Gauge, Tile, Tone};
use baylee_client_kit::fonts::tf_bold;
use bevy::prelude::*;

/// From here on a core has nothing left.
const BUSY: f32 = 0.9;

/// Every gauge on one plate: its name, how full it is and a bar under both.
pub(super) fn gauges(commands: &mut Commands, kit: Kit, gauges: &[Gauge]) -> Entity {
    let plate = card(commands, kit);
    commands
        .entity(plate)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.row_gap = px_fixed(0.0);
            node.padding.top = kit.m.px(4.0);
            node.padding.bottom = kit.m.px(4.0);
        });
    for (n, gauge) in gauges.iter().enumerate() {
        let line = ruled(commands, kit, kit.m.scaled(50.0), n + 1 == gauges.len());
        let of = one(commands, kit, gauge);
        commands.entity(line).add_child(of);
        // On a plate that is higher than they need they share what is left.
        commands
            .entity(line)
            .entry::<Node>()
            .and_modify(|mut node| node.flex_grow = 1.0);
        commands.entity(plate).add_child(line);
    }
    plate
}

fn one(commands: &mut Commands, kit: Kit, gauge: &Gauge) -> Entity {
    let of = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                padding: UiRect::vertical(kit.m.px(5.0)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let words = commands
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::Baseline,
                column_gap: kit.m.px(10.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|words| {
            words
                .spawn((
                    Node {
                        flex_grow: 1.0,
                        flex_basis: px_fixed(0.0),
                        min_width: px_fixed(0.0),
                        flex_wrap: FlexWrap::Wrap,
                        align_items: AlignItems::Baseline,
                        column_gap: kit.m.px(10.0),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|left| {
                    left.spawn((
                        Text::new(&gauge.label),
                        tf_bold(kit.fonts, kit.m.small * 1.04),
                        TextColor(kit.look().ink),
                        Pickable::IGNORE,
                    ));
                    if let Some(note) = &gauge.note {
                        left.spawn((
                            Text::new(note),
                            figures(tf(kit.fonts, kit.m.small)),
                            TextColor(kit.look().muted),
                            Pickable::IGNORE,
                        ));
                    }
                });
            words.spawn((
                Text::new(&gauge.value),
                figures(tf_bold(kit.fonts, kit.m.text)),
                TextColor(match gauge.tone {
                    Tone::Quiet => kit.look().muted,
                    tone => ink(kit, tone),
                }),
                TextLayout::no_wrap(),
                Node {
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ));
        })
        .id();
    commands.entity(of).add_child(words);
    if let Some(share) = gauge.share {
        let bar = meter(commands, kit, share, gauge.tone);
        if let Some(limit) = gauge.limit {
            // From where on somebody is told.
            commands.entity(bar).with_child((
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(limit * 100.0),
                    width: px_fixed(2.0),
                    height: percent(100),
                    ..default()
                },
                BackgroundColor(kit.look().ink.with_alpha(0.55)),
                Pickable::IGNORE,
            ));
        }
        commands.entity(of).add_child(bar);
    }
    of
}

/// A machine's cores, a column each, under what all of them do together.
pub(super) fn cores(commands: &mut Commands, kit: Kit, cores: &Cores) -> Entity {
    let head = Tile {
        tone: cores.tone,
        ..Tile::new(&cores.label, &cores.value)
    };
    let plate = one_tile(commands, kit, &head);
    if let Some(strip) = strip(commands, kit, &cores.shares) {
        commands.entity(plate).add_child(strip);
    }
    if let Some(note) = &cores.note {
        commands.entity(plate).with_child((
            Text::new(note),
            figures(tf(kit.fonts, kit.m.small)),
            TextColor(kit.look().muted),
            Pickable::IGNORE,
        ));
    }
    plate
}

/// A column for each core; none where nobody counted them.
fn strip(commands: &mut Commands, kit: Kit, shares: &[f32]) -> Option<Entity> {
    if shares.is_empty() {
        return None;
    }
    let apart = if shares.len() > 32 { 1.0 } else { 5.0 };
    let strip = commands
        .spawn((
            Node {
                width: percent(100),
                flex_grow: 1.0,
                min_height: kit.m.px(64.0),
                margin: UiRect::vertical(kit.m.px(6.0)),
                column_gap: kit.m.px(apart),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|strip| {
            for share in shares {
                let tone = if *share >= BUSY {
                    Tone::Warn
                } else {
                    Tone::Plain
                };
                strip
                    .spawn((
                        Node {
                            flex_grow: 1.0,
                            flex_basis: px_fixed(0.0),
                            height: percent(100),
                            flex_direction: FlexDirection::ColumnReverse,
                            border_radius: BorderRadius::all(px_fixed(3.0)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(kit.look().skeleton),
                        Pickable::IGNORE,
                    ))
                    .with_child((
                        Node {
                            width: percent(100),
                            height: percent(share * 100.0),
                            border_radius: BorderRadius::all(px_fixed(3.0)),
                            ..default()
                        },
                        BackgroundColor(super::blocks::filled(kit, tone)),
                        Pickable::IGNORE,
                    ));
            }
        })
        .id();
    Some(strip)
}
