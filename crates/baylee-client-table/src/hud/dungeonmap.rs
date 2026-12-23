//! The map of a dungeon on the table (CR 309, 701.49; docs/client.md
//! §"Dungeons"): rooms, ways and marker on a sheet of parchment.
//!
//! What stands where is `baylee_client_core::dungeonmap`'s; this spawns it.
//! Two sheets hold one. The decision sheet holds the map a question is
//! answered on (`ledge::drawer::dungeon`): its rooms, or its dungeons, are
//! the drawer's own choice buttons, so a press, a key and a finger reach
//! them as they reach any other answer. [`sheet`] holds the map a player
//! opens to look, from the dungeon card in a command zone.
//!
//! The paper is a page of its own inside either sheet, and what is on it is
//! a drawing of ours: nodes of the kit, no picture of a dungeon card.

use super::{
    ChoiceButton, MenuAction, MenuButton, UiFonts, UiSheets, palette, sheet_surface, tf_bold,
    tf_serif,
};
use crate::ambience::Feel;
use baylee_client_core::dungeonmap::{
    Chart, NARROW, Question, RoomState, Scale, Shown, WayState, width,
};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::interaction::DecisionId;
use baylee_core::ids::PlayerId;
use bevy::picking::hover::PickingInteraction;
use bevy::prelude::*;

pub mod sheet;

/// The widest a sheet with a map on it stands.
pub(super) const SHEET_W: f32 = 1180.0;
/// The marker: a brass disc on its room's corner.
const MARKER: f32 = 14.0;
/// The least room the asked rooms' words are read in beside the map.
const ASIDE: f32 = 236.0;

/// What the table keeps about the dungeons its players are in: the map
/// opened to look at, the room read on it, and the markers on their way.
#[derive(Clone, Default, Debug)]
pub struct Dungeons {
    /// Whose map stands open.
    pub open: Option<PlayerId>,
    /// The room whose words are shown: the last one tapped, or walked to with
    /// the keys. The marker's while `None`.
    pub read: Option<u8>,
    /// The markers that have just moved.
    pub walks: baylee_client_core::dungeonmap::Walks,
}

/// A room on a map.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct MapRoom {
    /// Its graph index.
    pub room: u8,
    /// How it is drawn.
    pub state: RoomState,
}

/// The player's marker, and the corner of every room it can stand on.
#[derive(Component, Clone, Debug)]
pub struct MapMarker {
    /// Whose.
    pub player: PlayerId,
    /// The room it is in.
    pub room: u8,
    corners: Vec<Vec2>,
}

/// The words under a map: the room's name, or what it does.
#[derive(Component, Clone, PartialEq, Eq, Debug)]
pub struct MapWords {
    shown: Shown,
    lang: Lang,
    effect: bool,
}

/// One map and everything it is drawn from; equal pages draw alike.
#[derive(Clone, PartialEq, Debug)]
pub struct Page {
    /// The dungeon, the marker's room and what is asked.
    pub shown: Shown,
    /// Whose map.
    pub player: PlayerId,
    /// What is answered on it, and the answer so far.
    pub question: Option<(Question, Option<usize>)>,
    /// The question's identity, which its buttons answer.
    pub decision: Option<DecisionId>,
    /// The width inside the sheet.
    pub inner: f32,
    /// Whether it is laid out for a finger on a phone.
    pub phone: bool,
    /// What the interface's text is multiplied by.
    pub text: f32,
}

impl Page {
    fn scale(&self) -> Scale {
        if self.phone {
            Scale::PHONE
        } else {
            Scale::TABLE
        }
    }

    fn pad(&self) -> f32 {
        if self.phone { 8.0 } else { 14.0 }
    }

    /// Whether the asked rooms' words stand beside the map instead of under
    /// it: a phone's sheet has the width and not the height.
    fn aside(&self) -> bool {
        let map = width(self.shown.dungeon, self.scale(), NARROW);
        self.phone
            && matches!(self.question, Some((Question::Go(..), _)))
            && map + ASIDE + 3.0 * self.pad() <= self.inner
    }

    fn chart(&self) -> Chart {
        let paper = self.inner - 2.0 * self.pad();
        let paper = if self.aside() {
            paper - ASIDE - self.pad()
        } else {
            paper
        };
        Chart::of(self.shown.dungeon, paper, self.scale())
    }

