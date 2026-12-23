//! The Ring's mark on the table: the emblem a seat's plate and chip carry from
//! the first temptation, shining as its level does, and the emblem that rises
//! out of it when the Ring tempts its player again (CR 701.54, docs/client.md
//! §"The Ring").
//!
//! How bright each level is and where the emblem is at what time are
//! [`ringsign`]'s; the picture is one small sheet of our own
//! (`art/baylee/table/ring`).

use super::HintSeat;
use baylee_client_core::ringsign::{self, Halo, Ledger, Pose, Sign};
use baylee_core::ids::PlayerId;
use bevy::asset::uuid_handle;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform, UiTransform, Val2};

/// The Ring's sheet: the ring, a soft round light, and the halo that is
/// brightest on the band and dark in the hole.
pub const PICTURE: Handle<Image> = uuid_handle!("01a2a33c-a7d9-74d6-bda9-1738eb24577c");
const RING: Rect = cell(0.0);
/// The soft round light, which the dungeon map lights its rooms with.
pub(in crate::hud) const LIGHT: Rect = cell(256.0);
const HALO: Rect = cell(512.0);

const fn cell(x: f32) -> Rect {
    Rect {
        min: Vec2::new(x, 0.0),
        max: Vec2::new(x + 256.0, 256.0),
    }
}

/// Under this size the widest light is left out: it would lie on the numbers
/// beside the emblem.
const FULL: f32 = 20.0;
/// The emblem in the air over this player's own plate and how far it rises,
/// and the same for another seat's and on a phone.
const OWN: [f32; 2] = [64.0, 62.0];
const OTHER: [f32; 2] = [48.0, 44.0];
/// A window with a side below this is a phone's.
const PHONE: f32 = 480.0;
/// The emblem's middle keeps this from every edge of the window, and with
/// less than [`HEADROOM`] over its mark it sinks instead of rising.
const EDGE: f32 = 44.0;
const HEADROOM: f32 = 100.0;
/// The gold of the plate's lit rim and of the sparks.
const RIM: Color = Color::srgb(1.0, 0.81, 0.43);
const SPARK: Color = Color::srgb(1.0, 0.89, 0.63);

/// Hangs the picture where every emblem looks for it.
pub fn hang_the_picture(images: Option<ResMut<Assets<Image>>>) {
    let painted = super::dungeonmap::art::ring();
    if images.is_some_and(|mut images| images.insert(PICTURE.id(), painted).is_err()) {
        warn!("the Ring's picture has no place");
    }
}

/// An emblem and the level it shines at.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Emblem(pub u8);

/// A seat's emblem, which the rising one starts from.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct RingMark {
    /// Whose Ring.
    pub player: PlayerId,
    /// Whether it stands on the players' strip and not at the seat's board.
    pub chip: bool,
}

/// The level beside a plate's emblem, which changes while the emblem is in
/// the air.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct RingNumber(pub PlayerId);

/// A plate whose rim is lit for its player's temptation.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Lit(pub PlayerId);

/// One emblem in the air over a seat's mark.
#[derive(Component)]
pub struct Growing {
    player: PlayerId,
    /// The mark's middle and size in interface pixels, kept while a rebuilt
    /// plate has not been laid out yet.
    at: Vec2,
    size: f32,
}

/// What an emblem in the air is made of.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum Piece {
    /// The band, whose gold goes from the old level's to the new one's.
    Band,
    /// A light of the level before, by its place in the stage.
    Old(usize),
    /// A light of the level now.
    New(usize),
    /// The thin circle.
    Circle,
    /// A spark, by its number.
    Spark(usize),
}

/// A picture `size` across round the middle of a box `inside` across.
fn centred(size: f32, inside: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px((inside - size) * 0.5),
        top: px((inside - size) * 0.5),
        width: px(size),
        height: px(size),
        ..default()
    }
}

fn picture(rect: Rect, color: Color) -> ImageNode {
    ImageNode {
        image: PICTURE,
        rect: Some(rect),
        color,
        image_mode: NodeImageMode::Stretch,
        ..default()
    }
}

