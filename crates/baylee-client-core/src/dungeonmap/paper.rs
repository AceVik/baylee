//! Where everything on the map's sheet stands: the sheet in its window, the
//! rooms on it, the ways between them and the words under them.
//!
//! One worn sheet of parchment lies over the table. At a table it stands
//! inside the window with its cartouche over its upper edge; on a phone it is
//! larger than the glass, so its torn edges leave the screen and the rooms
//! have the whole of it.

use super::{Cell, Way, columns};
use crate::annotations::Bounds;
use baylee_core::dungeon::Dungeon;
use glam::Vec2;

/// The cream mount round a scene.
const MOUNT: f32 = 4.0;
/// Between a scene and its name.
const NAME_GAP: f32 = 5.0;
/// A line of a name, of its size.
const LINE: f32 = 1.1;
/// The least two columns stand apart.
const NEAR: f32 = 14.0;
/// What a finger presses, in the window's own pixels.
const FINGER: f32 = 44.0;
/// Under this height a finger's map is a phone's.
const LOW: f32 = 560.0;

/// The measures one window asks for, before the dungeon is laid into them.
struct Plan {
    /// The sheet's box.
    sheet: Bounds,
    /// The widest scene, and how many lines its name may take.
    scene: f32,
    name: f32,
    lines: f32,
    /// Between two rooms of a column; the most between two columns.
    gap: f32,
    apart: f32,
    /// From the sheet's sides to its rooms and to the words, and from its
    /// top to either.
    pad: f32,
    words: f32,
    top: f32,
    strip: f32,
    hall: f32,
    figure: f32,
    cartouche: f32,
    raised: f32,
    title: f32,
}

/// A map laid out: every measure in the layout's pixels, every place from the
/// sheet's top left.
#[derive(Clone, PartialEq, Debug)]
pub struct Paper {
    /// The sheet in its window, the torn edge inside it.
    pub sheet: Bounds,
    /// A scene's side.
    pub scene: f32,
    /// The mount round a scene.
    pub mount: f32,
    /// A name's size, and the width it may take.
    pub name: f32,
    /// See [`Self::name`].
    pub name_wide: f32,
    /// The middle of every room's scene, by its graph index.
    pub rooms: Vec<Vec2>,
    /// Every way, from the middle of a scene to the middle of the next.
    pub ways: Vec<Way>,
    /// How wide a corridor is.
    pub hall: f32,
    /// A figure's side.
    pub figure: f32,
    /// The title's cartouche, and the title's size.
    pub cartouche: Bounds,
    /// See [`Self::cartouche`].
    pub title: f32,
    /// Where the seats' tags begin, and where the control ends.
    pub tags: Vec2,
    /// The upper right corner of the control that puts the map away.
    pub close: Vec2,
    /// The words' box: the line over them is its upper edge.
    pub strip: Bounds,
    /// The compass rose, where there is paper for one.
    pub compass: Option<Bounds>,
    /// Whether it is a phone's: larger than the glass, with small rooms.
    pub small: bool,
    /// One pixel of the glass in the layout's: more than one where a table is
    /// squeezed into a phone's window.
    pub unit: f32,
}

