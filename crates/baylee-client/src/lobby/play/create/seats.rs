//! The table from above: a disc for every chair, coloured by its team, thin
//! arcs to whoever the player fights, and what lies on the table. The page
//! draws the table being made; a type's tile draws the same table small.
//!
//! It is all UI nodes, placed about the table's middle by their transforms,
//! so a chair can walk to its new place without a layout ([`settle`]).
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::hud::{glyph, icon_tf, tf_bold};
use crate::lobby::room::teams::tint;
use bevy::ui::{RadialGradient, RadialGradientShape, UiPosition, UiTransform, Val2};
use client_core::lobby::play::Kind;
use client_core::lobby::play::kinds::{Foes, KindRow, Packs};

/// How large a table is drawn, in the kit's units.
#[derive(Clone, Copy, Debug)]
pub(super) struct Size {
    /// All of it, the chairs included.
    room: Vec2,
    /// The table's top, its rim included.
    top: Vec2,
    /// The oval the chairs stand on, from the middle.
    ring: Vec2,
    /// A chair's disc.
    seat: f32,
    /// A line's width.
    line: f32,
    /// The wooden rim.
    rim: f32,
    /// How many straight pieces an arc is made of.
    pieces: u8,
}

impl Size {
    /// The same table `height` units high.
    pub(super) fn high(self, height: f32) -> Self {
        let by = height / self.room.y;
        Self {
            room: self.room * by,
            top: self.top * by,
            ring: self.ring * by,
            seat: self.seat * by,
            line: self.line * by,
            rim: self.rim * by,
            pieces: self.pieces,
        }
    }
}

/// The table being made.
pub(super) const LARGE: Size = Size {
    room: Vec2::new(360., 224.),
    top: Vec2::new(250., 136.),
    ring: Vec2::new(140., 88.),
    seat: 44.,
    line: 2.,
    rim: 6.,
    pieces: 12,
};

/// The table being made, on a phone.
pub(super) const PHONE: Size = Size {
    room: Vec2::new(330., 184.),
    top: Vec2::new(222., 112.),
    ring: Vec2::new(127., 72.),
    seat: 38.,
    line: 2.,
    rim: 5.,
    pieces: 10,
};

/// A type's tile where the types stand in one row.
pub(super) const SMALL: Size = Size {
    room: Vec2::new(132., 50.),
    top: Vec2::new(82., 28.),
    ring: Vec2::new(50., 18.),
    seat: 13.,
    line: 1.,
    rim: 2.,
    pieces: 5,
};

/// A type's tile where they stand in two.
pub(super) const TINY: Size = Size {
    room: Vec2::new(108., 40.),
    top: Vec2::new(66., 20.),
    ring: Vec2::new(41., 14.),
    seat: 11.,
    line: 1.,
    rim: 1.5,
    pieces: 4,
};

/// A table in a list: its chairs alone, without the lines between them.
pub(super) const MARK: Size = Size {
    room: Vec2::new(66., 40.),
    top: Vec2::new(42., 20.),
    ring: Vec2::new(26., 14.),
    seat: 9.,
    line: 0.,
    rim: 1.5,
    pieces: 0,
};

/// Where chair `at` of `total` stands on the oval, from the middle: the
/// player's own nearest, the others clockwise. A pair that shares its turns
/// sits side by side.
fn place(kind: Kind, at: usize, total: usize) -> Vec2 {
    let part = |n: usize| f32::from(u8::try_from(n).unwrap_or(u8::MAX));
    let angle = if kind == Kind::Giant {
        const APART: f32 = 0.68;
        std::f32::consts::PI * part(at / 2) + if at.is_multiple_of(2) { -APART } else { APART }
    } else {
        std::f32::consts::TAU * part(at) / part(total.max(1))
    };
    Vec2::new(-angle.sin(), angle.cos())
}

/// A chair, by its place at the table, and where it is going.
#[derive(Component, Clone, Copy, Debug)]
pub(in crate::lobby) struct Chair {
    at: usize,
    to: Vec2,
}

/// A piece of a line between two chairs: which of them, and from where to
/// where along it.
#[derive(Component, Clone, Copy, Debug)]
pub(in crate::lobby) struct Strand {
    between: [usize; 2],
    part: [f32; 2],
    /// Bent towards the middle of the table.
    bent: bool,
}

