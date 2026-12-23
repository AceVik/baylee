//! What is painted and written on the sheet: the ink layer (ways, rooms,
//! mist and figures) and the words over it (title, tags, control, strip).

use super::art::{self, MapArt};
use super::motion::Moves;
use super::sheet::{Reading, Seat};
use super::{AskedWords, DungeonChip, MapCursor, MapMarker, MapRoom, MapWords, ReadWords, offer};
use crate::ambience::Feel;
use crate::hud::ledge::Weight;
use crate::hud::ledge::drawer;
use crate::hud::ringmark;
use crate::hud::{
    ChoiceButton, MenuAction, MenuButton, PromptButton, UI_SCALE, UiFonts, palette, tf, tf_bold,
    tf_serif,
};
use baylee_client_core::dungeonmap::{Kind, Question, RoomState, WayState};
use baylee_client_core::i18n::Phrase;
use baylee_client_core::ledge::PromptAction;
use bevy::picking::hover::PickingInteraction;
use bevy::prelude::*;
use bevy::sprite::{BorderRect, TextureSlicer};
use bevy::text::LineHeight;
use bevy::ui::widget::NodeImageMode;
use bevy::ui::{BackgroundGradient, ColorStop, Gradient, LinearGradient};
use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::Arc;

/// The cream mount round a scene.
pub(super) const MOUNT: Color = Color::srgb(0.94, 0.88, 0.74);
/// The ink a frame is drawn with, and the shade under what lies on the paper.
const FRAME: Color = Color::srgb(0.16, 0.13, 0.09);
const SHADE: Color = Color::srgb(0.16, 0.10, 0.04);
/// The dark of a sunken passage.
const DEEP: Color = Color::srgb(0.055, 0.031, 0.008);
/// The light of the lit rooms.
const GLOW: Color = Color::srgb(1.0, 0.69, 0.29);
/// Mist: the wash over a scene, and the wisps.
const WASH: Color = Color::srgb(0.59, 0.64, 0.69);
const WISP: Color = Color::srgb(0.76, 0.80, 0.84);
/// The dark of a filled tag, and what is written on it.
const TAG: Color = Color::srgb(0.098, 0.082, 0.063);
const TAG_INK: Color = Color::srgb(0.945, 0.89, 0.76);

/// How a scene is lit, how much of its colour is drained, and how thick the
/// mist lies on it.
struct Look {
    light: f32,
    grey: f32,
    wash: f32,
    wisps: f32,
    over: f32,
}

impl Look {
    const fn of(state: RoomState) -> Self {
        const fn clear(light: f32, grey: f32) -> Look {
            Look {
                light,
                grey,
                wash: 0.0,
                wisps: 0.0,
                over: 0.0,
            }
        }
        match state {
            RoomState::Here | RoomState::Chosen => clear(1.08, 0.0),
            RoomState::Offered => clear(1.0, 0.0),
            RoomState::Walked => clear(0.9, 0.1),
            RoomState::Next => clear(0.82, 0.15),
            RoomState::Ahead => Self {
                light: 0.74,
                grey: 0.4,
                wash: 0.09,
                wisps: 0.22,
                over: 0.27,
            },
            RoomState::Closed => Self {
                light: 0.5,
                grey: 0.85,
                wash: 0.18,
                wisps: 0.32,
                over: 0.48,
            },
        }
    }
}

/// The map's words are measured in pixels, as everything on it is; the
/// kit's sizes are points of the interface.
fn bold(fonts: &UiFonts, size: f32) -> TextFont {
    tf_bold(fonts, size / UI_SCALE)
}

fn plain(fonts: &UiFonts, size: f32) -> TextFont {
    tf(fonts, size / UI_SCALE)
}

/// How much a seat's tag says: what stands in one line beside the title for
/// everybody in a dungeon, and only the figure's disc where nothing does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Form {
    Named,
    Signed,
    Bare,
}

impl Form {
    const PAD: f32 = 8.0;
    const DOT: f32 = 10.0;
    const GAP: f32 = 5.0;
    const DISC: f32 = 18.0;

    #[allow(clippy::cast_precision_loss)] // eight seats
    fn of(seats: &[&Seat], room: f32, size: f32) -> Self {
        let around = 2.0 * Self::PAD + Self::DOT + Self::GAP;
        [Self::Named, Self::Signed]
            .into_iter()
            .find(|form| {
                let words = seats
                    .iter()
                    .map(|seat| crate::hud::text_width(&form.said(seat), size, true) + around);
                words.sum::<f32>() + 8.0 * (seats.len() as f32 - 1.0) <= room
            })
            .unwrap_or(Self::Bare)
    }