impl Paper {
    /// Lays `dungeon` out for `window`. `finger` is how tall a finger's
    /// target is in the layout's pixels, where a finger answers. `entering`
    /// is whether the dungeon itself is asked for: the words under the map
    /// are two rows then, the read room's and the dungeons'.
    #[must_use]
    #[allow(clippy::cast_precision_loss)] // a handful of columns and rows
    pub fn of(dungeon: Dungeon, window: Vec2, finger: Option<f32>, entering: bool) -> Self {
        let columns = columns(dungeon);
        let across = columns.len() as f32;
        let rows = columns.iter().map(Vec::len).max().unwrap_or(1) as f32;
        let unit = finger.map_or(1.0, |finger| (finger / FINGER).max(1.0));
        let window = window / unit;
        let small = finger.is_some() && window.y < LOW;
        let plan = Plan::of(window, small, rows > 2.0, entering);
        let size = plan.sheet.max - plan.sheet.min;
        let under = NAME_GAP + plan.name * LINE * plan.lines;
        let inner = 2.0f32.mul_add(-plan.pad, size.x);
        // The scenes are as large as the plan has them, unless the rows or
        // the columns need the paper.
        let scene = plan
            .scene
            .min((plan.strip - 9.0 - plan.top - (rows - 1.0) * plan.gap) / rows - under)
            .min((inner - (across - 1.0) * NEAR) / across)
            .max(1.0);
        let apart = ((inner - across * scene) / (across - 1.0)).min(plan.apart);
        let step = Vec2::new(scene + apart, scene + under + plan.gap);
        let left = (size.x - across.mul_add(step.x, -apart)) * 0.5;
        let tall = rows.mul_add(step.y, -plan.gap);
        let mut rooms = vec![Vec2::ZERO; dungeon.rooms().len()];
        let mut slots = Vec::new();
        for (column, cells) in columns.iter().enumerate() {
            let used = (cells.len() as f32).mul_add(step.y, -plan.gap);
            for (row, cell) in cells.iter().enumerate() {
                let middle = Vec2::new(
                    left + column as f32 * step.x,
                    plan.top + (tall - used) * 0.5 + row as f32 * step.y,
                ) + scene * 0.5;
                match *cell {
                    Cell::Room(room) => rooms[usize::from(room)] = middle,
                    Cell::Way(from, to) => slots.push(((from, to), middle)),
                }
            }
        }
        let mut ways = Vec::new();
        for from in (0_u8..).take(rooms.len()) {
            for &to in dungeon.next(from) {
                let passed = slots.iter().filter(|(way, _)| *way == (from, to));
                let points = std::iter::once(rooms[usize::from(from)])
                    .chain(passed.map(|(_, middle)| *middle))
                    .chain([rooms[usize::from(to)]])
                    .collect();
                ways.push(Way { from, to, points });
            }
        }
        let tags = if small {
            // Beside the table's own two controls in the glass's corners.
            Vec2::new(180.0, 34.0)
        } else {
            Vec2::new(size.x * 0.205, plan.top - 44.0)
        };
        let close = Vec2::new(size.x - if small { 112.0 } else { size.x * 0.088 }, tags.y);
        let half = plan.cartouche * 0.5;
        Self {
            sheet: plan.sheet,
            scene,
            mount: MOUNT,
            name: plan.name,
            name_wide: scene + (apart - 4.0).min(if plan.lines > 1.0 { 48.0 } else { 120.0 }),
            rooms,
            ways,
            hall: plan.hall,
            figure: plan.figure,
            cartouche: Bounds {
                min: Vec2::new(size.x * 0.5 - half, plan.raised),
                max: Vec2::new(
                    size.x * 0.5 + half,
                    plan.raised + plan.cartouche * CARTOUCHE,
                ),
            },
            title: plan.title,
            tags,
            close,
            strip: Bounds {
                min: Vec2::new(plan.words, plan.strip),
                max: Vec2::new(
                    size.x - plan.words,
                    if small {
                        // To the glass's lower edge, which is over the sheet's.
                        size.y - 38.0 - 6.0
                    } else {
                        size.y * 0.89
                    },
                ),
            },
            compass: (!small).then(|| {
                let min = Vec2::new(size.x * 0.09, plan.strip - 84.0);
                Bounds {
                    min,
                    max: min + 78.0,
                }
            }),
            small,
            unit: 1.0,
        }
        .times(unit)
    }