/// The length a piece is laid out at; its transform stretches it.
const PIECE: f32 = 16.;

impl Strand {
    /// Where the piece lies while its two chairs are at `from` and `to`.
    fn lies(self, from: Vec2, to: Vec2) -> UiTransform {
        let bend = (from + to) * if self.bent { 0.16 } else { 0.5 };
        let on = |t: f32| {
            let back = 1. - t;
            from * (back * back) + bend * (2. * back * t) + to * (t * t)
        };
        let (start, end) = (on(self.part[0]), on(self.part[1]));
        let along = end - start;
        UiTransform {
            translation: Val2::px(f32::midpoint(start.x, end.x), f32::midpoint(start.y, end.y)),
            // A hair longer, so that no gap shows between two pieces.
            scale: Vec2::new((along.length() + 0.6) / PIECE, 1.),
            rotation: Rot2::radians(along.y.atan2(along.x)),
        }
    }
}

/// The chairs of the page's table as they were last drawn. The page is
/// rebuilt with every choice; this is what the next one starts from.
#[derive(Resource, Default, Debug)]
pub(in crate::lobby) struct Seating(Vec<Shown>);

#[derive(Clone, Copy, PartialEq, Debug)]
struct Shown {
    at: Vec2,
    size: f32,
}

/// How quickly a chair reaches its place: nineteen twentieths of the way in
/// 220 ms.
const WALK: f32 = 13.6;

/// Walks every chair from where it last stood to its place, and the lines
/// with it. A new chair grows at its place; the first table stands as it is.
#[allow(clippy::type_complexity)] // two disjoint queries over transforms
pub(in crate::lobby) fn settle(
    time: Res<Time>,
    reduce: Option<Res<baylee_client_kit::motion::ReduceMotion>>,
    mut seating: ResMut<Seating>,
    fresh: Query<(), Added<Chair>>,
    mut chairs: Query<(&Chair, &mut UiTransform), Without<Strand>>,
    mut strands: Query<(&Strand, &mut UiTransform), Without<Chair>>,
) {
    let count = chairs.iter().map(|(chair, _)| chair.at + 1).max();
    let Some(count) = count else {
        if !seating.0.is_empty() {
            seating.0.clear();
        }
        return;
    };
    let still = baylee_client_kit::motion::ReduceMotion::on(reduce.as_deref());
    let step = baylee_client_kit::motion::exp_step(WALK, time.delta_secs(), still);
    let first = seating.0.is_empty();
    let mut moved = !fresh.is_empty();
    seating.0.truncate(count);
    let mut order: Vec<Chair> = chairs.iter().map(|(chair, _)| *chair).collect();
    order.sort_by_key(|chair| chair.at);
    for chair in order {
        let there = Shown {
            at: chair.to,
            size: 1.,
        };
        let Some(shown) = seating.0.get_mut(chair.at) else {
            seating.0.push(Shown {
                at: chair.to,
                size: if first || still { 1. } else { 0. },
            });
            continue;
        };
        if *shown == there {
            continue;
        }
        moved = true;
        shown.at += (there.at - shown.at) * step;
        shown.size += (1. - shown.size) * step;
        if shown.at.distance(there.at) < 0.25 && shown.size > 0.99 {
            *shown = there;
        }
    }
    if !moved {
        return;
    }
    for (chair, mut transform) in &mut chairs {
        if let Some(shown) = seating.0.get(chair.at) {
            transform.translation = Val2::px(shown.at.x, shown.at.y);
            transform.scale = Vec2::splat(shown.size);
        }
    }
    for (strand, mut transform) in &mut strands {
        if let [Some(from), Some(to)] = strand.between.map(|at| seating.0.get(at)) {
            transform.set_if_neq(strand.lies(from.at, to.at));
        }
    }
}

/// The plane under the chairs, which drifts slowly past.
#[derive(Component)]
pub(in crate::lobby) struct Drifts;

/// Our own picture of a plane (`docs/dev/media.md`): a forest at night with a
/// river and a glowing tree.
pub(super) const PLANE: &str = "scenes/lobby/plane.webp";
const PLANE_SIZE: Vec2 = Vec2::new(640., 360.);