    fn said(self, seat: &Seat) -> String {
        let (at, of) = seat.progress;
        match self {
            Self::Named => format!("{} {at}/{of}", seat.name),
            Self::Signed => format!("{} {at}/{of}", seat.sign),
            Self::Bare => seat.sign.clone(),
        }
    }
}

/// Everything a layer is drawn with.
pub(super) struct Pen<'a, 'w, 's> {
    pub commands: &'a mut Commands<'w, 's>,
    pub fonts: &'a UiFonts,
    pub art: &'a MapArt,
    pub reading: &'a Reading,
}

/// A box at `min`, `size` large, from its parent's upper left.
pub(super) fn boxed(min: Vec2, size: Vec2) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(min.x),
        top: px(min.y),
        width: px(size.x),
        height: px(size.y),
        ..default()
    }
}

/// Over the whole of its parent.
pub(super) fn full() -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(0),
        top: px(0),
        width: percent(100),
        height: percent(100),
        ..default()
    }
}

pub(super) fn picture(image: &Handle<Image>, rect: Rect, color: Color) -> ImageNode {
    ImageNode {
        image: image.clone(),
        rect: Some(rect),
        color,
        image_mode: NodeImageMode::Stretch,
        ..default()
    }
}

fn grey(light: f32) -> Color {
    Color::srgb(light, light, light)
}

/// From `from` to `to`, `angle` clockwise from upwards.
fn blend(angle: f32, stops: &[(Color, f32)]) -> BackgroundGradient {
    BackgroundGradient(vec![Gradient::Linear(LinearGradient {
        angle,
        stops: stops
            .iter()
            .map(|(color, at)| ColorStop::new(*color, percent(*at)))
            .collect(),
        ..default()
    })])
}

