//! Match the atlas's quest, merchant and encounter symbols. A plate remains
//! one clickable rectangle even when crowded or near a viewport edge.

use std::f32::consts::FRAC_PI_4;

use baylee_client_kit::{
    fonts::{UiFonts, icon_tf, tf_bold},
    glyph, tokens,
};
use baylee_world_protocol::{Disposition, Npc, NpcRole, Snapshot, Zone};
use bevy::prelude::*;

pub(super) const IVORY: Color = Color::srgb_u8(232, 222, 190);
const GOLD: Color = Color::srgb_u8(255, 204, 84);
const MINT: Color = Color::srgb_u8(136, 229, 197);
const RED: Color = Color::srgb_u8(255, 99, 86);

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Badge {
    Offer,
    Complete,
    Hunt(Disposition),
    Shop,
    Enemy(Disposition),
}

impl Badge {
    pub(super) fn for_npc(world: &Snapshot, npc: &Npc) -> Option<Self> {
        if let Some(q) = &world.quest {
            if world.me.active != Some(q.id) {
                if q.from == npc.id {
                    return Some(Self::Offer);
                }
            } else if q.win && !world.me.won {
                if npc.role == NpcRole::Enemy
                    && q.enemy
                        .map_or(world.me.zone == Zone::Forest, |id| id == npc.id)
                {
                    return Some(Self::Hunt(npc.disposition));
                }
            } else if q.to == npc.id {
                return Some(Self::Complete);
            }
        }
        match npc.role {
            NpcRole::Enemy => Some(Self::Enemy(npc.disposition)),
            NpcRole::Merchant => Some(Self::Shop),
            _ => None,
        }
    }

    pub(super) fn ink(self) -> Color {
        match self {
            Self::Shop => MINT,
            Self::Enemy(Disposition::Aggressive) | Self::Hunt(Disposition::Aggressive) => RED,
            _ => GOLD,
        }
    }

    pub(super) fn draw(self, commands: &mut Commands, plate: Entity, fonts: &UiFonts) {
        let symbol = match self {
            Self::Offer => '!',
            Self::Complete => glyph::CHECK,
            Self::Hunt(_) | Self::Enemy(_) => glyph::SKULL,
            Self::Shop => glyph::COINS,
        };
        let objective = matches!(self, Self::Offer | Self::Complete | Self::Hunt(_));
        let turn = if objective { FRAC_PI_4 } else { 0.0 };
        let ink = if objective {
            tokens::OPAQUE
        } else {
            self.ink()
        };
        let ground = if objective { self.ink() } else { Color::NONE };
        let marker = commands
            .spawn((
                ChildOf(plate),
                Node {
                    width: px(15.0),
                    height: px(15.0),
                    flex_shrink: 0.0,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border_radius: BorderRadius::all(px(2.0)),
                    ..default()
                },
                UiTransform::from_rotation(Rot2::radians(turn)),
                BackgroundColor(ground),
                Pickable::IGNORE,
            ))
            .id();
        let face = if self == Self::Offer {
            tf_bold(fonts, 15.0)
        } else {
            icon_tf(fonts, if objective { 10.0 } else { 12.0 })
        };
        commands.spawn((
            ChildOf(marker),
            UiTransform::from_rotation(Rot2::radians(-turn)),
            Text::new(symbol.to_string()),
            TextLayout::no_wrap(),
            face,
            TextColor(ink),
            Pickable::IGNORE,
        ));
    }
}

/// Keep whole plates visible. Stack upwards first. If the upper edge leaves
/// no room, try beside the other plate before hiding a crowded label.
pub(super) fn place(
    requested: Vec2,
    extent: Vec2,
    viewport: Vec2,
    occupied: &mut Vec<Rect>,
) -> Option<Vec2> {
    let half = extent.x * 0.5;
    let low = Vec2::new(half, extent.y) + Vec2::splat(3.0);
    let high = viewport - Vec2::new(half, 0.0) - Vec2::splat(3.0);
    if extent.min_element() <= 0.0 || low.cmpgt(high).any() {
        return None;
    }
    let base = requested.clamp(low, high);
    for shift in [0.0, -1.0, 1.0] {
        let mut anchor = base;
        anchor.x = (anchor.x + shift * (extent.x + 4.0)).clamp(low.x, high.x);
        while anchor.y >= low.y.max(base.y - 2.0 * (extent.y + 3.0)) {
            let rect = Rect::from_center_size(anchor - Vec2::Y * extent.y * 0.5, extent);
            let Some(other) = occupied.iter().find(|r| !r.intersect(rect).is_empty()) else {
                occupied.push(rect);
                return Some(anchor);
            };
            anchor.y = other.min.y - 3.0;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quest_badges_follow_the_server_step() {
        let mut world = crate::tests::snapshot(Zone::Town);
        let q = world.quest.clone().unwrap();
        let giver = world.npcs.iter().find(|n| n.id == q.from).unwrap();
        assert_eq!(Badge::for_npc(&world, giver), Some(Badge::Offer));
        world.me.active = Some(q.id);
        let receiver = world.npcs.iter().find(|n| n.id == q.to).unwrap();
        assert_eq!(Badge::for_npc(&world, receiver), Some(Badge::Complete));
    }

    #[test]
    fn a_quest_marker_keeps_the_enemys_disposition_colour() {
        let mut world = crate::tests::snapshot(Zone::Forest);
        let quest = world.quest.as_mut().unwrap();
        quest.win = true;
        quest.enemy = None;
        world.me.active = Some(quest.id);
        for (id, colour) in [(7, GOLD), (19, RED)] {
            let npc = world.npcs.iter().find(|npc| npc.id == id).unwrap();
            let badge = Badge::for_npc(&world, npc).unwrap();
            assert_eq!(badge, Badge::Hunt(npc.disposition));
            assert_eq!(badge.ink(), colour);
        }
    }

    #[test]
    fn a_plate_beside_the_music_dock_stays_whole() {
        let panel = Rect::new(1_646.0, 16.0, 1_900.0, 70.0);
        let mut occupied = vec![panel];
        let at = Vec2::new(1_670.0, 6.0);
        let viewport = Vec2::new(1_920.0, 1_080.0);
        let size = Vec2::new(64.0, 28.0);
        let anchor = place(at, size, viewport, &mut occupied).unwrap();
        assert!(anchor.x + size.x / 2.0 < panel.min.x);
        assert!(anchor.y >= size.y);
    }

    #[test]
    fn nearby_labels_share_room_at_a_viewport_edge() {
        let mut occupied = Vec::new();
        let viewport = Vec2::new(640.0, 360.0);
        let size = Vec2::new(82.0, 24.0);
        for at in [Vec2::ZERO, Vec2::ONE, viewport, viewport - Vec2::ONE] {
            assert!(place(at, size, viewport, &mut occupied).is_some());
        }
        for (i, rect) in occupied.iter().enumerate() {
            assert!(rect.min.cmpge(Vec2::ZERO).all());
            assert!(rect.max.cmple(viewport).all());
            assert!(
                occupied[..i]
                    .iter()
                    .all(|other| other.intersect(*rect).is_empty())
            );
        }
    }
}