/// The part of it a mode's card shows: the tree in its glade.
pub(super) const GLADE: Rect = Rect {
    min: Vec2::new(114., 0.),
    max: Vec2::new(526., 360.),
};

/// The tree alone, for a card that has room for half the glade.
pub(super) const TREE: Rect = Rect {
    min: Vec2::new(209., 0.),
    max: Vec2::new(431., 360.),
};

/// The part of the picture that shows after `secs`.
fn drifted(secs: f32) -> Rect {
    const SEEN: Vec2 = Vec2::new(540., 304.);
    let room = PLANE_SIZE - SEEN;
    let swing = |every: f32| 0.5 + 0.5 * (secs * std::f32::consts::TAU / every).sin();
    let from = room * Vec2::new(swing(47.), swing(31.));
    Rect::from_corners(from, from + SEEN)
}

/// Moves the plane under the chairs, where motion is wanted.
pub(in crate::lobby) fn drift(
    time: Res<Time>,
    reduce: Option<Res<baylee_client_kit::motion::ReduceMotion>>,
    mut planes: Query<&mut ImageNode, With<Drifts>>,
) {
    let still = baylee_client_kit::motion::ReduceMotion::on(reduce.as_deref());
    for mut plane in &mut planes {
        let part = Some(drifted(if still {
            0.
        } else {
            time.elapsed_secs_wrapped()
        }));
        if plane.rect != part {
            plane.rect = part;
        }
    }
}

/// Lays `picture` into `node` once there is a server to read it from.
pub(super) fn picture(
    commands: &mut Commands,
    node: Entity,
    path: &'static str,
    tint: Color,
    part: Option<Rect>,
) {
    commands.queue(move |world: &mut World| {
        let image = world
            .get_resource::<AssetServer>()
            .map(|server| server.load::<Image>(path));
        if let Some(image) = image
            && let Ok(mut node) = world.get_entity_mut(node)
        {
            node.insert(ImageNode {
                image,
                color: tint,
                rect: part,
                image_mode: NodeImageMode::Stretch,
                ..default()
            });
        }
    });
}

/// A table of one type and size, without words.
struct Table<'a> {
    kit: Kit<'a>,
    size: &'a Size,
    kind: Kind,
    sides: &'a [u8],
    /// The chairs that wear a crown.
    crowned: &'a [usize],
    /// The player's own chair, which stands nearest.
    you: usize,
    /// Its lines go along with chairs that walk ([`settle`]).
    walks: bool,
}

