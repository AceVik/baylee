//! The map of a dungeon on the table (CR 309, 701.49; docs/client.md
//! §"Dungeons"): one worn sheet of parchment over the table, its rooms
//! painted scenes, its ways sunken passages, everybody in it a figure.
//!
//! Where everything stands is `baylee_client_core::dungeonmap`'s ([`Paper`]
//! there); this paints it. One sheet ([`sheet`]) holds the map a player
//! opens to look and the one a question is answered on, because it is one
//! map: the asked rooms, or the dungeons to enter, are choice buttons as in
//! any drawer, so a press, a key and a finger reach them as they reach any
//! other answer. The decision drawer shows nothing beside it and keeps only
//! the pill it is folded to.
//!
//! The pictures ([`art`]) show the kind of a room. None is taken from or
//! imitates a printed dungeon card.
//!
//! [`Paper`]: baylee_client_core::dungeonmap::Paper

use super::palette;
use baylee_client_core::dungeonmap::{Paper, Question, RoomState, Shown, travellers};
use baylee_client_core::i18n::Lang;
use baylee_core::ids::PlayerId;
use bevy::picking::hover::PickingInteraction;
use bevy::prelude::*;
use std::sync::Arc;

pub mod art;
mod draw;
pub mod motion;
pub mod seal;
pub mod sheet;

/// What the table keeps about the dungeons its players are in: the map
/// opened to look at, the room read on it, and the figures on their way.
#[derive(Clone, Default, Debug)]
pub struct Dungeons {
    /// Whose map stands open.
    pub open: Option<PlayerId>,
    /// The room whose words are shown: the last one tapped, or walked to with
    /// the keys. The player's own while `None`.
    pub read: Option<u8>,
    /// A question of this seat's own has come since the map was opened.
    pub asked: bool,
    /// The figures that have just moved.
    pub walks: baylee_client_core::dungeonmap::Walks,
    /// Who has just completed a dungeon and has no seal for it yet.
    pub sealed: Vec<PlayerId>,
}

/// A room on a map.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct MapRoom {
    /// Its graph index.
    pub room: u8,
    /// How it is drawn.
    pub state: RoomState,
}

/// A player's figure, and the map it walks on.
#[derive(Component, Clone, Debug)]
pub struct MapMarker {
    /// Whose.
    pub player: PlayerId,
    /// The room it is in.
    pub room: u8,
    /// Whether the map is this player's.
    pub shown: bool,
    paper: Arc<Paper>,
}

/// A player in a dungeon, on the sheet: a press shows their map.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct DungeonChip {
    /// Who.
    pub player: PlayerId,
}

/// The badge on a dungeon's card that says the room its player is in. It
/// lights up when they go on, map or no map.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct RoomBadge(pub PlayerId);

/// The words of a room: its name, or what it does.
#[derive(Component, Clone, PartialEq, Eq, Debug)]
pub struct MapWords {
    shown: Shown,
    lang: Lang,
    effect: bool,
}

/// The ring round the room the keys stand on, and its place at every room.
#[derive(Component, Clone, Debug)]
pub struct MapCursor {
    corners: Vec<Vec2>,
}

/// The asked rooms' words, which make way for [`ReadWords`] while a room not
/// asked for is pointed at.
#[derive(Component)]
pub struct AskedWords;

/// See [`AskedWords`].
#[derive(Component)]
pub struct ReadWords;

/// The map question now asked of this seat, folded away or not: whose it is,
/// what is asked, and the answer so far.
fn asked(duel: &crate::Duel) -> Option<(PlayerId, Question, Option<usize>)> {
    if !super::sheet_asked(duel) {
        return None;
    }
    let interaction = duel.interaction.as_ref()?;
    let (player, question) = Question::asked(interaction.pending())?;
    Some((player, question, interaction.chosen_index()))
}

/// Whether a map stands open for a question, which is then answered on it
/// and nowhere else.
#[must_use]
pub fn answers_here(duel: &crate::Duel) -> bool {
    !duel.decision_fold.is_folded(duel.decision_seq()) && asked(duel).is_some()
}

/// Whether this table has come to a dungeon.
fn wanted(duel: &crate::Duel) -> bool {
    asked(duel).is_some()
        || duel
            .view
            .as_ref()
            .is_some_and(|view| !travellers(view).is_empty())
}

/// The rim and the ground of an answer in the strip. A dimmed candle vanishes
/// on parchment, so both rims are the full one and the choice is told by its
/// ground.
fn offer(chosen: bool) -> (Color, Color) {
    let ground = if chosen {
        palette::CANDLE_EDGE
    } else {
        palette::CANDLE_WASH
    };
    (palette::CANDLE, ground)
}