fn band(tint: f32, alpha: f32) -> Color {
    Color::srgba(tint, tint, tint, alpha)
}

fn glow(halo: &Halo, alpha: f32) -> Color {
    let [r, g, b] = halo.colour;
    Color::srgba(r, g, b, alpha)
}

/// The Ring at `level`, `size` across. Its light reaches past the box it is
/// laid out in and moves nothing.
pub(super) fn emblem(commands: &mut Commands, level: u8, size: f32) -> Entity {
    let stage = ringsign::stage(level);
    let root = commands
        .spawn((
            Emblem(level),
            Node {
                width: px(size),
                height: px(size),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let lights = if size < FULL { 2 } else { 3 };
    for halo in stage.halos.iter().take(lights).flatten() {
        commands.spawn((
            picture(HALO, glow(halo, halo.alpha)),
            centred(size * halo.size, size),
            Pickable::IGNORE,
            ChildOf(root),
        ));
    }
    commands.spawn((
        picture(RING, band(stage.tint, stage.alpha)),
        centred(size, size),
        Pickable::IGNORE,
        ChildOf(root),
    ));
    root
}

/// `player`'s emblem, `size` across. A chip gives its parts their `margin`
/// each; a plate's item spaces them.
pub(super) fn mark(
    commands: &mut Commands,
    player: PlayerId,
    level: u8,
    size: f32,
    margin: Option<UiRect>,
) -> Entity {
    let mark = emblem(commands, level, size);
    let chip = margin.is_some();
    commands.entity(mark).insert(RingMark { player, chip });
    if let Some(margin) = margin {
        commands
            .entity(mark)
            .entry::<Node>()
            .and_modify(move |mut node| node.margin = margin);
    }
    mark
}

/// The bare emblem of the smallest bar, over the middle of its swatch, which
/// is `width` wide and stands in a row `height` tall.
pub(super) fn on_a_mark(
    commands: &mut Commands,
    player: PlayerId,
    level: u8,
    width: f32,
    height: f32,
) -> Entity {
    const SMALL: f32 = 10.0;
    let mark = mark(commands, player, level, SMALL, None);
    commands.entity(mark).insert(Node {
        position_type: PositionType::Absolute,
        left: px((width - SMALL) * 0.5),
        top: px((height * 0.55 - SMALL) * 0.5),
        width: px(SMALL),
        height: px(SMALL),
        ..default()
    });
    mark
}

/// The four stages in a row on a dark inlay, those reached shining and joined
/// by a thin line: what the sheet and a bearer's preview show over the words.
pub(super) fn row(commands: &mut Commands, level: u8, scale: f32) -> Entity {
    let inlay = commands
        .spawn((
            Node {
                width: percent(100),
                height: px(ROW * scale),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px(APART * scale),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(super::palette::PARCHMENT_INK.with_alpha(0.94)),
            Pickable::IGNORE,
        ))
        .id();
    let long = 3.0 * (SIZE + APART) * scale;
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: percent(50),
            top: percent(50),
            width: px(long),
            height: px(1),
            margin: UiRect::left(px(-0.5 * long)),
            ..default()
        },
        BackgroundColor(super::palette::BRASS.with_alpha(0.45)),
        Pickable::IGNORE,
        ChildOf(inlay),
    ));
    for stage in 1..=4 {
        let shown = if stage <= level { stage } else { 0 };
        let emblem = emblem(commands, shown, SIZE * scale);
        commands.entity(inlay).add_child(emblem);
    }
    inlay
}

/// How tall [`row`] is, how large its emblems are and how far apart.
pub(super) const ROW: f32 = 44.0;
const SIZE: f32 = 28.0;
const APART: f32 = 20.0;

/// How large [`row`] is drawn where `width` is all it gets, the light round
/// its first and last emblem included.
pub(super) fn row_scale(width: f32) -> f32 {
    (width / (5.0 * SIZE + 3.0 * APART)).clamp(0.0, 1.0)
}

/// What decides how the sign looks, besides the sign.
#[derive(SystemParam)]
pub struct Around<'w, 's> {
    time: Res<'w, Time>,
    prefs: Option<Res<'w, crate::prefs::Prefs>>,
    windows: Query<'w, 's, &'static Window>,
    ui: Option<Res<'w, UiScale>>,
    parents: Query<'w, 's, &'static ChildOf>,
    plates: Query<'w, 's, (), With<HintSeat>>,
}

type Marks<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static RingMark,
        &'static ComputedNode,
        &'static UiGlobalTransform,
        &'static mut Visibility,
    ),
    Without<Growing>,