    /// Spawns the page: the offered dungeons where one is asked for, the map
    /// on its paper, and the words of its rooms.
    pub(super) fn spawn(
        &self,
        commands: &mut Commands,
        fonts: &UiFonts,
        sheets: Option<&UiSheets>,
        lang: Lang,
    ) -> Entity {
        let page = column(commands, 8.0);
        if let Some((question @ Question::Enter(dungeons), chosen)) = &self.question {
            let row = chips(commands);
            for (index, dungeon) in dungeons.iter().enumerate() {
                let rooms = dungeon.rooms().len().to_string();
                let said = Phrase::DungeonOffered
                    .fill(lang, &[question.place(index).unwrap_or_default(), &rooms]);
                let chip = chip(commands, fonts, &said, *chosen == Some(index), self);
                commands.entity(chip).insert(ChoiceButton {
                    decision_id: self.decision,
                    index,
                });
                commands.entity(row).add_child(chip);
            }
            commands.entity(page).add_child(row);
        }
        let paper = commands
            .spawn((
                Node {
                    width: percent(100),
                    padding: UiRect::all(px(self.pad())),
                    column_gap: px(self.pad()),
                    row_gap: px(10),
                    flex_direction: if self.aside() {
                        FlexDirection::Row
                    } else {
                        FlexDirection::Column
                    },
                    align_items: AlignItems::Center,
                    border: UiRect::all(px(1)),
                    border_radius: super::sheet_radius(),
                    ..default()
                },
                BackgroundColor(palette::PARCHMENT),
                BorderColor::all(palette::PARCHMENT_EDGE),
                Pickable::IGNORE,
            ))
            .id();
        if let Some(sheets) = sheets {
            commands.entity(paper).with_child(sheet_surface(sheets));
        }
        let map = self.map(commands, fonts);
        let words = self.words(commands, fonts, lang);
        commands.entity(paper).add_children(&[map, words]);
        commands.entity(page).add_child(paper);
        page
    }