impl Table<'_> {
    fn px(&self, units: f32) -> f32 {
        self.kit.m.scaled(units)
    }

    fn at(&self, chair: usize) -> Vec2 {
        let ring = Vec2::new(self.px(self.size.ring.x), self.px(self.size.ring.y));
        let total = self.sides.len().max(1);
        let from_you = if self.kind == Kind::Giant {
            // The pairs change places, and so do the two of a pair.
            let pair = (chair / 2 + total - self.you / 2) % (total / 2).max(1);
            pair * 2 + (chair + self.you) % 2
        } else {
            (chair + total - self.you % total) % total
        };
        place(self.kind, from_you, total) * ring
    }

    fn crowned(&self, chair: usize) -> bool {
        self.crowned.contains(&chair)
    }

    /// A chair's colour: its team's, its own where everybody plays alone,
    /// and none where nobody plays yet or nobody knows.
    fn tint(&self, chair: usize) -> Color {
        match self.sides[chair] {
            // One against all the others: the crown is gold.
            _ if self.kind.row().foes == Foes::Crown && self.crowned(chair) => tokens::GOLD,
            0 if matches!(self.kind.row().foes, Foes::Unknown | Foes::Crown) => tokens::SILVER,
            0 => tint(u8::try_from(chair + 1).unwrap_or(0)),
            side => tint(side),
        }
    }

    fn fights(&self, one: usize, two: usize) -> bool {
        match self.kind.row().foes {
            Foes::Unknown => false,
            Foes::Crown => self.crowned(one) != self.crowned(two),
            Foes::Across => {
                let apart = one.abs_diff(two);
                apart.min(self.sides.len() - apart) == 2
            }
            Foes::Sides => self.sides[one] == 0 || self.sides[one] != self.sides[two],
        }
    }

    /// A node of this size with its middle on the table's.
    fn middle(&self, size: Vec2) -> Node {
        Node {
            position_type: PositionType::Absolute,
            left: px_fixed((self.px(self.size.room.x) - size.x) * 0.5),
            top: px_fixed((self.px(self.size.room.y) - size.y) * 0.5),
            width: px_fixed(size.x),
            height: px_fixed(size.y),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        }
    }

    fn room(&self, commands: &mut Commands) -> Entity {
        commands
            .spawn((
                Node {
                    width: self.kit.m.px(self.size.room.x),
                    height: self.kit.m.px(self.size.room.y),
                    flex_shrink: 0.,
                    align_self: AlignSelf::Center,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id()
    }

    /// The top: green cloth in a wooden rim.
    fn top(&self, commands: &mut Commands) -> Entity {
        let size = Vec2::new(self.px(self.size.top.x), self.px(self.size.top.y));
        let mut node = self.middle(size);
        node.border = UiRect::all(self.kit.m.px(self.size.rim));
        node.border_radius = BorderRadius::all(px_fixed(tokens::RADIUS_PILL));
        commands
            .spawn((
                node,
                BackgroundColor(Color::srgb(0.055, 0.135, 0.105)),
                BackgroundGradient::from(RadialGradient::new(
                    UiPosition::CENTER,
                    RadialGradientShape::FarthestSide,
                    vec![
                        ColorStop::new(Color::srgb(0.125, 0.290, 0.220), percent(0)),
                        ColorStop::new(Color::srgb(0.050, 0.130, 0.100), percent(100)),
                    ],
                )),
                BorderColor {
                    top: Color::srgb(0.52, 0.36, 0.19),
                    left: Color::srgb(0.42, 0.28, 0.14),
                    right: Color::srgb(0.42, 0.28, 0.14),
                    bottom: Color::srgb(0.30, 0.19, 0.09),
                },
                BoxShadow::new(
                    Color::BLACK.with_alpha(0.55),
                    px_fixed(0.),
                    self.kit.m.px(self.size.rim),
                    px_fixed(0.),
                    self.kit.m.px(self.size.rim * 3.),
                ),
                Pickable::IGNORE,
            ))
            .id()
    }

    fn strand(
        &self,
        commands: &mut Commands,
        table: Entity,
        strand: Strand,
        (wide, colour): (f32, Color),
    ) {
        let [from, to] = strand.between.map(|at| self.at(at));
        let line = commands
            .spawn((
                strand.lies(from, to),
                self.middle(Vec2::new(PIECE, self.px(wide).max(1.))),
                BackgroundColor(colour),
                Pickable::IGNORE,
            ))
            .id();
        if self.walks {
            commands.entity(line).insert(strand);
        }
        commands.entity(table).add_child(line);
    }

    /// What binds a pair, and who fights whom: an arc from the player to
    /// each opponent, and a fainter line between two others.
    fn lines(&self, commands: &mut Commands, table: Entity) {
        let total = self.sides.len();
        if self.size.pieces == 0 {
            return;
        }
        let whole = |between, bent| Strand {
            between,
            part: [0., 1.],
            bent,
        };
        if self.kind == Kind::Giant {
            for pair in 0..total / 2 {
                let bond = whole([pair * 2, pair * 2 + 1], false);
                let look = (self.size.seat * 0.42, self.tint(pair * 2).with_alpha(0.55));
                self.strand(commands, table, bond, look);
            }
        }
        for one in 0..total {
            for two in one + 1..total {
                if one != self.you && two != self.you && self.fights(one, two) && total <= 6 {
                    let look = (1., tokens::INK.with_alpha(0.16));
                    self.strand(commands, table, whole([one, two], false), look);
                }
            }
        }
        for other in (0..total).filter(|other| *other != self.you && self.fights(self.you, *other))
        {
            let colour = self.tint(other).with_alpha(0.85);
            for piece in 0..self.size.pieces {
                let part = |n: u8| f32::from(n) / f32::from(self.size.pieces);
                let arc = Strand {
                    between: [self.you, other],
                    part: [part(piece), part(piece + 1)],
                    bent: true,
                };
                self.strand(commands, table, arc, (self.size.line, colour));
            }
        }
    }

    /// The chairs. `you` is what stands on the player's own, on a table large
    /// enough for words.
    fn chairs(&self, commands: &mut Commands, table: Entity, you: Option<&str>) {
        let side = self.px(self.size.seat);
        for at in 0..self.sides.len() {
            let to = self.at(at);
            let tint = self.tint(at);
            let own = at == self.you && you.is_some();
            // A crown needs room to be seen on a tile.
            let king = you.is_none() && self.crowned(at);
            let mut node = self.middle(Vec2::splat(if king { side * 1.45 } else { side }));
            node.border = UiRect::all(px_fixed(if you.is_some() { 2. } else { 0. }));
            node.border_radius = BorderRadius::all(px_fixed(tokens::RADIUS_PILL));
            let ground = if own || you.is_none() {
                tint
            } else {
                baylee_client_kit::feel::blend(tokens::OPAQUE, tint, 0.24)
            };
            let chair = commands
                .spawn((
                    node,
                    UiTransform::from_translation(Val2::px(to.x, to.y)),
                    BackgroundColor(ground),
                    BorderColor::all(if own {
                        baylee_client_kit::feel::lighter(tint, 0.45)
                    } else {
                        tint
                    }),
                    Pickable::IGNORE,
                ))
                .id();
            if king {
                commands.entity(chair).with_child((
                    Text::new(glyph::CROWN.to_string()),
                    icon_tf(self.kit.fonts, side * 0.8),
                    TextColor(tokens::INK_ON_LIGHT),
                    Pickable::IGNORE,
                ));
            }
            if let Some(you) = you {
                commands.entity(chair).insert((
                    Chair { at, to },
                    BoxShadow::new(
                        Color::BLACK.with_alpha(0.5),
                        px_fixed(0.),
                        self.kit.m.px(2.),
                        px_fixed(0.),
                        self.kit.m.px(8.),
                    ),
                ));
                let words = if own {
                    let crowned = self.crowned(at);
                    let size = self.kit.m.text * if crowned { 0.85 } else { 1. };
                    let word = commands
                        .spawn((
                            Text::new(you),
                            tf_bold(self.kit.fonts, size),
                            bevy::text::LineHeight::RelativeToFont(1.),
                            TextColor(tokens::INK_ON_LIGHT),
                            TextLayout::no_wrap(),
                            Pickable::IGNORE,
                        ))
                        .id();
                    if crowned {
                        // The crown over the word, both on the one disc.
                        commands
                            .entity(chair)
                            .entry::<Node>()
                            .and_modify(|mut node| node.flex_direction = FlexDirection::Column);
                        commands.entity(chair).with_child((
                            Text::new(glyph::CROWN.to_string()),
                            icon_tf(self.kit.fonts, self.kit.m.text * 0.7),
                            TextColor(tokens::INK_ON_LIGHT),
                            Pickable::IGNORE,
                        ));
                    }
                    word
                } else {
                    commands
                        .spawn((
                            Text::new(
                                if self.crowned(at) {
                                    glyph::CROWN
                                } else {
                                    glyph::PERSON
                                }
                                .to_string(),
                            ),
                            icon_tf(self.kit.fonts, self.kit.m.text),
                            TextColor(tint),
                            Pickable::IGNORE,
                        ))
                        .id()
                };
                commands.entity(chair).add_child(words);
            }
            commands.entity(table).add_child(chair);
        }
    }
}

/// What lies on a table that shows no lines: what the players do there.
fn emblem(row: &KindRow) -> Option<char> {
    match row.packs {
        Some(Packs::Draft) => Some(glyph::LIBRARY),
        Some(Packs::Sealed) => Some(glyph::ZONES),
        Some(Packs::Chaos) => Some(glyph::DICE),
        None => (row.foes == Foes::Unknown).then_some(glyph::QUESTION_CIRCLE),
    }
}

/// A type's table, small enough for its tile.
pub(super) fn small(commands: &mut Commands, kit: Kit, kind: Kind, size: &Size) -> Entity {
    let shown = kind.row().shown;
    let sides = kind.sides(shown, kind.divisions(shown).first().copied().unwrap_or(2));
    table(commands, kit, kind, &sides, kind.row().crowned, size)
}

/// A table of this type with a chair for each of `sides`, without words.
pub(super) fn table(
    commands: &mut Commands,
    kit: Kit,
    kind: Kind,
    sides: &[u8],
    crowned: &[usize],
    size: &Size,
) -> Entity {
    let table = Table {
        kit,
        size,
        kind,
        sides,
        crowned,
        you: 0,
        walks: false,
    };
    let room = table.room(commands);
    let top = table.top(commands);
    commands.entity(room).add_child(top);
    table.lines(commands, room);
    if let Some(emblem) = emblem(kind.row()) {
        let node = table.middle(Vec2::splat(kit.m.scaled(size.top.y)));
        let lies = commands
            .spawn((node, Pickable::IGNORE))
            .with_child((
                Text::new(emblem.to_string()),
                icon_tf(kit.fonts, kit.m.scaled(size.top.y * 0.52)),
                TextColor(tokens::GOLD),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(room).add_child(lies);
    }
    table.chairs(commands, room, None);
    room
}

/// The table being made: its chairs, its lines, and on it the format, the
/// starting life and the modes.
pub(super) fn large(
    commands: &mut Commands,
    kit: Kit,
    state: &LobbyState,
    draft: &TableDraft,
    size: &Size,
) -> Entity {
    let sides = draft.sides();
    let crowned = draft.crowned();
    let table = Table {
        kit,
        size,
        kind: draft.kind,
        sides: &sides,
        crowned: &crowned,
        you: draft.you,
        walks: true,
    };
    let room = table.room(commands);
    let top = table.top(commands);
    let plane = draft.adds(TableMode::Planechase);
    if plane {
        let ground = commands
            .spawn((
                Drifts,
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        picture(commands, ground, PLANE, Color::WHITE, Some(drifted(0.)));
        commands.entity(top).add_child(ground);
    }
    commands.entity(room).add_child(top);
    table.lines(commands, room);
    let words = lies_on_it(commands, &table, state, draft, plane);
    commands.entity(room).add_child(words);
    table.chairs(commands, room, Some(Phrase::SeatYou.text(kit.lang())));
    room
}

/// The words in the table's middle, on a dark ground that ends the lines
/// under them.
fn lies_on_it(
    commands: &mut Commands,
    table: &Table<'_>,
    state: &LobbyState,
    draft: &TableDraft,
    plane: bool,
) -> Entity {
    let kit = table.kit;
    let top = table.size.top;
    let size = Vec2::new(table.px(top.x * 0.504), table.px(top.y * 0.74));
    let mut node = table.middle(size);
    node.flex_direction = FlexDirection::Column;
    node.border_radius = BorderRadius::all(px_fixed(tokens::RADIUS_PILL));
    let ground = if plane {
        Color::srgb(0.020, 0.040, 0.050)
    } else {
        Color::srgb(0.055, 0.150, 0.115)
    };
    let words = commands
        .spawn((
            node,
            BackgroundGradient::from(RadialGradient::new(
                UiPosition::CENTER,
                RadialGradientShape::FarthestSide,
                vec![
                    ColorStop::new(ground.with_alpha(0.96), percent(0)),
                    ColorStop::new(ground.with_alpha(0.90), percent(62)),
                    ColorStop::new(ground.with_alpha(0.), percent(100)),
                ],
            )),
            Pickable::IGNORE,
        ))
        .id();
    let formats = &draft.rules.formats;
    let name = match formats.as_slice() {
        [] if draft.mixed => Phrase::FormatMixed.text(kit.lang()).to_string(),
        [] => String::new(),
        [one, rest @ ..] => {
            let first = client_core::lobby::shelf::format_label(kit.lang(), &one.format);
            if rest.is_empty() {
                first
            } else {
                format!("{first} +{}", rest.len())
            }
        }
    };
    let caption = |commands: &mut Commands, text: &str| {
        controls::label(commands, kit, text, kit.m.small, tokens::MUTED)
    };
    if !name.is_empty() {
        let name = controls::label(commands, kit, &name, kit.m.small, tokens::INK);
        commands.entity(words).add_child(name);
    }
    let life = if values::valid(state, Field::TableLife) {
        draft.life.to_string()
    } else {
        "\u{2014}".to_owned()
    };
    let life = commands
        .spawn((
            Text::new(life),
            tf_bold(kit.fonts, kit.m.text * 2.1),
            TextColor(tokens::GOLD),
            bevy::text::LineHeight::RelativeToFont(1.05),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(words).add_child(life);
    if draft.adds(TableMode::FiveLands) {
        let lands = questions::lands(commands, kit, 13.);
        commands.entity(words).add_child(lands);
    } else if draft.kind.shares_life() {
        let team = caption(commands, Phrase::LifePerTeam.text(kit.lang()));
        commands.entity(words).add_child(team);
    }
    if let Some(life) = draft.crown_life() {
        // Whoever wears the crown starts with another number.
        let crown = commands
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: kit.m.px(4.),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_child((
                Text::new(glyph::CROWN.to_string()),
                icon_tf(kit.fonts, kit.m.small * 0.85),
                TextColor(tokens::GOLD),
                Pickable::IGNORE,
            ))
            .id();
        let life = controls::label(commands, kit, &life.to_string(), kit.m.small, tokens::GOLD);
        commands.entity(crown).add_child(life);
        commands.entity(words).add_child(crown);
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;
    use client_core::lobby::play::kinds::KINDS;

    #[test]
    fn no_two_chairs_share_a_place_and_all_stand_in_the_picture() {
        for size in [LARGE, PHONE, SMALL, TINY] {
            for row in &KINDS {
                let seats: Vec<usize> = if row.types.is_empty() {
                    vec![row.shown]
                } else {
                    row.kind.seats().collect()
                };
                for total in seats {
                    let at = |n| place(row.kind, n, total) * size.ring;
                    for one in 0..total {
                        let edge = at(one).abs() + size.seat * 0.5;
                        assert!(edge.x <= size.room.x * 0.5 && edge.y <= size.room.y * 0.5);
                        for two in 0..one {
                            assert!(at(one).distance(at(two)) > size.seat, "{:?}", row.kind);
                        }
                    }
                    assert!(at(0).y > 0., "the player sits nearest");
                }
            }
        }
    }

    #[test]
    fn the_plane_shows_only_what_the_picture_holds() {
        for tenth in 0..6000_u16 {
            let part = drifted(f32::from(tenth) * 0.1);
            assert!(part.min.cmpge(Vec2::ZERO).all() && part.max.cmple(PLANE_SIZE).all());
        }
    }

    fn walked(app: &mut App, to: &[Vec2]) {
        let old: Vec<Entity> = app
            .world_mut()
            .query_filtered::<Entity, With<Chair>>()
            .iter(app.world())
            .collect();
        for chair in old {
            app.world_mut().despawn(chair);
        }
        for (at, to) in to.iter().enumerate() {
            let on = UiTransform::from_translation(Val2::px(to.x, to.y));
            app.world_mut().spawn((Chair { at, to: *to }, on));
        }
    }

    fn drawn(app: &mut App, at: usize) -> (Vec2, f32) {
        app.world().resource::<Seating>().0[at..=at]
            .iter()
            .map(|shown| (shown.at, shown.size))
            .next()
            .expect("the chair")
    }

    #[test]
    fn a_chair_walks_to_its_new_place_and_a_new_one_grows_there() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<Seating>()
            .add_systems(Update, settle);
        walked(&mut app, &[Vec2::Y, Vec2::X * 100.]);
        app.update();
        assert_eq!(
            drawn(&mut app, 1),
            (Vec2::X * 100., 1.),
            "it stands at once"
        );
        walked(&mut app, &[Vec2::Y, Vec2::X * -100., Vec2::Y * -50.]);
        app.update();
        assert_eq!(drawn(&mut app, 1).0, Vec2::X * 100., "from where it stood");
        let frame = std::time::Duration::from_millis(16);
        let mut frames = 0;
        while drawn(&mut app, 1).0 != Vec2::X * -100. || drawn(&mut app, 2).1 < 1. {
            app.world_mut().resource_mut::<Time>().advance_by(frame);
            app.update();
            frames += 1;
            assert!(frames < 60, "it arrives");
        }
        assert!(frames > 8, "and is seen on its way");
        app.insert_resource(baylee_client_kit::motion::ReduceMotion(true));
        walked(&mut app, &[Vec2::Y]);
        app.update();
        walked(&mut app, &[Vec2::X]);
        app.update();
        assert_eq!(drawn(&mut app, 0).0, Vec2::X, "at once without motion");
    }
}
