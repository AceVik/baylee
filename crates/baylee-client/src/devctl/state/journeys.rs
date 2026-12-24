//! The Ring's marks and a dungeon's map in `/state`: what is drawn, where,
//! and what the client keeps about it.
use super::{Duel, Vec2, rect_json};
use crate::hud::dungeonmap::seal::Seal;
use crate::hud::dungeonmap::{MapMarker, MapRoom, MapWords, RoomBadge};
use crate::hud::ringmark::{Growing, RingMark};
use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};
use serde_json::json;

type Laid = (&'static ComputedNode, &'static UiGlobalTransform);

/// Everything the Ring and the dungeons draw.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Journeys<'w, 's> {
    marks: Query<'w, 's, (&'static RingMark, Laid)>,
    growing: Query<'w, 's, &'static Growing>,
    rooms: Query<'w, 's, (&'static MapRoom, Laid)>,
    markers: Query<'w, 's, (&'static MapMarker, Laid)>,
    words: Query<'w, 's, &'static Text, With<MapWords>>,
    badges: Query<'w, 's, (&'static RoomBadge, &'static InheritedVisibility, Laid)>,
    seals: Query<'w, 's, &'static Seal>,
}

impl Journeys<'_, '_> {
    /// `"journeys"`: `ring` is every circle drawn and how many grow, `map`
    /// the one map standing, `null` without one, `badges` the room's name
    /// beside every dungeon card that has a place for it, `seals` whose
    /// completed dungeon has a seal standing.
    pub(super) fn json(&self, duel: &Duel, ui: f32) -> String {
        let rect = |(node, at): (&ComputedNode, &UiGlobalTransform)| {
            serde_json::from_str::<serde_json::Value>(&rect_json(node, at, ui)).unwrap_or_default()
        };
        let mut marks: Vec<_> = self
            .marks
            .iter()
            .filter(|(_, (node, _))| node.size().cmpgt(Vec2::ZERO).all())
            .map(|(mark, at)| (mark.player.get(), mark.chip, rect(at)))
            .collect();
        marks.sort_by_key(|(player, chip, _)| (*player, *chip));
        let marks: Vec<_> = marks
            .into_iter()
            .map(|(player, chip, rect)| json!({"player": player, "chip": chip, "rect": rect}))
            .collect();
        let map = self.markers.iter().find(|(marker, _)| marker.shown).map(|(marker, at)| {
            json!({"player": marker.player.get(), "room": marker.room, "rect": rect(at)})
        });
        let mut rooms: Vec<_> = self
            .rooms
            .iter()
            .map(|(room, at)| (room.room, format!("{:?}", room.state), rect(at)))
            .collect();
        rooms.sort_by_key(|(room, ..)| *room);
        let rooms: Vec<_> = rooms
            .into_iter()
            .map(|(room, state, rect)| json!({"room": room, "state": state, "rect": rect}))
            .collect();
        let words: Vec<_> = self.words.iter().map(|text| text.0.clone()).collect();
        let mut badges: Vec<_> = self
            .badges
            .iter()
            .filter(|(_, seen, _)| seen.get())
            .map(|(badge, _, at)| (badge.0.get(), rect(at)))
            .collect();
        badges.sort_by_key(|(player, _)| *player);
        let badges: Vec<_> = badges
            .into_iter()
            .map(|(player, rect)| json!({"player": player, "rect": rect}))
            .collect();
        json!({
            "badges": badges,
            "seals": self.seals.iter().map(|seal| seal.player.get()).collect::<Vec<_>>(),
            "ring": {"marks": marks, "growing": self.growing.iter().count()},
            "map": if rooms.is_empty() {
                serde_json::Value::Null
            } else {
                json!({"marker": map, "rooms": rooms, "words": words})
            },
            "open": duel.dungeons.open.map(baylee_core::ids::PlayerId::get),
        })
        .to_string()
    }
}