    fn map(&self, commands: &mut Commands, fonts: &UiFonts) -> Entity {
        let chart = self.chart();
        let map = commands
            .spawn((
                Node {
                    width: px(chart.size.x),
                    height: px(chart.size.y),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        for way in &chart.ways {
            let (thick, ink) = match self.shown.way(way.from, way.to) {
                WayState::Open => (3.0, palette::PARCHMENT_INK),
                WayState::Ahead => (2.0, palette::PARCHMENT_SOFT),
                WayState::Closed => (2.0, palette::SLIP_ASIDE),
            };
            for piece in way.points.windows(2) {
                line(commands, map, [piece[0], piece[1]], thick, ink);
            }
            if let [.., before, end] = way.points[..] {
                // The head: two short strokes back from where the way enters.
                let back = (before - end).normalize_or_zero() * 7.0;
                for turn in [0.55, -0.55] {
                    let barb = end + Vec2::from_angle(turn).rotate(back);
                    line(commands, map, [end, barb], thick, ink);
                }
            }
        }
        for (room, at) in (0_u8..).zip(&chart.rooms) {
            let node = self.room(commands, fonts, room, *at);
            commands.entity(map).add_child(node);
        }
        if let Some(room) = self.shown.here {
            let corners: Vec<Vec2> = chart.rooms.iter().map(|at| at.min - MARKER * 0.5).collect();
            let at = corners.get(usize::from(room)).copied().unwrap_or_default();
            commands.spawn((
                MapMarker {
                    player: self.player,
                    room,
                    corners,
                },
                Node {
                    position_type: PositionType::Absolute,
                    left: px(at.x),
                    top: px(at.y),
                    width: px(MARKER),
                    height: px(MARKER),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(palette::BRASS),
                BorderColor::all(palette::PARCHMENT_INK),
                Pickable::IGNORE,
                ChildOf(map),
            ));
        }
        map
    }

    fn room(
        &self,
        commands: &mut Commands,
        fonts: &UiFonts,
        room: u8,
        at: baylee_client_core::annotations::Bounds,
    ) -> Entity {
        let state = self.shown.room(room);
        let (rim, edge, ground, ink) = match state {
            RoomState::Here => (2.0, palette::BRASS, Color::NONE, palette::PARCHMENT_INK),
            RoomState::Ahead => (
                1.0,
                palette::PARCHMENT_EDGE,
                Color::NONE,
                palette::PARCHMENT_INK,
            ),
            RoomState::Closed => (1.0, palette::SLIP_ASIDE, Color::NONE, palette::SLIP_ASIDE),
            RoomState::Offered => (
                1.0,
                palette::CANDLE_EDGE,
                palette::CANDLE_WASH,
                palette::PARCHMENT_INK,
            ),
            RoomState::Chosen => (
                2.0,
                palette::CANDLE,
                palette::CANDLE_WASH_LIT,
                palette::PARCHMENT_INK,
            ),
        };
        let size = at.max - at.min;
        let node = commands
            .spawn((
                MapRoom { room, state },
                Node {
                    position_type: PositionType::Absolute,
                    left: px(at.min.x),
                    top: px(at.min.y),
                    width: px(size.x),
                    height: px(size.y),
                    padding: UiRect::axes(px(4), px(2)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(px(rim)),
                    border_radius: BorderRadius::all(px(6)),
                    ..default()
                },
                BackgroundColor(ground),
                BorderColor::all(edge),
                PickingInteraction::default(),
            ))
            .with_child((
                Text::new(self.shown.dungeon.room_name(room).unwrap_or_default()),
                tf_bold(fonts, 11.5 * self.text),
                TextColor(ink),
                TextLayout::justify(Justify::Center),
                Node {
                    max_width: percent(100),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let answer = self.answer_of(room);
        if let Some(index) = answer {
            commands.entity(node).insert((
                ChoiceButton {
                    decision_id: self.decision,
                    index,
                },
                Feel::new(ground),
            ));
            if !self.phone {
                commands.entity(node).with_child((
                    Text::new((index + 1).to_string()),
                    tf_bold(fonts, 10.0),
                    TextColor(palette::PARCHMENT_SOFT),
                    Node {
                        position_type: PositionType::Absolute,
                        right: px(5),
                        top: px(1),
                        ..default()
                    },
                    Pickable::IGNORE,
                ));
            }
        } else {
            // A finger has no pointer to rest on a room: a tap reads it.
            commands.entity(node).insert(MenuButton {
                action: MenuAction::ReadRoom(room),
            });
        }
        node
    }

    /// Which answer `room` is, where it is asked.
    fn answer_of(&self, room: u8) -> Option<usize> {
        self.shown
            .offered
            .iter()
            .position(|offered| *offered == room)
    }

    /// The words: every asked room's side by side, or one room's, whichever
    /// is pointed at. Either takes a fixed place, so the sheet stands still.
    fn words(&self, commands: &mut Commands, fonts: &UiFonts, lang: Lang) -> Entity {
        if self.shown.offered.is_empty() {
            let strip = column(commands, 2.0);
            let tall = if self.phone { 50.0 } else { 70.0 };
            commands
                .entity(strip)
                .entry::<Node>()
                .and_modify(move |mut node| {
                    node.height = px(tall);
                    node.flex_shrink = 0.0;
                    node.overflow = Overflow::scroll_y();
                });
            for effect in [false, true] {
                let words = MapWords {
                    shown: self.shown.clone(),
                    lang,
                    effect,
                };
                let said = words.said(self.shown.read());
                let line = self.sentence(commands, fonts, strip, said, effect);
                commands.entity(line).insert(words);
            }
            return strip;
        }
        let row = commands
            .spawn((
                Node {
                    width: if self.aside() {
                        px(ASIDE)
                    } else {
                        percent(100)
                    },
                    column_gap: px(10),
                    row_gap: px(6),
                    flex_direction: if self.aside() {
                        FlexDirection::Column
                    } else {
                        FlexDirection::Row
                    },
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        for (index, &room) in self.shown.offered.iter().enumerate() {
            let chosen = self.shown.chosen == Some(room);
            let (edge, ground) = if chosen {
                (palette::CANDLE, palette::CANDLE_WASH_LIT)
            } else {
                (palette::PARCHMENT_EDGE, Color::NONE)
            };
            let cell = commands
                .spawn((
                    ChoiceButton {
                        decision_id: self.decision,
                        index,
                    },
                    Feel::new(ground),
                    Node {
                        flex_direction: FlexDirection::Column,
                        flex_grow: 1.0,
                        flex_basis: if self.aside() { Val::Auto } else { px(0) },
                        min_width: px(0),
                        min_height: px(44),
                        row_gap: px(2),
                        padding: UiRect::axes(px(8), px(6)),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(6)),
                        ..default()
                    },
                    BackgroundColor(ground),
                    BorderColor::all(edge),
                    ChildOf(row),
                ))
                .id();
            let name = self.shown.heading(room, lang);
            let name = if self.phone {
                name
            } else {
                format!("{} · {name}", index + 1)
            };
            self.sentence(commands, fonts, cell, name, false);
            self.sentence(
                commands,
                fonts,
                cell,
                self.shown.effect(room).to_string(),
                true,
            );
        }
        row
    }

    fn sentence(
        &self,
        commands: &mut Commands,
        fonts: &UiFonts,
        parent: Entity,
        said: String,
        effect: bool,
    ) -> Entity {
        let face = if effect {
            tf_serif(fonts, 12.5 * self.text, 400)
        } else {
            tf_bold(fonts, 12.0 * self.text)
        };
        commands
            .spawn((
                Text::new(said),
                face,
                TextColor(if effect {
                    palette::PARCHMENT_SOFT
                } else {
                    palette::PARCHMENT_INK
                }),
                Pickable::IGNORE,
                ChildOf(parent),
            ))
            .id()
    }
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

fn column(commands: &mut Commands, gap: f32) -> Entity {
    commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: px(gap),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// The row a map's chips stand in.
fn chips(commands: &mut Commands) -> Entity {
    commands
        .spawn((
            Node {
                width: percent(100),
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(8),
                row_gap: px(6),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// One chip over a map: a dungeon to enter, or a player in one.
fn chip(commands: &mut Commands, fonts: &UiFonts, said: &str, filled: bool, page: &Page) -> Entity {
    let ground = if filled {
        palette::CANDLE_WASH_LIT
    } else {
        palette::DOCK_GROUND
    };
    let edge = if filled {
        palette::CANDLE
    } else {
        palette::DIALOG_LINE
    };
    commands
        .spawn((
            Node {
                min_height: px(if page.phone { 44.0 } else { 26.0 }),
                padding: UiRect::axes(px(10), px(3)),
                align_items: AlignItems::Center,
                border: UiRect::all(px(1)),
                border_radius: super::btn_radius(),
                ..default()
            },
            BackgroundColor(ground),
            BorderColor::all(edge),
            Feel::new(ground),
        ))
        .with_child((
            Text::new(said),
            tf_bold(fonts, 12.0 * page.text),
            TextColor(palette::DOCK_INK),
            Pickable::IGNORE,
        ))
        .id()
}

/// A straight stroke from one point of the map to another.
fn line(commands: &mut Commands, map: Entity, [from, to]: [Vec2; 2], thick: f32, ink: Color) {
    let run = to - from;
    let middle = (from + to) * 0.5;
    let long = run.length();
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(middle.x - long * 0.5),
            top: px(middle.y - thick * 0.5),
            width: px(long),
            height: px(thick),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        UiTransform::from_rotation(Rot2::radians(run.to_angle())),
        BackgroundColor(ink),
        Pickable::IGNORE,
        ChildOf(map),
    ));
}

/// Walks a marker that has moved to its new room; where the player wants
/// nothing to move it stands there at once and the room is lit for a moment.
pub fn walk_the_marker(
    time: Res<Time>,
    mut duel: ResMut<crate::Duel>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut markers: Query<(&MapMarker, &mut Node, &ChildOf)>,
    mut rooms: Query<(&MapRoom, &mut BackgroundColor, &ChildOf)>,
) {
    if !duel.dungeons.walks.is_empty() {
        duel.dungeons.walks.tick(time.delta_secs());
    }
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    for (marker, mut node, map) in &mut markers {
        let walk = duel.dungeons.walks.of(marker.player);
        let corner = |room: u8| marker.corners.get(usize::from(room)).copied();
        let Some(to) = corner(marker.room) else {
            continue;
        };
        let at = walk
            .filter(|_| !still)
            .and_then(|walk| Some(corner(walk.from)?.lerp(to, walk.along())))
            .unwrap_or(to);
        if node.left != px(at.x) || node.top != px(at.y) {
            node.left = px(at.x);
            node.top = px(at.y);
        }
        let lit = still && walk.is_some();
        for (room, mut ground, of) in &mut rooms {
            if of.parent() == map.parent() && room.room == marker.room {
                ground.set_if_neq(BackgroundColor(if lit {
                    palette::CANDLE_WASH_LIT
                } else {
                    Color::NONE
                }));
            }
        }
    }
}

/// Says the room under the pointer in the words below its map, else the one
/// last tapped or walked to with the keys, else the marker's.
pub fn read_the_room(
    duel: Res<crate::Duel>,
    rooms: Query<(&MapRoom, &PickingInteraction)>,
    mut words: Query<(&MapWords, &mut Text)>,
) {
    if words.is_empty() {
        return;
    }
    let pointed = rooms
        .iter()
        .find(|(_, at)| **at != PickingInteraction::None)
        .map(|(room, _)| room.room)
        .or(duel.dungeons.read);
    for (words, mut text) in &mut words {
        let room = pointed
            .filter(|room| words.shown.dungeon.room_name(*room).is_some())
            .unwrap_or_else(|| words.shown.read());
        let said = words.said(room);
        if text.0 != said {
            text.0 = said;
        }
    }
}

#[cfg(test)]
mod tests;