>;
type Pieces<'w, 's> = Query<
    'w,
    's,
    (
        &'static Piece,
        &'static mut UiTransform,
        Option<&'static mut ImageNode>,
        Option<&'static mut BackgroundColor>,
        Option<&'static mut BorderColor>,
    ),
    Without<Growing>,
>;

/// Shows each temptation on its seat: the emblem rises out of the mark at the
/// seat's board and comes back brighter, and every plate of that seat lights
/// its rim. Where nothing may move the rim is the whole sign.
///
/// The emblem in the air is a root of its own over the mark's measured place,
/// because the plate it leaves is rebuilt by the very number that changed and
/// clips what stands past its line. It moves by its transform alone, so
/// nothing is laid out again on the way.
#[allow(clippy::too_many_arguments)] // a Bevy system: the marks, the plates and what flies
pub fn show_the_temptation(
    mut commands: Commands,
    mut duel: ResMut<crate::Duel>,
    around: Around,
    mut marks: Marks,
    mut numbers: Query<(&RingNumber, &mut Text)>,
    mut growing: Query<(Entity, &mut Growing, &mut Node, &mut UiTransform, &Children)>,
    mut pieces: Pieces,
    mut lit: Query<(Entity, &Lit, &mut Outline)>,
) {
    if duel.ring_signs.is_empty() && growing.is_empty() && lit.is_empty() {
        return;
    }
    // The clock is read by nobody else, so the table is not told of it.
    let duel = duel.bypass_change_detection();
    duel.ring_signs.tick(around.time.delta_secs());
    let still = around.prefs.as_ref().is_some_and(|p| p.all().reduce_motion);
    let signs = &duel.ring_signs;
    let pose = |seat| signs.of(seat).and_then(Sign::pose).filter(|_| !still);

    let places = places(&marks, signs);
    for (entity, mark, _, _, mut shown) in &mut marks {
        let plays = places
            .iter()
            .any(|(player, chip, ..)| (*player, *chip) == (mark.player, mark.chip));
        shown.set_if_neq(if plays && pose(mark.player).is_some() {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
        // Its plate's rim, or its own where it stands on none.
        let plate = std::iter::once(entity)
            .chain(around.parents.iter_ancestors(entity))
            .find(|at| around.plates.contains(*at))
            .unwrap_or(entity);
        let light = signs.of(mark.player).map_or(0.0, |sign| sign.rim(still));
        if light > 0.0 && !lit.contains(plate) {
            commands
                .entity(plate)
                .try_insert((Lit(mark.player), rim(light)));
        }
    }
    for (plate, of, mut outline) in &mut lit {
        let light = signs.of(of.0).map_or(0.0, |sign| sign.rim(still));
        if light > 0.0 {
            outline.set_if_neq(rim(light));
        } else {
            commands.entity(plate).remove::<(Lit, Outline)>();
        }
    }
    say_the_levels(&mut numbers, signs, still);

    let window = super::scale::window_space(&around.windows, around.ui.as_deref())
        .unwrap_or(Vec2::new(1280.0, 720.0));
    let me = duel.view.as_ref().map(|view| view.seat);
    for (entity, mut ring, mut node, mut transform, children) in &mut growing {
        let Some((pose, sign)) = pose(ring.player).zip(signs.of(ring.player)) else {
            commands.entity(entity).despawn();
            continue;
        };
        if let Some((.., at, size)) = places.iter().find(|(player, ..)| *player == ring.player) {
            (ring.at, ring.size) = (*at, *size);
        }
        let (to, big) = flight(ring.at, window, me == Some(ring.player));
        node.set_if_neq(over(ring.at, big));
        *transform = moved(pose, to, ring.size / big);
        for child in children {
            let Ok((piece, mut at, image, ground, edge)) = pieces.get_mut(*child) else {
                continue;
            };
            let ink = piece.ink(pose, *sign);
            if let Piece::Spark(number) = piece {
                at.translation = drift(*number, pose, big);
            }
            piece.draw(ink, image, ground, edge);
        }
    }
    for sign in signs.signs() {
        let place = places.iter().find(|(player, ..)| *player == sign.seat);
        let (Some(pose), Some((.., at, size))) = (pose(sign.seat), place) else {
            continue;
        };
        if growing.iter().any(|(_, ring, ..)| ring.player == sign.seat) {
            continue;
        }
        let (to, big) = flight(*at, window, me == Some(sign.seat));
        let root = commands
            .spawn((
                Growing {
                    player: sign.seat,
                    at: *at,
                    size: *size,
                },
                crate::table::DuelStage,
                over(*at, big),
                moved(pose, to, size / big),
                Pickable::IGNORE,
                ZIndex(2),
            ))
            .id();
        rising(&mut commands, root, pose, *sign, big);
    }
}

/// Where a seat's emblem starts from: whose, whether it is the chip's, its
/// middle and its size in interface pixels.
type Place = (PlayerId, bool, Vec2, f32);

/// The mark that plays for every tempted seat: the one at its board, or the
/// chip's where no board has one.
fn places(marks: &Marks, signs: &Ledger) -> Vec<Place> {
    let mut places: Vec<Place> = Vec::new();
    for (_, mark, node, at, _) in marks {
        let scale = node.inverse_scale_factor;
        if signs.of(mark.player).is_none() || node.size().cmple(Vec2::ZERO).any() {
            continue;
        }
        let place = (
            mark.player,
            mark.chip,
            at.translation * scale,
            node.size().x * scale,
        );
        match places
            .iter_mut()
            .find(|(player, ..)| *player == mark.player)
        {
            Some(old) if old.1 && !mark.chip => *old = place,
            Some(_) => {}
            None => places.push(place),
        }
    }
    places
}

/// Changes the number beside a mark while its emblem is in the air.
fn say_the_levels(numbers: &mut Query<(&RingNumber, &mut Text)>, signs: &Ledger, still: bool) {
    for (number, mut text) in numbers {
        let Some(sign) = signs.of(number.0) else {
            continue;
        };
        let level = sign.levels[usize::from(!sign.before(still))];
        let said = if level == 0 {
            String::new()
        } else {
            level.to_string()
        };
        if text.0 != said {
            text.0 = said;
        }
    }
}

fn rim(alpha: f32) -> Outline {
    Outline::new(px(1.5), px(0), RIM.with_alpha(alpha))
}

/// Where the emblem over `mark` goes and how large it is there.
fn flight(mark: Vec2, window: Vec2, own: bool) -> (Vec2, f32) {
    let [big, rise] = if own && window.min_element() >= PHONE {
        OWN
    } else {
        OTHER
    };
    let rise = if mark.y < HEADROOM { rise } else { -rise };
    let edge = Vec2::splat(EDGE).min(window * 0.5);
    let to = (mark + Vec2::new(0.0, rise)).clamp(edge, window - edge);
    (to - mark, big)
}

/// The emblem's box at its full size, over its mark.
fn over(mark: Vec2, big: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(mark.x - big * 0.5),
        top: px(mark.y - big * 0.5),
        width: px(big),
        height: px(big),
        ..default()
    }
}

fn moved(pose: Pose, to: Vec2, small: f32) -> UiTransform {
    let at = to * pose.risen;
    UiTransform {
        translation: Val2::px(at.x, at.y),
        scale: Vec2::splat(small + (1.0 - small) * pose.risen),
        ..default()
    }
}

/// Where a spark is, from the emblem's middle: it drifts outwards.
#[allow(clippy::cast_precision_loss)] // six sparks
fn drift(number: usize, pose: Pose, big: f32) -> Val2 {
    let turn = std::f32::consts::TAU * (number as f32 + 0.35) / ringsign::SPARKS as f32;
    let far = (40.0 + 26.0 * pose.out) * big / OWN[0];
    let at = Vec2::from_angle(turn) * far;
    Val2::px(at.x, at.y)
}

impl Piece {
    /// Inks it where it is drawn. Every node of the interface has a ground
    /// and an edge, also the ones that are pictures.
    fn draw(
        self,
        ink: Color,
        image: Option<Mut<ImageNode>>,
        ground: Option<Mut<BackgroundColor>>,
        edge: Option<Mut<BorderColor>>,
    ) {
        match self {
            Self::Spark(_) => {
                if let Some(mut ground) = ground {
                    ground.0 = ink;
                }
            }
            Self::Circle => {
                if let Some(mut edge) = edge {
                    *edge = BorderColor::all(ink);
                }
            }
            Self::Band | Self::Old(_) | Self::New(_) => {
                if let Some(mut image) = image {
                    image.color = ink;
                }
            }
        }
    }

    /// Its colour now.
    fn ink(self, pose: Pose, sign: Sign) -> Color {
        let [old, new] = sign.levels.map(ringsign::stage);
        let between = |from: f32, to: f32| from + (to - from) * pose.new;
        // Brighter in the air than at rest, and the widest light only there.
        let light = |halo: Option<Halo>, place: usize, share: f32| {
            halo.map_or(Color::NONE, |halo| {
                let wide = if place == 2 { pose.risen } else { 1.0 };
                glow(&halo, halo.alpha * share * wide * (1.0 + 0.25 * pose.risen))
            })
        };
        match self {
            Self::Band => band(between(old.tint, new.tint), between(old.alpha, new.alpha)),
            Self::Old(place) => light(old.halos[place], place, 1.0 - pose.new),
            Self::New(place) => light(new.halos[place], place, pose.new),
            Self::Circle => RIM.with_alpha(0.4 * pose.risen),
            Self::Spark(_) => SPARK.with_alpha((1.0 - pose.out) * pose.risen),
        }
    }
}

/// Builds the emblem in the air, `big` across, as it is at `pose`.
fn rising(commands: &mut Commands, root: Entity, pose: Pose, sign: Sign, big: f32) {
    let lights = sign.levels.map(|level| ringsign::stage(level).halos);
    for (place, piece) in (0..3).flat_map(|at| [(at, Piece::Old(at)), (at, Piece::New(at))]) {
        let which = usize::from(matches!(piece, Piece::New(_)));
        if let Some(halo) = lights[which][place] {
            commands.spawn((
                piece,
                picture(HALO, piece.ink(pose, sign)),
                centred(big * halo.size, big),
                Pickable::IGNORE,
                ChildOf(root),
            ));
        }
    }
    commands.spawn((
        Piece::Circle,
        Node {
            border: UiRect::all(px(1.5)),
            border_radius: BorderRadius::MAX,
            ..centred(big * 1.9, big)
        },
        BorderColor::all(Piece::Circle.ink(pose, sign)),
        Pickable::IGNORE,
        ChildOf(root),
    ));
    for number in 0..ringsign::SPARKS {
        let size = [2.4, 3.6, 2.8, 4.4, 3.2, 4.0][number % 6];
        let spark = Piece::Spark(number);
        commands.spawn((
            spark,
            Node {
                border_radius: BorderRadius::MAX,
                ..centred(size, big)
            },
            UiTransform::from_translation(drift(number, pose, big)),
            BackgroundColor(spark.ink(pose, sign)),
            Pickable::IGNORE,
            ChildOf(root),
        ));
    }
    commands.spawn((
        Piece::Band,
        picture(RING, Piece::Band.ink(pose, sign)),
        centred(big, big),
        Pickable::IGNORE,
        ChildOf(root),
    ));
}

#[cfg(test)]
mod tests;
