//! The pool's virtual rows supply the visible cells, order and cursor.
use super::{BuildPress, Kit, LobbyState, Press, px_fixed, tokens};
use crate::buildui::{self, PoolRowAt, rows::pool::badge};
use bevy::prelude::*;

pub(in crate::buildui) fn geometry(m: crate::shellkit::metrics::ShellMetrics) -> (f32, usize) {
    match m.frame {
        super::Frame::Phone => (m.scaled(128.), 4),
        super::Frame::Wide | super::Frame::Vast => (m.scaled(192.), 3),
        _ => (m.scaled(168.), 2),
    }
}

pub(in crate::buildui) fn results(
    commands: &mut Commands,
    kit: Kit,
    state: &LobbyState,
    cells: &[Option<(usize, usize)>; 4],
    cols: usize,
    top: f32,
    height: f32,
) -> Entity {
    let deck = state.lobby.builder();
    let row = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px_fixed(top),
                width: Val::Percent(100.),
                height: px_fixed(height - 4.),
                column_gap: px_fixed(4.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for item in cells.iter().take(cols) {
        let tile = commands
            .spawn(Node {
                flex_grow: 1.,
                flex_basis: px_fixed(0.),
                min_width: px_fixed(0.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .id();
        commands.entity(row).add_child(tile);
        let Some((slot, at)) = *item else {
            commands.entity(tile).insert(Pickable::IGNORE);
            continue;
        };
        let Some(card) = deck.card(slot) else {
            continue;
        };
        let hover = buildui::print_hover(deck, card, None, kit.lang());
        let action = match state.commander_pick {
            Some(true) => BuildPress::AddPartner(slot),
            Some(false) => BuildPress::SetCommander(slot),
            None => BuildPress::AddFromPool(slot, false),
        };
        let (face, _) = super::cards::face(commands, kit, state, slot, &hover);
        let count = badge(commands, kit, slot, deck);
        let wrap = commands
            .spawn((
                Node {
                    height: px_fixed((height - 32.).max(60.)),
                    max_width: Val::Percent(100.),
                    aspect_ratio: Some(5. / 7.),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .add_child(face)
            .id();
        let name = buildui::cell(commands, kit, &card.name, kit.m.small, tokens::INK, false);
        // A long name ends in its dots at the tile's edge.
        commands.entity(name).insert(Node {
            max_width: Val::Percent(94.),
            overflow: Overflow::clip_x(),
            ..default()
        });
        commands
            .entity(count)
            .entry::<Node>()
            .and_modify(|mut node| {
                node.position_type = PositionType::Absolute;
                node.right = px_fixed(0.);
                node.bottom = px_fixed(0.);
            });
        commands
            .entity(tile)
            .insert((
                Press::Build(action),
                hover,
                PoolRowAt(at),
                crate::ambience::Feel::new(Color::NONE),
                BackgroundColor(Color::NONE),
                bevy::picking::hover::PickingInteraction::default(),
            ))
            .add_children(&[wrap, name, count]);
    }
    row
}