impl MapWords {
    fn said(&self, room: u8) -> String {
        if self.effect {
            self.shown.effect(room).to_string()
        } else {
            self.shown.heading(room, self.lang)
        }
    }
}

/// Walks a figure that has moved along the passages to its new room; where
/// the player wants nothing to move it stands there at once and the room's
/// mount is brass for a moment.
pub fn walk_the_marker(
    time: Res<Time>,
    mut duel: ResMut<crate::Duel>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut markers: Query<(&MapMarker, &mut UiTransform)>,
    mut rooms: Query<(&MapRoom, &mut crate::ambience::Feel)>,
    mut badges: Query<(&RoomBadge, &mut Outline)>,
) {
    if !duel.dungeons.walks.is_empty() {
        // The clock is this system's and the map's: nobody else is told.
        duel.bypass_change_detection()
            .dungeons
            .walks
            .tick(time.delta_secs());
    }
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    for (badge, mut rim) in &mut badges {
        let light = duel
            .dungeons
            .walks
            .of(badge.0)
            .filter(|_| !still)
            .map_or(0.0, baylee_client_core::dungeonmap::Walk::pulse);
        let color = palette::CANDLE_WASH_LIT.with_alpha(light);
        if rim.color != color {
            rim.color = color;
        }
    }
    for (marker, mut place) in &mut markers {
        let walk = duel.dungeons.walks.of(marker.player);
        let away = walk.filter(|_| !still).map_or(Vec2::ZERO, |walk| {
            along(&marker.paper.way(walk.from, marker.room), walk.along())
        });
        let away = Val2::px(away.x, away.y);
        if place.translation != away {
            place.translation = away;
        }
        if marker.shown {
            let lit = still && walk.is_some();
            for (room, mut feel) in &mut rooms {
                let base = if lit && room.room == marker.room {
                    palette::BRASS
                } else {
                    draw::MOUNT
                };
                if feel.base != base {
                    feel.base = base;
                }
            }
        }
    }
}

/// How far a figure `share` of the way through `points` still is from the
/// last of them.
fn along(points: &[Vec2], share: f32) -> Vec2 {
    let whole: f32 = points.windows(2).map(|run| run[0].distance(run[1])).sum();
    let mut left = whole * share;
    let end = points.last().copied().unwrap_or_default();
    for run in points.windows(2) {
        let long = run[0].distance(run[1]);
        if left <= long {
            return run[0].lerp(run[1], left / long.max(f32::EPSILON)) - end;
        }
        left -= long;
    }
    Vec2::ZERO
}

/// Says the room under the pointer in the words below its map, else the one
/// last tapped or walked to with the keys, else the player's own; and puts
/// the ring round the room the keys stand on.
#[allow(clippy::type_complexity)] // two halves of one strip
pub fn read_the_room(
    duel: Res<crate::Duel>,
    rooms: Query<(&MapRoom, &PickingInteraction)>,
    mut words: Query<(&MapWords, &mut Text)>,
    mut cursors: Query<(&MapCursor, &mut Node, &mut Visibility)>,
    mut strips: Query<
        (&mut Visibility, Has<AskedWords>),
        (Or<(With<AskedWords>, With<ReadWords>)>, Without<MapCursor>),
    >,
) {
    if words.is_empty() {
        return;
    }
    let read = duel.dungeons.read;
    let pointed = rooms
        .iter()
        .find(|(_, at)| **at != PickingInteraction::None)
        .map(|(room, _)| room.room)
        .or(read);
    let mut aside = false;
    for (words, mut text) in &mut words {
        let other = pointed.filter(|room| words.shown.dungeon.room_name(*room).is_some());
        aside |= other.is_some_and(|room| !words.shown.offered.contains(&room));
        let said = words.said(other.unwrap_or_else(|| words.shown.read()));
        if text.0 != said {
            text.0 = said;
        }
    }
    for (mut visibility, asked) in &mut strips {
        visibility.set_if_neq(if asked == aside {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
    for (cursor, mut node, mut visibility) in &mut cursors {
        let at = read.and_then(|room| cursor.corners.get(usize::from(room)));
        if let Some(at) = at
            && (node.left != px(at.x) || node.top != px(at.y))
        {
            node.left = px(at.x);
            node.top = px(at.y);
        }
        visibility.set_if_neq(if at.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

#[cfg(test)]
mod tests;
