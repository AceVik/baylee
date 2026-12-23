//! The Ring's mark on the table: the circle a seat's plate and chip carry
//! from the first temptation, and the ring that grows out of it when the
//! Ring tempts its player again (CR 701.54, docs/client.md §"The Ring").
//!
//! The mark is a node of the kit and no glyph: a plain circle outline in
//! brass is ours, and no font has to carry it.

use super::palette;
use baylee_client_core::ringsign;
use baylee_core::ids::PlayerId;
use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};

/// A seat's circle, which the growing ring starts from.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct RingMark {
    /// Whose Ring.
    pub player: PlayerId,
    /// Whether it stands on the players' strip and not at the seat's board.
    pub chip: bool,
}

/// The item of a plate's second line the circle and the level stand in. It
/// takes the tint where nothing may move.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct RingItem(pub PlayerId);

/// One growing ring over a seat's mark.
#[derive(Component)]
pub struct Growing {
    player: PlayerId,
    /// The mark's middle in interface pixels, kept while a rebuilt plate has
    /// not been laid out yet.
    at: Vec2,
}

/// What a plate's Ring item wears besides its two parts.
pub(super) fn item(player: PlayerId) -> impl Bundle {
    (RingItem(player), BackgroundColor(Color::NONE))
}

fn circle(size: f32, ink: Color) -> (Node, BorderColor) {
    (
        Node {
            width: px(size),
            height: px(size),
            flex_shrink: 0.0,
            border: UiRect::all(px((size / 6.0).max(1.0))),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BorderColor::all(ink),
    )
}

/// The circle, `size` across, with `after` between it and what follows. A gap
/// of its own is what a chip gives its parts; a plate's item spaces them.
pub(super) fn outline(commands: &mut Commands, player: PlayerId, size: f32, after: f32) -> Entity {
    let (mut node, edge) = circle(size, palette::BRASS);
    node.margin = UiRect::right(px(after));
    let mark = RingMark {
        player,
        chip: after > 0.0,
    };
    commands.spawn((mark, node, edge, Pickable::IGNORE)).id()
}

/// The circle with nobody's name on it, for the sheet's head.
pub(super) fn plain(commands: &mut Commands, size: f32) -> Entity {
    commands
        .spawn((circle(size, palette::BRASS), Pickable::IGNORE))
        .id()
}

/// The bare ring of the smallest bar, round the middle of its swatch, which
/// is `width` wide and stands in a row `height` tall.
pub(super) fn on_a_mark(
    commands: &mut Commands,
    player: PlayerId,
    width: f32,
    height: f32,
) -> Entity {
    const SIZE: f32 = 8.0;
    let (mut node, edge) = circle(SIZE, palette::BRASS);
    node.position_type = PositionType::Absolute;
    node.left = px((width - SIZE) * 0.5);
    node.top = px((height * 0.55 - SIZE) * 0.5);
    let mark = RingMark {
        player,
        chip: false,
    };
    commands.spawn((mark, node, edge, Pickable::IGNORE)).id()
}

/// Shows each temptation on its seat: a ring growing out of the mark, or,
/// where the player wants nothing to move, the item tinted for a moment.
///
/// The ring is a root of its own at the mark's measured place, because the
/// plate it leaves is rebuilt by the very number that changed and clips what
/// stands past its line.
pub fn show_the_temptation(
    time: Res<Time>,
    mut commands: Commands,
    mut duel: ResMut<crate::Duel>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    marks: Query<(&RingMark, &ComputedNode, &UiGlobalTransform)>,
    mut items: Query<(&RingItem, &mut BackgroundColor)>,
    mut growing: Query<(Entity, &mut Growing, &mut Node, &mut BorderColor)>,
) {
    if !duel.ring_signs.is_empty() {
        duel.ring_signs.tick(time.delta_secs());
    }
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    let signs = &duel.ring_signs;
    for (item, mut ground) in &mut items {
        let tinted = still && signs.of(item.0).is_some_and(ringsign::Sign::tinted);
        let alpha = if tinted { ringsign::TINT } else { 0.0 };
        ground.set_if_neq(BackgroundColor(palette::BRASS.with_alpha(alpha)));
    }
    let place = |player| {
        let standing = |chip| {
            marks.iter().find_map(|(mark, computed, at)| {
                let measured = computed.size().x > 0.0 && computed.size().y > 0.0;
                (mark.player == player && mark.chip == chip && measured)
                    .then(|| at.translation * computed.inverse_scale_factor)
            })
        };
        standing(false).or_else(|| standing(true))
    };
    for (entity, mut ring, mut node, mut edge) in &mut growing {
        let shown = signs
            .of(ring.player)
            .and_then(ringsign::Sign::ring)
            .filter(|_| !still);
        let Some((size, alpha)) = shown else {
            commands.entity(entity).despawn();
            continue;
        };
        if let Some(at) = place(ring.player) {
            ring.at = at;
        }
        *node = around(ring.at, size);
        *edge = BorderColor::all(palette::BRASS.with_alpha(alpha));
    }
    for sign in signs.signs().filter(|_| !still) {
        if growing.iter().any(|(_, ring, ..)| ring.player == sign.seat) {
            continue;
        }
        let Some(((size, alpha), at)) = sign.ring().zip(place(sign.seat)) else {
            continue;
        };
        commands.spawn((
            Growing {
                player: sign.seat,
                at,
            },
            crate::table::DuelStage,
            around(at, size),
            BorderColor::all(palette::BRASS.with_alpha(alpha)),
            Pickable::IGNORE,
            ZIndex(2),
        ));
    }
}

fn around(at: Vec2, size: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(at.x - size * 0.5),
        top: px(at.y - size * 0.5),
        width: px(size),
        height: px(size),
        border: UiRect::all(px(2)),
        border_radius: BorderRadius::MAX,
        ..default()
    }
}

#[cfg(test)]
mod tests;