impl Pen<'_, '_, '_> {
    fn put(&mut self, parent: Entity, bundle: impl Bundle) -> Entity {
        self.commands
            .spawn((bundle, Pickable::IGNORE, ChildOf(parent)))
            .id()
    }

    /// `length` of the design in the layout's pixels.
    fn u(&self, length: f32) -> f32 {
        length * self.reading.paper.unit
    }

    /// The ways, the rooms, the mist over them and the figures in them.
    pub fn ink(&mut self, layer: Entity) {
        let paper = &self.reading.paper;
        if let Some(rose) = paper.compass {
            let at = boxed(rose.min, rose.max - rose.min);
            let ink = palette::PARCHMENT_SOFT.with_alpha(0.42);
            let rose = picture(&self.art.ink, art::COMPASS, ink);
            self.put(layer, (at, rose));
        }
        for way in &paper.ways {
            let state = self.reading.shown.way(way.from, way.to);
            let last = way.points.len().saturating_sub(2);
            for (index, piece) in way.points.windows(2).enumerate() {
                let ends = [index == 0, index == last];
                let run = (piece[1] - piece[0]).normalize_or_zero();
                let from = piece[0] - run * bend(&way.points, index) * paper.hall * 0.5;
                let to = piece[1] + run * bend(&way.points, index + 1) * paper.hall * 0.5;
                self.hall(layer, [from, to], ends, state);
            }
        }
        let rooms: Vec<(u8, Vec2, RoomState)> = (0_u8..)
            .zip(&paper.rooms)
            .map(|(room, at)| (room, *at, self.reading.shown.room(room)))
            .collect();
        for (_, at, state) in &rooms {
            let (wide, [low, high], every) = match state {
                RoomState::Here => (3.2, [0.88, 1.0], 3.2),
                RoomState::Chosen => (3.2, [1.0, 1.0], 3.2),
                RoomState::Offered => (3.0, [0.65, 1.0], 1.6),
                _ => continue,
            };
            let lamp = Moves::Breathes {
                low,
                high,
                every,
                here: *state == RoomState::Here,
            };
            let size = Vec2::splat(paper.scene * wide);
            let light = picture(&ringmark::PICTURE, ringmark::LIGHT, GLOW.with_alpha(high));
            self.put(layer, (boxed(*at - size * 0.5, size), light, lamp));
        }
        for (room, _, state) in &rooms {
            self.room(layer, *room, *state);
        }
        for (_, at, state) in &rooms {
            let over = Look::of(*state).over;
            // Where the figure is on its way to, the mist waits for it.
            let clears =
                self.reading.arriving && matches!(state, RoomState::Here | RoomState::Next);
            let (over, moves) = if over > 0.0 {
                (
                    over,
                    Moves::Drifts(if at.x * 2.0 < paper.sheet.max.x - paper.sheet.min.x {
                        1.0
                    } else {
                        -1.0
                    }),
                )
            } else if clears {
                (0.0, Moves::Lifts(Look::of(RoomState::Ahead).over))
            } else {
                continue;
            };
            let size = Vec2::new(2.1, 1.8) * paper.scene;
            let at = boxed(*at - Vec2::new(1.05, 0.85) * paper.scene, size);
            let mist = picture(&self.art.parts, art::MIST, WISP.with_alpha(over));
            self.put(layer, (at, mist, moves));
        }
        for (room, at, state) in &rooms {
            self.name(layer, *room, *at, *state);
        }
        self.cursor(layer);
        self.figures(layer);
    }

    /// One passage from `from` to `to`, sunken into the paper. Where it ends
    /// at a room (`ends`) it runs under the room's mount.
    fn hall(&mut self, layer: Entity, [from, to]: [Vec2; 2], ends: [bool; 2], state: WayState) {
        let paper = &self.reading.paper;
        let run = to - from;
        let (long, high) = (run.length(), paper.hall);
        let (light, alpha) = match state {
            WayState::Walked | WayState::Open => (0.6, 1.0),
            WayState::Ahead => (0.62, 0.8),
            WayState::Closed => (0.8, 0.45),
        };
        let shade = |share: f32| DEEP.with_alpha(share * alpha);
        let node = boxed(
            (from + to) * 0.5 - Vec2::new(long, high) * 0.5,
            Vec2::new(long, high),
        );
        let stone = picture(
            &self.art.hall,
            art::hall(long, high),
            grey(light).with_alpha(alpha),
        );
        let shadow = BoxShadow::new(
            SHADE.with_alpha(0.7 * alpha),
            px(0),
            px(self.u(3.0)),
            px(0),
            px(self.u(5.0)),
        );
        let turned = UiTransform::from_rotation(Rot2::radians(run.to_angle()));
        let hall = self.put(layer, (node, stone, shadow, turned));
        // The wall above throws its shadow in, the lower one's edge is lit.
        let upper = boxed(Vec2::ZERO, Vec2::new(long, self.u(8.0).min(high)));
        self.put(
            hall,
            (upper, blend(PI, &[(shade(0.85), 0.0), (shade(0.0), 100.0)])),
        );
        let lower = self.u(3.0).min(high);
        let lower = boxed(Vec2::new(0.0, high - lower), Vec2::new(long, lower));
        self.put(
            hall,
            (lower, blend(PI, &[(shade(0.0), 0.0), (shade(0.45), 100.0)])),
        );
        let edge = boxed(Vec2::new(0.0, high), Vec2::new(long, self.u(1.0)));
        let lit = Color::srgba(1.0, 0.957, 0.84, 0.55 * alpha);
        self.put(hall, (edge, BackgroundColor(lit)));
        if state == WayState::Open {
            let wash = blend(
                FRAC_PI_2,
                &[(GLOW.with_alpha(0.3), 0.0), (GLOW.with_alpha(0.05), 100.0)],
            );
            self.put(hall, (full(), wash));
        }
        if state == WayState::Walked {
            let inset = ends.map(|room| if room { paper.scene * 0.5 } else { 0.0 });
            let seen = (long - inset[0] - inset[1]).max(0.0);
            let (thick, dots) = art::trail(seen, high / 22.0);
            let at = boxed(
                Vec2::new(inset[0], (high - thick) * 0.5),
                Vec2::new(seen, thick),
            );
            let ink = self
                .reading
                .seat(self.reading.player)
                .map_or(palette::ACTIVE, |seat| seat.colour);
            let ink = ink.mix(&Color::WHITE, 0.25);
            self.put(hall, (at, picture(&self.art.trail, dots, ink)));
        }
    }

    fn room(&mut self, layer: Entity, room: u8, state: RoomState) {
        let paper = &self.reading.paper;
        let at = paper.frame(room);
        let look = Look::of(state);
        let lit = matches!(state, RoomState::Here | RoomState::Chosen);
        let (thick, ink) = match state {
            _ if lit => (2.5, palette::BRASS),
            RoomState::Closed => (1.5, FRAME.with_alpha(0.55)),
            _ => (1.5, FRAME),
        };
        let mut node = boxed(at.min, at.max - at.min);
        node.border_radius = BorderRadius::all(px(self.u(7.0)));
        let mount = self
            .commands
            .spawn((
                MapRoom { room, state },
                node,
                BackgroundColor(MOUNT),
                Outline::new(px(self.u(thick)), px(0), ink),
                BoxShadow::new(
                    SHADE.with_alpha(0.75),
                    px(0),
                    px(self.u(3.0)),
                    px(0),
                    px(self.u(7.0)),
                ),
                Feel::new(MOUNT),
                PickingInteraction::default(),
                ChildOf(layer),
            ))
            .id();
        if state == RoomState::Here {
            self.commands.entity(mount).insert(Moves::Swells);
        }
        let answer = self.reading.answer_of(room);
        match answer {
            Some(index) => self.commands.entity(mount).insert(ChoiceButton {
                decision_id: self.reading.decision,
                index,
            }),
            // A finger has no pointer to rest on a room: a tap reads it.
            None => self.commands.entity(mount).insert(MenuButton {
                action: MenuAction::ReadRoom(room),
            }),
        };
        let side = Vec2::splat(paper.scene);
        let mut node = boxed(Vec2::splat(paper.mount), side);
        node.border_radius = BorderRadius::all(px(self.u(4.0)));
        node.overflow = Overflow::clip();
        let cell = art::scene(Kind::of(self.reading.shown.dungeon, room).cell());
        let light = grey(look.light);
        let scene = self.put(mount, (node, picture(&self.art.rooms, cell, light)));
        let round = |mut node: Node, radius: f32| {
            node.border_radius = BorderRadius::all(px(radius));
            node
        };
        let radius = self.u(4.0);
        if look.grey > 0.0 {
            let drained = picture(&self.art.grey, cell, light.with_alpha(look.grey));
            self.put(scene, (round(full(), radius), drained));
        }
        if look.wash > 0.0 {
            let wash = BackgroundColor(WASH.with_alpha(look.wash));
            self.put(scene, (round(full(), radius), wash));
            let wide = paper.scene * 1.5;
            for (at, wide, strong, side) in [
                (Vec2::new(-0.3, -0.2), wide, look.wisps, 1.0),
                (Vec2::new(-0.1, 0.05), wide * 0.9, look.wisps * 0.8, -1.0),
            ] {
                let at = boxed(at * paper.scene, Vec2::splat(wide));
                let mist = picture(&self.art.parts, art::MIST, WISP.with_alpha(strong));
                let turned = UiTransform::from_scale(Vec2::new(side, 1.0));
                self.put(scene, (at, mist, turned, Moves::Drifts(-side)));
            }
        }
        let mut rim = round(full(), radius);
        rim.border = UiRect::all(px(self.u(1.0)));
        let line = BorderColor::all(Color::srgba(0.118, 0.078, 0.039, 0.8));
        self.put(scene, (rim, line));
        if let Some(index) = answer.filter(|_| !self.reading.finger) {
            self.digit(mount, index + 1);
        }
    }

    /// The key that answers with this room, on its frame's upper corner.
    fn digit(&mut self, mount: Entity, digit: usize) {
        let side = self.u(22.0);
        let disc = self.put(
            mount,
            (
                Node {
                    position_type: PositionType::Absolute,
                    right: px(self.u(-11.0)),
                    top: px(self.u(-9.0)),
                    width: px(side),
                    height: px(side),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(px(self.u(1.5))),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(palette::PARCHMENT_INK),
                BorderColor::all(palette::BRASS),
            ),
        );
        let font = bold(self.fonts, self.reading.paper.name);
        self.put(
            disc,
            (Text::new(digit.to_string()), font, TextColor(TAG_INK)),
        );
    }

    fn name(&mut self, layer: Entity, room: u8, at: Vec2, state: RoomState) {
        let paper = &self.reading.paper;
        let said = self.reading.shown.dungeon.room_name(room);
        let strong = matches!(
            state,
            RoomState::Here | RoomState::Chosen | RoomState::Offered
        );
        let font = if strong { bold } else { plain }(self.fonts, paper.name);
        let ink = match state {
            RoomState::Closed => palette::SLIP_ASIDE,
            RoomState::Ahead => palette::PARCHMENT_SOFT,
            _ => palette::PARCHMENT_INK,
        };
        let row = Node {
            position_type: PositionType::Absolute,
            left: px(at.x - paper.name_wide * 0.5),
            top: px(at.y + paper.scene * 0.5 + self.u(5.0)),
            width: px(paper.name_wide),
            justify_content: JustifyContent::Center,
            ..default()
        };
        let row = self.put(layer, row);
        self.put(
            row,
            (
                Text::new(said.unwrap_or_default()),
                font,
                TextColor(ink),
                TextLayout::justify(Justify::Center),
                LineHeight::RelativeToFont(1.1),
            ),
        );
    }

    /// The ring round the room the keys stand on, moved by `read_the_room`.
    fn cursor(&mut self, layer: Entity) {
        let paper = &self.reading.paper;
        let out = self.u(6.0);
        let size = Vec2::splat(paper.scene + 2.0 * (paper.mount + out));
        let corners = paper.rooms.iter().map(|at| *at - size * 0.5).collect();
        let mut node = boxed(Vec2::ZERO, size);
        node.border = UiRect::all(px(self.u(3.0)));
        node.border_radius = BorderRadius::all(px(self.u(12.0)));
        self.put(
            layer,
            (
                MapCursor { corners },
                node,
                BorderColor::all(palette::CANDLE),
                Visibility::Hidden,
            ),
        );
    }

    /// Everybody in the shown dungeon, each on the base of their own figure.
    fn figures(&mut self, layer: Entity) {
        let reading = self.reading;
        let paper = Arc::new(reading.paper.clone());
        let mut stood = vec![0_u8; paper.rooms.len()];
        let here = reading
            .seats
            .iter()
            .filter(|seat| seat.dungeon == reading.shown.dungeon);
        for seat in here {
            let Some(at) = paper.rooms.get(usize::from(seat.room)) else {
                continue;
            };
            let side = beside(stood[usize::from(seat.room)], paper.figure / paper.scene);
            stood[usize::from(seat.room)] += 1;
            let size = Vec2::splat(paper.figure);
            let feet = *at + Vec2::new(side, 0.5) * paper.scene;
            let node = boxed(feet - Vec2::new(0.5, 0.92) * size, size);
            let figure = self.put(
                layer,
                (
                    MapMarker {
                        player: seat.player,
                        room: seat.room,
                        shown: seat.player == reading.player,
                        paper: Arc::clone(&paper),
                    },
                    node,
                    UiTransform::default(),
                ),
            );
            self.figure(figure, seat);
        }
    }

    fn figure(&mut self, figure: Entity, seat: &Seat) {
        let paper = &self.reading.paper;
        let side = paper.figure;
        let shade = boxed(Vec2::new(0.08, 0.72) * side, Vec2::new(0.84, 0.32) * side);
        let dark = picture(&ringmark::PICTURE, ringmark::LIGHT, SHADE.with_alpha(0.8));
        self.put(figure, (shade, dark));
        let cloak = picture(&self.art.parts, art::FIGURE, seat.colour);
        self.put(figure, (full(), cloak));
        let disc = (side * 0.2).max(self.u(12.0));
        let place = boxed(Vec2::new(0.62, 0.82) * side, Vec2::splat(disc));
        self.disc(figure, seat, place, disc / paper.unit);
    }

    /// The title, the tags, the control and the words of the rooms.
    pub fn words(&mut self, layer: Entity) {
        self.title(layer);
        self.tags(layer);
        self.close(layer);
        self.strip(layer);
    }

    /// The cartouche. Its ends keep their shape, its plain middle is as wide
    /// as the name asks.
    fn title(&mut self, layer: Entity) {
        let paper = &self.reading.paper;
        let size = paper.cartouche.max - paper.cartouche.min;
        let mut row = boxed(
            Vec2::new(0.0, paper.cartouche.min.y),
            Vec2::new(paper.sheet.max.x - paper.sheet.min.x, size.y),
        );
        row.justify_content = JustifyContent::Center;
        let row = self.put(layer, row);
        let holder = self.put(
            row,
            Node {
                min_width: px(size.x),
                height: px(size.y),
                padding: UiRect::horizontal(px(size.x * 0.25)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
        );
        let sliced = |color: Color| ImageNode {
            image: self.art.parts.clone(),
            rect: Some(art::CARTOUCHE),
            color,
            image_mode: NodeImageMode::Sliced(TextureSlicer {
                border: BorderRect::axes(250.0, 0.0),
                max_corner_scale: 4.0,
                ..default()
            }),
            ..default()
        };
        let mut under = full();
        under.top = px(self.u(3.0));
        let (shadow, ribbon) = (sliced(SHADE.with_alpha(0.45)), sliced(Color::WHITE));
        self.put(holder, (under, shadow));
        self.put(holder, (full(), ribbon));
        self.put(
            holder,
            (
                Text::new(self.reading.shown.dungeon.name()),
                bold(self.fonts, paper.title),
                TextColor(palette::PARCHMENT_INK),
                TextLayout::no_wrap(),
            ),
        );
    }

    /// A tag for every seat in a dungeon; a press shows theirs. While a
    /// question is asked they only say who the figures are.
    fn tags(&mut self, layer: Entity) {
        let reading = self.reading;
        let paper = &reading.paper;
        let asked = reading.question.is_some();
        let seats: Vec<&Seat> = reading
            .seats
            .iter()
            .filter(|seat| !asked || seat.dungeon == reading.shown.dungeon)
            .collect();
        let room = paper.cartouche.min.x - paper.tags.x - self.u(4.0);
        let form = Form::of(&seats, room / paper.unit, paper.name / paper.unit);
        let gap = self.u(if form == Form::Bare { 4.0 } else { 8.0 });
        // A finger's share of the line, as far as eight leave it one.
        #[allow(clippy::cast_precision_loss)] // eight seats
        let share = (room + gap) / seats.len().max(1) as f32 - gap;
        let wide = reading.finger_tall().min(share);
        let row = self.put(
            layer,
            Node {
                position_type: PositionType::Absolute,
                left: px(paper.tags.x),
                top: px(paper.tags.y),
                max_width: px(room),
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(gap),
                row_gap: px(self.u(4.0)),
                ..default()
            },
        );
        for seat in seats {
            let on = seat.player == reading.player;
            let hold = self
                .commands
                .spawn((
                    DungeonChip {
                        player: seat.player,
                    },
                    Node {
                        min_width: px(wide),
                        min_height: px(reading.finger_tall()),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    ChildOf(row),
                ))
                .id();
            if asked {
                self.commands.entity(hold).insert(Pickable::IGNORE);
            } else {
                self.commands.entity(hold).insert(MenuButton {
                    action: MenuAction::ShowDungeon(seat.player),
                });
            }
            if form == Form::Bare {
                let disc = self.disc(hold, seat, Node::default(), Form::DISC);
                if on {
                    let ring = Outline::new(px(self.u(2.0)), px(self.u(1.0)), TAG);
                    self.commands.entity(disc).insert(ring);
                }
            } else {
                self.tag(hold, seat, &form.said(seat), on);
            }
        }
    }

    /// The tag that says `said` of `seat`, dark where its map is `on` show.
    fn tag(&mut self, hold: Entity, seat: &Seat, said: &str, on: bool) {
        let (ground, ink) = if on {
            (TAG.with_alpha(0.9), TAG_INK)
        } else {
            (TAG.with_alpha(0.14), palette::PARCHMENT_INK)
        };
        let tag = self.put(
            hold,
            (
                Node {
                    height: px(self.u(22.0)),
                    padding: UiRect::horizontal(px(self.u(Form::PAD))),
                    column_gap: px(self.u(Form::GAP)),
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(ground),
            ),
        );
        let dot = self.u(Form::DOT);
        self.put(
            tag,
            (
                Node {
                    width: px(dot),
                    height: px(dot),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(seat.colour),
                Outline::new(px(self.u(1.0)), px(0), Color::BLACK.with_alpha(0.5)),
            ),
        );
        self.put(
            tag,
            (
                Text::new(said),
                bold(self.fonts, self.reading.paper.name),
                TextColor(ink),
                TextLayout::no_wrap(),
            ),
        );
    }

    /// A seat's colour with its sign on it, `across` of the design's units.
    fn disc(&mut self, on: Entity, seat: &Seat, place: Node, across: f32) -> Entity {
        let across = self.u(across);
        let disc = self.put(
            on,
            (
                Node {
                    width: px(across),
                    height: px(across),
                    flex_shrink: 0.0,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::MAX,
                    ..place
                },
                BackgroundColor(seat.colour),
                Outline::new(px(self.u(1.0)), px(0), palette::PARCHMENT_INK),
            ),
        );
        let ink = if seat.colour.to_linear().luminance() < 0.12 {
            TAG_INK
        } else {
            palette::PARCHMENT_INK
        };
        let font = bold(self.fonts, across * 0.76);
        self.put(disc, (Text::new(seat.sign.clone()), font, TextColor(ink)));
        disc
    }

    fn close(&mut self, layer: Entity) {
        let reading = self.reading;
        let paper = &reading.paper;
        let action = if reading.question.is_some() {
            MenuAction::FoldDecision
        } else {
            MenuAction::CloseDungeon
        };
        let place = self.put(
            layer,
            Node {
                position_type: PositionType::Absolute,
                right: px(paper.sheet.max.x - paper.sheet.min.x - paper.close.x),
                top: px(paper.close.y),
                ..default()
            },
        );
        let button = drawer::sheet::fold_button(
            self.commands,
            self.fonts,
            action,
            reading.close_cap.as_deref(),
            reading.controls,
        );
        self.commands.entity(button).insert(ChildOf(place));
    }

    fn strip(&mut self, layer: Entity) {
        let reading = self.reading;
        let paper = &reading.paper;
        let size = paper.strip.max - paper.strip.min;
        let ink = |share: f32| Color::srgba(0.35, 0.27, 0.16, share);
        let line = blend(
            FRAC_PI_2,
            &[
                (ink(0.0), 0.0),
                (ink(0.7), 12.0),
                (ink(0.7), 88.0),
                (ink(0.0), 100.0),
            ],
        );
        let over = Vec2::new(size.x, self.u(1.0));
        self.put(layer, (boxed(paper.strip.min, over), line));
        let body = self.put(
            layer,
            boxed(paper.strip.min + Vec2::new(0.0, self.u(6.0)), size),
        );
        match &reading.question {
            None => {
                let words = self.read_words(body, full(), true);
                self.commands.entity(words).insert(Visibility::Inherited);
            }
            Some((Question::Go(_, rooms), chosen)) => {
                let row = self.row(body);
                self.commands.entity(row).insert(AskedWords);
                for (index, &room) in rooms.iter().enumerate() {
                    let cell = self.cell(row, index, *chosen == Some(index), 44.0);
                    let name = reading.shown.heading(room, reading.lang);
                    self.answer_words(cell, index, &name, Some(reading.shown.effect(room)));
                }
                self.enter(row);
                let words = self.read_words(body, full(), true);
                self.commands
                    .entity(words)
                    .insert((ReadWords, Visibility::Hidden));
            }
            Some((question @ Question::Enter(dungeons), chosen)) => {
                let column = self.put(
                    body,
                    Node {
                        width: percent(100),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(self.u(2.0)),
                        ..default()
                    },
                );
                // The button shares the read room's line, so that every
                // dungeon's name has a third of the paper. A finger's button
                // is too tall for that and stands beside the names.
                let first = self.row(column);
                let line = Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    min_width: px(0),
                    min_height: px(self.u(if reading.finger { 20.0 } else { 34.0 })),
                    align_items: AlignItems::Center,
                    column_gap: px(self.u(8.0)),
                    ..default()
                };
                self.read_words(first, line, false);
                if !reading.finger {
                    self.enter(first);
                }
                let row = self.row(column);
                for (index, dungeon) in dungeons.iter().enumerate() {
                    let cell = self.cell(row, index, *chosen == Some(index), 30.0);
                    let rooms = dungeon.rooms().len().to_string();
                    let name = question.place(index).unwrap_or_default();
                    let said = Phrase::DungeonOffered.fill(reading.lang, &[name, &rooms]);
                    self.answer_words(cell, index, &said, None);
                }
                if reading.finger {
                    self.enter(row);
                }
            }
        }
    }

    fn row(&mut self, parent: Entity) -> Entity {
        self.put(
            parent,
            Node {
                width: percent(100),
                column_gap: px(self.u(10.0)),
                align_items: AlignItems::FlexStart,
                ..default()
            },
        )
    }

    /// The words of one room: the pointed one's, the read one's or the
    /// player's own (`read_the_room`). One under the other in the middle of
    /// the strip, or side by side in one line.
    fn read_words(&mut self, parent: Entity, mut node: Node, tall: bool) -> Entity {
        let reading = self.reading;
        if tall {
            node.flex_direction = FlexDirection::Column;
            node.align_items = AlignItems::Center;
        }
        let holder = self.put(parent, node);
        for effect in [false, true] {
            let words = MapWords {
                shown: reading.shown.clone(),
                lang: reading.lang,
                effect,
            };
            let said = words.said(reading.shown.read());
            let layout = if tall {
                TextLayout::justify(Justify::Center)
            } else {
                TextLayout::default()
            };
            let text = self.sentence(holder, said, effect);
            self.commands.entity(text).insert((words, layout));
        }
        holder
    }

    fn sentence(&mut self, parent: Entity, said: String, effect: bool) -> Entity {
        let size = self.reading.paper.name + self.u(1.5);
        let (font, ink) = if effect {
            let font = tf_serif(self.fonts, size / UI_SCALE, 400);
            (font, palette::PARCHMENT_SOFT)
        } else {
            (bold(self.fonts, size), palette::PARCHMENT_INK)
        };
        self.put(parent, (Text::new(said), font, TextColor(ink)))
    }

    /// One answer in the strip, at least `tall`: a room's words, or a
    /// dungeon's name.
    fn cell(&mut self, row: Entity, index: usize, chosen: bool, tall: f32) -> Entity {
        let (edge, ground) = offer(chosen);
        self.commands
            .spawn((
                ChoiceButton {
                    decision_id: self.reading.decision,
                    index,
                },
                Feel::new(ground),
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    min_width: px(0),
                    min_height: px(self.reading.finger_tall().max(self.u(tall))),
                    justify_content: JustifyContent::Center,
                    padding: UiRect::axes(px(self.u(9.0)), px(self.u(4.0))),
                    border: UiRect::all(px(self.u(1.0))),
                    border_radius: BorderRadius::all(px(self.u(6.0))),
                    ..default()
                },
                BackgroundColor(ground),
                BorderColor::all(edge),
                ChildOf(row),
            ))
            .id()
    }

    fn answer_words(&mut self, cell: Entity, index: usize, name: &str, effect: Option<&str>) {
        let name = if self.reading.finger {
            name.to_owned()
        } else {
            format!("{} · {name}", index + 1)
        };
        self.sentence(cell, name, false);
        if let Some(effect) = effect {
            self.sentence(cell, effect.to_owned(), true);
        }
    }

    /// The button that enters what is chosen. Its place is kept while nothing
    /// is, so the answers beside it stand still. A finger's is no wider for a
    /// long name, which then takes two lines.
    fn enter(&mut self, row: Entity) {
        let reading = self.reading;
        let wide = px(self.u(if reading.paper.small { 190.0 } else { 220.0 }));
        let place = self.put(
            row,
            Node {
                min_width: wide,
                max_width: if reading.finger { wide } else { Val::Auto },
                flex_shrink: 0.0,
                justify_content: JustifyContent::FlexEnd,
                ..default()
            },
        );
        let Some(label) = &reading.enter else {
            return;
        };
        let button = reading.controls.answer(
            self.commands,
            self.fonts,
            label,
            Weight::Candle,
            reading.enter_cap.as_deref(),
        );
        if reading.finger {
            self.commands
                .entity(button)
                .entry::<Node>()
                .and_modify(|mut node| node.max_width = percent(100));
        }
        self.commands.entity(button).insert((
            PromptButton {
                action: PromptAction::Confirm,
                decision_id: reading.decision,
            },
            ChildOf(place),
        ));
    }
}

/// How far two pieces of a way reach past their joint at `points[at]`, in
/// halves of its width, so that no wedge of paper shows in the bend.
fn bend(points: &[Vec2], at: usize) -> f32 {
    let Some([from, joint, to]) = at.checked_sub(1).and_then(|at| points.get(at..at + 3)) else {
        return 0.0;
    };
    let [one, two] = [joint - from, to - joint].map(Vec2::normalize_or_zero);
    one.perp_dot(two).abs() / (1.0 + one.dot(two)).max(f32::EPSILON)
}

/// Where the feet of the `nth` figure in a room stand from its middle, in
/// widths of the scene: left, right, then half a figure further in each time.
#[must_use]
pub(super) fn beside(nth: u8, figure: f32) -> f32 {
    let side = if nth.is_multiple_of(2) { -1.0 } else { 1.0 };
    side * (0.42 - f32::from(nth / 2) * figure * 0.5)
}
