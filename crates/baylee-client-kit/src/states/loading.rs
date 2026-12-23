//! Placeholders reserve the dimensions chosen by the destination list.
//! One staggered pulse lights each row, even across a shell rebuild.

use crate::{Role, controls::Kit, motion::ReduceMotion, px_fixed, tokens};
use bevy::prelude::*;

/// One line or thumbnail of a placeholder. All parts in a row share a phase.
#[derive(Component)]
pub struct Pulse(f32);

fn face(row: usize) -> impl Bundle {
    (
        Pulse((row % 12) as f32 * 0.065),
        Role::Skeleton,
        BackgroundColor(tokens::SKELETON),
        Pickable::IGNORE,
    )
}

pub(super) fn bar(commands: &mut Commands, row: usize, width: Val, height: Val) -> Entity {
    commands
        .spawn((
            Node {
                width,
                height,
                flex_shrink: 0.,
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL * 0.5)),
                ..default()
            },
            face(row),
        ))
        .id()
}

/// The space a card or deck will fill in the surrounding list or grid.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CardShape {
    /// Thumbnail, two lines and a trailing action.
    Row,
    /// A single line, with no picture.
    Compact,
    /// Upright artwork and a caption below.
    Cover,
    /// Title, landscape artwork, credit and a footer.
    Deck,
}

/// A passive card, measured in the destination's grid. The caller supplies
/// the same height as the live tile, excluding any inter-item gap.
pub fn card_skeleton(
    commands: &mut Commands,
    kit: Kit,
    shape: CardShape,
    row: usize,
    height: f32,
) -> Entity {
    let m = kit.m;
    let cover = matches!(shape, CardShape::Cover | CardShape::Deck);
    let compact = shape == CardShape::Compact;
    let tile = commands
        .spawn((
            Node {
                height: px_fixed(height),
                min_width: px_fixed(0.),
                flex_shrink: 0.,
                flex_direction: if cover {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                },
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: m.px(12.),
                row_gap: m.px(10.),
                padding: UiRect::axes(m.px(10.), m.px(4.)),
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(kit.look().control.with_alpha(0.29)),
            BorderColor::all(kit.look().border.with_alpha(0.44)),
            Pickable::IGNORE,
        ))
        .id();
    if shape == CardShape::Deck {
        let title = bar(commands, row, percent(70.), m.px(14.));
        let art = bar(
            commands,
            row,
            percent(86.),
            px_fixed((height - m.scaled(100.)).max(0.)),
        );
        let credit = bar(commands, row, percent(53.), m.px(8.));
        let action = bar(commands, row, percent(68.), m.px(24.));
        commands
            .entity(tile)
            .add_children(&[title, art, credit, action]);
        return tile;
    }
    if cover {
        let art = commands
            .spawn((
                Node {
                    height: px_fixed((height - m.scaled(60.)).max(0.)),
                    aspect_ratio: Some(5. / 7.),
                    max_width: percent(90.),
                    border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                    ..default()
                },
                face(row),
            ))
            .id();
        let caption = bar(commands, row, percent(62.), m.px(11.));
        commands.entity(tile).add_children(&[art, caption]);
        return tile;
    }

    if !compact {
        let h = (height - m.scaled(12.)).clamp(0., m.scaled(80.));
        let art = bar(commands, row, px_fixed(h * 5. / 7.), px_fixed(h));
        commands.entity(tile).add_child(art);
    }
    let words = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.,
                flex_basis: px_fixed(0.),
                min_width: px_fixed(0.),
                row_gap: m.px(6.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let title = bar(commands, row, percent([49., 61., 43.][row % 3]), m.px(12.));
    commands.entity(words).add_child(title);
    if !compact {
        let subtitle = bar(commands, row, percent(34.), m.px(8.));
        commands.entity(words).add_child(subtitle);
    }
    let action = bar(commands, row, m.px(30.), m.px(24.));
    commands.entity(tile).add_children(&[words, action]);
    tile
}

/// A quiet highlight for loading surfaces only. No timer or component
/// writes on a settled page, and no changing layout while waiting.
pub fn animate_skeletons(
    time: Res<Time>,
    reduce: Option<Res<ReduceMotion>>,
    mut last: Local<Option<u128>>,
    mut parts: Query<(&Pulse, &mut BackgroundColor)>,
) {
    if parts.is_empty() {
        return;
    }
    // At most 24 updates per second, independent of the display frame rate.
    let tick = (!ReduceMotion::on(reduce.as_deref())).then(|| time.elapsed().as_millis() / 42);
    if tick == *last {
        return;
    }
    *last = tick;
    let phase = (time.elapsed_secs() / 1.9).fract();
    for (pulse, mut fill) in &mut parts {
        // Every family's bars are its ink at this strength.
        let mut color = fill.0.with_alpha(tokens::SKELETON.alpha());
        if tick.is_some() {
            let wave = (phase - pulse.0).rem_euclid(1.);
            let strength = (1. - (wave - 0.35).abs() / 0.35).max(0.);
            color = color
                .with_alpha(color.alpha() + 0.065 * strength * strength * (3. - 2. * strength));
        }
        fill.set_if_neq(BackgroundColor(color));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ShellMetrics, TextSize, Viewport, fonts::UiFonts};
    use std::time::Duration;

    #[test]
    fn card_placeholders_keep_their_pitch_and_stop_pulsing_at_once() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .add_systems(Update, animate_skeletons);
        let fonts = UiFonts::default();
        let kit = Kit {
            fonts: &fonts,
            m: ShellMetrics::of(Viewport::desktop(1280., 720.), TextSize::M),
            language: baylee_client_core::Lang::En,
        };
        let cards = [
            (CardShape::Row, 68.),
            (CardShape::Compact, 44.),
            (CardShape::Cover, 256.),
            (CardShape::Deck, 206.),
        ]
        .map(|(shape, height)| {
            (
                card_skeleton(&mut app.world_mut().commands(), kit, shape, 0, height),
                height,
            )
        });
        app.world_mut().flush();
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(650));
        app.update();
        let mut parts = app
            .world_mut()
            .query_filtered::<&BackgroundColor, With<Pulse>>();
        assert!(
            parts
                .iter(app.world())
                .any(|fill| fill.0.alpha() > tokens::SKELETON.alpha())
        );
        app.insert_resource(ReduceMotion(true));
        app.update();
        assert!(
            parts
                .iter(app.world())
                .all(|fill| fill.0 == tokens::SKELETON)
        );
        for (entity, pitch) in cards {
            let node = app.world().get::<Node>(entity).unwrap();
            assert_eq!(node.height, px_fixed(pitch));
            let picking = app.world().get::<Pickable>(entity).unwrap();
            assert!(!picking.is_hoverable && !picking.should_block_lower);
        }
    }
}