    /// The same map with every measure `unit` times as large.
    fn times(mut self, unit: f32) -> Self {
        let scaled = |at: Bounds| Bounds {
            min: at.min * unit,
            max: at.max * unit,
        };
        self.unit = unit;
        self.sheet = scaled(self.sheet);
        self.cartouche = scaled(self.cartouche);
        self.strip = scaled(self.strip);
        self.compass = self.compass.map(scaled);
        self.tags *= unit;
        self.close *= unit;
        for size in [
            &mut self.scene,
            &mut self.mount,
            &mut self.name,
            &mut self.name_wide,
            &mut self.hall,
            &mut self.figure,
            &mut self.title,
        ] {
            *size *= unit;
        }
        for room in &mut self.rooms {
            *room *= unit;
        }
        for point in self.ways.iter_mut().flat_map(|way| &mut way.points) {
            *point *= unit;
        }
        self
    }

    /// The box of `room`'s mount, which is what is pressed.
    #[must_use]
    pub fn frame(&self, room: u8) -> Bounds {
        let middle = self
            .rooms
            .get(usize::from(room))
            .copied()
            .unwrap_or_default();
        let half = self.scene * 0.5 + self.mount;
        Bounds {
            min: middle - half,
            max: middle + half,
        }
    }

    /// The way from the middle of room `from` to that of room `to`, through
    /// whatever it passes; straight where no way leads.
    #[must_use]
    pub fn way(&self, from: u8, to: u8) -> Vec<Vec2> {
        self.ways
            .iter()
            .find(|way| (way.from, way.to) == (from, to))
            .map_or_else(
                || {
                    [from, to]
                        .iter()
                        .filter_map(|room| self.rooms.get(usize::from(*room)))
                        .copied()
                        .collect()
                },
                |way| way.points.clone(),
            )
    }
}

/// The cartouche's height, of its width.
const CARTOUCHE: f32 = 386.0 / 1024.0;

impl Plan {
    fn of(window: Vec2, small: bool, three: bool, entering: bool) -> Self {
        if !small {
            let mut plan = Self::table(window);
            if entering {
                plan.strip -= 16.0;
            }
            return plan;
        }
        let mut plan = Self::phone(window, three);
        if entering {
            // The same for every dungeon, whose names stand still.
            plan.strip = plan.sheet.max.y - plan.sheet.min.y - 136.0;
        }
        plan
    }

    /// At a table: the whole sheet stands in the window.
    fn table(window: Vec2) -> Self {
        let low = window.y < 800.0;
        let pick = |low_one: f32, tall_one: f32| if low { low_one } else { tall_one };
        let size = (window - Vec2::new(40.0, 52.0)).min(Vec2::new(1240.0, 730.0));
        let min = (window - size) * 0.5 + Vec2::new(0.0, 20.0);
        Self {
            sheet: Bounds {
                min,
                max: min + size,
            },
            scene: pick(96.0, 104.0),
            name: 14.0,
            lines: 2.0,
            gap: pick(7.0, 8.0),
            apart: 150.0,
            pad: size.x * 0.097,
            words: size.x * 0.097,
            top: pick(98.0, 110.0),
            strip: size.y - pick(156.0, 164.0),
            hall: 22.0,
            figure: 70.0,
            cartouche: pick(380.0, 400.0),
            raised: pick(-30.0, -34.0),
            title: pick(20.0, 21.0),
        }
    }

    /// On a phone: the sheet is larger than the glass.
    fn phone(window: Vec2, three: bool) -> Self {
        let pick = |two: f32, three_rows: f32| if three { three_rows } else { two };
        let min = Vec2::new(-80.0, -34.0);
        let size = window + Vec2::new(160.0, 72.0);
        Self {
            sheet: Bounds {
                min,
                max: min + size,
            },
            scene: pick(60.0, 46.0),
            name: 11.5,
            lines: pick(2.0, 1.0),
            gap: pick(8.0, 10.0),
            apart: pick(70.0, 130.0),
            pad: pick(108.0, 150.0),
            // Clear of the tray's two buttons, which stand over any sheet.
            words: 150.0,
            top: pick(112.0, 106.0),
            strip: size.y - pick(144.0, 136.0),
            hall: pick(13.0, 11.0),
            figure: pick(44.0, 38.0),
            cartouche: pick(220.0, 210.0),
            raised: pick(36.0, 30.0),
            title: 13.5,
        }
    }
}
