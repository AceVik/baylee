//! A seat's plate at its mat's edge, its steps at the band's right end, and
//! the turn number in the dial. Ink stays upright while its anchors follow
//! the table projection, including opposing seats.
//!
//! # The plate (the owner's requests of 08.10.2026)
//!
//! *"Make it cleaner … and move it closer to the table edge (the mat's outer
//! edge / the table rim, per arrangement). Clicking it means targeting that
//! player … NO camera control from this plate."* The plate is the seat's
//! name between matching portrait and life discs, its hand, library, graveyard, exile and
//! counters on the second. Its floating mana hangs on the battlefield-facing
//! edge in a separate strip (`client_core::seatplate`, which the players'
//! strip reads too). A crown stands before the monarch's name and an ∞ after
//! a hand no maximum size applies to.
//!
//! **Where.** Flush with the seat's battlefield: on the mat's drawn edge on
//! the hearth side, at the seat's own left corner ([`plate_on`]), sliding
//! along that edge only where the window, the HUD's corners, the strips and
//! the hand, another seat's place or a plate already placed are in the way.
//! The steps went to the band's right end, so the middle of the table is the
//! dial's.
//!
//! **The plate is one control.** Everything written on it is
//! `Pickable::IGNORE`, so the plate itself is what the pointer hovers and
//! presses (a label that took the hover would leave the plate cold under the
//! pointer). It is a [`PlateTab`], not a `PlayerTab`: a press chooses the
//! seat while a question can target it and otherwise does nothing — the
//! players' strip is where the camera is moved from.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_client_core::seatplate::{Detail, SeatPlate};
use bevy::ecs::system::SystemParam;

/// The plate's width at scale 1, step L.
const PLATE_W: f32 = 298.0;
/// Its padding: across, and above and below.
const PLATE_PAD_X: f32 = 4.0;
const PLATE_PAD_Y: f32 = 8.0;
/// Its two lines' heights and gap.
const LINE_1: f32 = 22.0;
const LINE_2: f32 = 17.0;
const LINE_GAP: f32 = 2.0;
/// The seat colour's spine down the plate's left edge, as on its chip.
const PLATE_SPINE: f32 = 3.0;

const HEADER_H: f32 = 2.0 * PLATE_PAD_Y + LINE_1 + LINE_GAP + LINE_2;
const HEADER_W: f32 = PLATE_W;
const SOCKET: f32 = HEADER_H - 2.0;
/// Floating mana never changes this box or its collision geometry.
const PLATE_SIZE: Vec2 = Vec2::new(PLATE_W, HEADER_H);
/// The steps' panel: its height across the band and its length along it.
const TRACK_W: f32 = 60.0;
const TRACK_H: f32 = 520.0;

/// Minimum clear space around the identity and phase groups.
const BAND_GAP: f32 = 32.0;

/// The plate's ground: the players' strip's blue hour, so a seat's chip and
/// its plate read as one thing in two places.
const PLATE_GROUND: Color = Color::srgba(0.075, 0.115, 0.165, 0.90);
/// Its rim at rest: the chip's.
const PLATE_RIM: Color = crate::hud::ledge::players::RIM;

/// Which part of the seat's band carries this piece of its information.
#[derive(Component, Clone, Copy, Debug)]
pub enum Panel {
    /// The plate: name, life and details, at the seat's own left.
    Identity,
    /// The twelve steps, at the band's right end.
    Phases,
    /// One numeral inside the central compass.
    Turn,
    /// Rules emblems owned by this seat, centered horizontally along its
    /// battlefield rim on the same horizontal row, height, and scale as
    /// [`Self::Identity`].
    Emblems {
        /// Logical width of the emblem plaque before scaling.
        width: f32,
        /// Logical height of the emblem plaque before scaling (matches
        /// [`HEADER_H`], the nameplate height).
        height: f32,
    },
}

impl Panel {
    /// The panel's size before scaling, in logical pixels.
    pub fn size(self) -> Vec2 {
        match self {
            Self::Identity => PLATE_SIZE,
            Self::Turn => Vec2::new(TURN_CELL * 3.0, TURN_EM * 1.2),
            Self::Phases => Vec2::new(TRACK_H, TRACK_W),
            Self::Emblems { width, height } => Vec2::new(width, height),
        }
    }
}

/// Marker on a seat's centered emblem strip along its battlefield rim (the
/// owning seat is carried by the sibling [`SeatBar`] component).
#[derive(Component, Clone, Copy, Debug)]
pub struct EmblemStrip;

/// Marker on one emblem entry inside an [`EmblemStrip`] (the representative
/// emblem object id is carried by the sibling [`crate::hud::ChoicePreview`]).
#[derive(Component, Clone, Copy, Debug)]
pub struct EmblemBadge;

/// How a node of a seat's plate clips while the plate reads level.
///
/// Bevy clips a node to its *unturned* rectangle moved to where it is
/// (`bevy_ui::update::update_clipping`), and a plate along a side seat's
/// edge is turned most of a quarter: the clip lay across it, and every
/// letter of the name, the life and the counts was cut to a sliver (report
/// 04, "the opponents' player details look quite broken"). So a plate clips
/// only while it is level or upside down, where the two rectangles are one;
/// turned any other way it lets its contents run, which the plate's own
/// size keeps them inside but for a very long name ([`clip_only_level`]).
#[derive(Component, Clone, Copy, Debug)]
pub struct TurnedClip(pub Overflow);

/// Whether a turn this far leaves a node's clip rectangle where its drawing
/// is: level, or a half turn.
fn clips_true(tilt: f32) -> bool {
    tilt.sin().abs() < 0.02
}

/// [`TurnedClip`]: every plate or emblem-strip node clips as it was built
/// while its strip reads level, and not at all while it is turned.
#[allow(clippy::type_complexity)] // plate and emblem strip share the exact same turned-clip rule
pub fn clip_only_level(
    plates: Query<(Entity, &UiTransform), Or<(With<PlateTab>, With<EmblemStrip>)>>,
    children: Query<&Children>,
    mut nodes: Query<(&mut Node, &TurnedClip)>,
) {
    for (plate, turn) in &plates {
        let level = clips_true(turn.rotation.as_radians());
        for id in std::iter::once(plate).chain(children.iter_descendants(plate)) {
            if let Ok((mut node, clip)) = nodes.get_mut(id) {
                let want = if level { clip.0 } else { Overflow::visible() };
                if node.overflow != want {
                    node.overflow = want;
                }
            }
        }
    }
}

/// A seat's plate: a press chooses that seat while a question can target
/// it, and does nothing otherwise (no camera, by the owner's word).
#[derive(Component, Clone, Copy, Debug)]
pub struct PlateTab {
    /// The seat.
    pub player: PlayerId,
}

/// The letters remain upright; their centres and scale follow the table.
///
/// Every write is guarded on what the node already holds, through the
/// `Mut`s themselves: a `Node` merely borrowed mutably reads as changed, and
/// a changed `Node` relays out the whole UI — which this did for every panel
/// on every frame of a table at rest
/// (`docs/dev/perf-baseline.md`, 08.10.2026).
pub(super) fn place(
    duel: &Duel,
    lens: Option<&crate::table::Lens>,
    (player, panel, step): (PlayerId, Panel, f32),
    node: &mut Mut<Node>,
    turn: &mut Mut<UiTransform>,
) {
    let Some((corner, tilt, scale, mat_above)) = pose_facing(duel, lens, player, panel, step)
    else {
        if node.display != Display::None {
            node.display = Display::None;
        }
        return;
    };
    if node.display != Display::Flex {
        node.display = Display::Flex;
    }
    // The steps' names stand on the side away from the battlefield, the
    // tiles on the side that meets it: below the names on my own band,
    // above them on a band whose mat is above it on the screen (the owner,
    // 08.10.2026: the opponent's labels under its bar, mirrored to mine).
    if matches!(panel, Panel::Identity) {
        let flow = if mat_above {
            FlexDirection::RowReverse
        } else {
            FlexDirection::Row
        };
        if node.flex_direction != flow {
            node.flex_direction = flow;
        }
    } else if matches!(panel, Panel::Phases) {
        let flow = if mat_above {
            FlexDirection::ColumnReverse
        } else {
            FlexDirection::Column
        };
        if node.flex_direction != flow {
            node.flex_direction = flow;
        }
    }
    if node.left != px(corner.x) {
        node.left = px(corner.x);
    }
    if node.top != px(corner.y) {
        node.top = px(corner.y);
    }
    let rotation = Rot2::radians(tilt);
    if turn.rotation != rotation {
        turn.rotation = rotation;
    }
    if turn.scale != Vec2::splat(scale) {
        turn.scale = Vec2::splat(scale);
    }
}

/// Where one of `player`'s panels stands — its box's top-left, turn and
/// scale — or `None` where it is not drawn (a tear running, no shelf on
/// screen, or under the hand zone). `step` is the text step's factor, which
/// the plate is drawn at.
pub fn pose(
    duel: &Duel,
    lens: Option<&crate::table::Lens>,
    player: PlayerId,
    panel: Panel,
    step: f32,
) -> Option<(Vec2, f32, f32)> {
    pose_facing(duel, lens, player, panel, step).map(|(at, tilt, scale, _)| (at, tilt, scale))
}

/// [`pose`], and whether the seat's battlefield lies above the panel as it
/// is drawn (the steps turn their names to the other side).
fn pose_facing(
    duel: &Duel,
    lens: Option<&crate::table::Lens>,
    player: PlayerId,
    panel: Panel,
    step: f32,
) -> Option<(Vec2, f32, f32, bool)> {
    // Ink pinned to a band of felt that is tearing would jump stage by
    // stage ahead of its mat: the bars stand down for the second it takes,
    // and come back on the docked table.
    if duel.tear.is_some() {
        return None;
    }
    let lens = lens?;
    if matches!(panel, Panel::Turn) {
        if !crate::dial::stands(duel) {
            return None;
        }
        // The number's size rule (DESIGN-v7 §3.4): a share of the dial's
        // drawn diameter, floored at 16 px and capped at 40, so a turn past
        // 100 reads at eight seats and does not shout on a visit.
        let middle = lens.project(Vec2::ZERO)?;
        let across = crate::dial::dial_px(lens, crate::dial::settled_scale(duel))?;
        return Some((
            middle - panel.size() * 0.5,
            0.0,
            baylee_client_core::dial::number_px(across) / TURN_EM,
            false,
        ));
    }
    let layout = duel.layout.as_ref()?;
    let slot = layout.shown(player)?;
    // The seat's own band, projected: the strip along the rim nearest the
    // middle of the table, taken from the model so the ink and `Shelf` — the
    // density probe and the tiny-overview fallback — describe one rectangle.
    if matches!(panel, Panel::Identity) {
        let top = hand_top(duel, lens);
        return clearance::plate_placed(
            layout,
            lens,
            player,
            (step, top),
            duel.emperor().is_some(),
        )
        .map(|(at, tilt, scale)| (at, tilt, scale, slot.facing.cos() < 0.0));
    }
    if let Panel::Emblems { width, height } = panel {
        let top = hand_top(duel, lens);
        return emblems_on(
            duel,
            layout,
            lens,
            player,
            Vec2::new(width, height),
            (step, top),
        )
        .map(|(at, tilt, scale)| (at, tilt, scale, false));
    }
    let corners = lens.corners(slot.ledge_corners())?;
    let (at, tilt, scale, mat_above) = steps_on(slot, lens, corners)?;
    (!under_the_hand(at, panel.size(), tilt, scale, hand_top(duel, lens)))
        .then_some((at, tilt, scale, mat_above))
}

/// Where a seat's emblem strip stands: centered horizontally above its
/// battlefield along the exact same [`MatEdge`], at [`BAND_AIR`] off the rim
/// and at the same height and scale as [`Panel::Identity`]. When a narrow
/// window brings the nameplate (plus active clock) or phase bar near centre,
/// the strip clamps into the free gap between them so nothing overlaps.
pub fn emblems_on(
    duel: &Duel,
    layout: &baylee_client_core::layout::TableLayout,
    lens: &crate::table::Lens,
    player: PlayerId,
    size: Vec2,
    (step, hand_top): (f32, f32),
) -> Option<(Vec2, f32, f32)> {
    let slot = layout.shown(player)?;
    let corners = lens.corners(slot.ledge_corners())?;
    let (_, _, band_scale) = pose_on(corners, Panel::Identity);
    let mut scale = band_scale * step;
    let edge = mat_edge(slot, lens)?;
    let tilt = upright(edge.along.y.atan2(edge.along.x));
    let edge_len = edge.left.distance(edge.right);
    if edge_len <= 1.0 {
        return None;
    }

    // Reserve room for the seat's own nameplate (and active decision clock,
    // if ticking) on the `edge.left` side, and its phase bar on the
    // `edge.right` side.
    let gap = 12.0 * scale;
    let mut left_bound = 0.0f32;
    if let Some((plate_at, plate_tilt, plate_scale)) =
        plate_on(layout, lens, player, (step, hand_top))
    {
        let quad = drawn_quad(plate_at, PLATE_SIZE, plate_tilt, plate_scale);
        let far = quad
            .iter()
            .map(|p| (*p - edge.left).dot(edge.along))
            .fold(0.0f32, f32::max);
        let clock_extra = if duel.seat_clocks.label(player).is_some() {
            100.0 * plate_scale
        } else {
            0.0
        };
        left_bound = (far + clock_extra + gap).max(0.0);
    }

    let mut right_bound = edge_len;
    if let Some((steps_at, steps_tilt, steps_scale, _)) = steps_on(slot, lens, corners) {
        let quad = drawn_quad(steps_at, Panel::Phases.size(), steps_tilt, steps_scale);
        let near = quad
            .iter()
            .map(|p| (*p - edge.left).dot(edge.along))
            .fold(edge_len, f32::min);
        right_bound = (near - gap).min(edge_len);
    }

    let avail = (right_bound - left_bound).max(0.0);
    if avail > 1.0 && size.x * scale > avail {
        scale *= avail / (size.x * scale);
    }
    let half = size * scale * 0.5;
    let center_d = edge_len * 0.5;
    let min_d = left_bound + half.x;
    let max_d = right_bound - half.x;
    let d = if min_d <= max_d {
        center_d.clamp(min_d, max_d)
    } else if avail > 1.0 {
        f32::midpoint(left_bound, right_bound)
    } else {
        center_d
    };
    let middle = edge.left + edge.along * d + edge.away * (half.y + BAND_AIR);
    let at = middle - size * 0.5;
    (!under_the_hand(at, size, tilt, scale, hand_top)).then_some((at, tilt, scale))
}

/// Where the hand zone's top edge stands in the lens's window: the zone's
/// whole height on a laptop, and on a phone what of it the hand drawer has
/// open (`hand_drawer::drop_at`) — shut, only the actions bar is left there.
pub fn hand_top(duel: &Duel, lens: &crate::table::Lens) -> f32 {
    let window = lens.window();
    let phone = baylee_client_core::tableview::TableFrame::of(window.x, window.y)
        == baylee_client_core::tableview::TableFrame::Phone;
    let drop = crate::hud::hand_drawer::hand_drop(duel, phone);
    window.y - (crate::hud::HAND_ZONE_H - drop)
}

/// The plate's pose: flush with the seat's battlefield — its edge on the
/// mat's drawn edge on the hearth side, its end at the mat's corner on the
/// seat's own left (the owner, 08.10.2026: *"right at the edge of the
/// player's battlefield (flush)"*), in every arrangement, at every scale and
/// turn. It stands outside the mat, so it covers none of the seat's cards or
/// their badges.
///
/// Where the corner place is not clear — out of the window, on a corner the
/// HUD stands in ([`clear_of_the_hud`]), under the strips and the hand, or on
/// another seat's place — the plate slides along the same edge towards the
/// mat's middle, a quarter of its width at a time, and stays flush. None of
/// those clear: not drawn (a visit that put the seat under the hand).
pub fn plate_on(
    layout: &baylee_client_core::layout::TableLayout,
    lens: &crate::table::Lens,
    player: PlayerId,
    (step, hand_top): (f32, f32),
) -> Option<(Vec2, f32, f32)> {
    clearance::plate_placed(layout, lens, player, (step, hand_top), false)
}

mod clearance;

/// Between the battlefield's drawn edge and what hangs on it — the plate's
/// edge and the steps' tiles alike, one constant for both (the owner,
/// 08.10.2026: *"the plate's bottom line and the phases bar's bottom line at
/// the same distance from the battlefield"*): a hairline, so they read as
/// touching and the mat's rim is not painted over.
pub const BAND_AIR: f32 = 1.0;

/// The battlefield's edge on the hearth side, as [`mat_edge`] finds it.
#[derive(Clone, Copy, Debug)]
pub struct MatEdge {
    /// The drawn corner on the seat's own left.
    pub left: Vec2,
    /// The drawn corner on the seat's own right.
    pub right: Vec2,
    /// Along the edge, towards the seat's right.
    pub along: Vec2,
    /// Square to the edge, away from the battlefield (towards the hearth).
    pub away: Vec2,
}

/// The battlefield's edge on the hearth side, as drawn: its two corners,
/// the direction along the edge (towards the seat's right) and the one away
/// from the battlefield (towards the hearth).
///
/// The battlefield is the framed field of lanes, which the shelf (the band
/// the seat's ink is written on) borders on the hearth side. Its edge is
/// taken where `mat.wesl` draws it, not where the layout's shelf ends: the
/// shader crops the field at `MAT_SHELF_DEPTH` of the seat's own units.
/// The edge runs the drawn mat's whole width (`MAT_MARGIN` past the playing
/// extent at each end), projected through `lens`. Both endpoints must be
/// in front of the camera.
pub fn mat_edge(
    slot: &baylee_client_core::layout::SeatSlot,
    lens: &crate::table::Lens,
) -> Option<MatEdge> {
    use baylee_client_core::tabletop::{MAT_MARGIN, MAT_SHELF_DEPTH};
    let towards = Vec2::new(slot.facing.sin(), slot.facing.cos());
    let side = Vec2::new(slot.facing.cos(), -slot.facing.sin());
    let reach = if baylee_client_core::layout::LEDGE_IS_OUTER {
        -1.0
    } else {
        1.0
    };
    // The drawn mat's half depth, and its shelf as the shader cuts it.
    let half_depth = slot.half_extent.y + MAT_MARGIN * slot.scale;
    let shelf = MAT_SHELF_DEPTH * slot.scale;
    let line = slot.center + towards * (reach * (half_depth - shelf));
    let out = side * (slot.half_extent.x + MAT_MARGIN * slot.scale);
    let left = lens.project(line - out)?;
    let right = lens.project(line + out)?;
    // A point on the shelf, to know which side of the line the hearth is.
    let hearth = lens.project(line + towards * (reach * shelf * 0.5))?;
    let along = (right - left).normalize_or_zero();
    // Square to the edge, on the side away from the field: under
    // perspective the mat's own depth axis leans, and a plate set off
    // along it would stand into the field at one end.
    let normal = Vec2::new(-along.y, along.x);
    let away = if normal.dot(hearth - left.midpoint(right)) < 0.0 {
        -normal
    } else {
        normal
    };
    Some(MatEdge {
        left,
        right,
        along,
        away,
    })
}

/// The steps' pose: the tiles' edge [`BAND_AIR`] off the battlefield's
/// drawn edge, as the plate's is, and the panel's end on the seat's right
/// at the battlefield's corner there (the owner, 08.10.2026: *"the phases
/// bar's right edge on the same line as the battlefield's right edge"* —
/// for a seat across the table that corner is on the screen's left). At the
/// band's scale, turned with the edge and folded upright; and whether the
/// battlefield lies above the panel as drawn, which turns its names to the
/// other side ([`place`]).
pub fn steps_on(
    slot: &baylee_client_core::layout::SeatSlot,
    lens: &crate::table::Lens,
    corners: [Vec2; 4],
) -> Option<(Vec2, f32, f32, bool)> {
    let (_, _, scale) = pose_on(corners, Panel::Identity);
    let edge = mat_edge(slot, lens)?;
    let size = Panel::Phases.size();
    let tilt = upright(edge.along.y.atan2(edge.along.x));
    let half = size * scale * 0.5;
    let middle = edge.right - edge.along * half.x + edge.away * (half.y + BAND_AIR);
    // `away` as the turned panel sees it: pointing up its own box, the
    // battlefield is below it.
    let mat_above = (Rot2::radians(-tilt) * edge.away).y > 0.0;
    Some((middle - size * 0.5, tilt, scale, mat_above))
}

/// The four corners a box posed like this is drawn at: `corner` is the
/// top-left of the un-rotated box and `size` its size before `scale`; the
/// turn and the scale are about the box's own middle.
pub fn drawn_quad(corner: Vec2, size: Vec2, tilt: f32, scale: f32) -> [Vec2; 4] {
    let middle = corner + size * 0.5;
    let half = size * scale * 0.5;
    let spin = Rot2::radians(tilt);
    [
        middle + spin * Vec2::new(-half.x, -half.y),
        middle + spin * Vec2::new(half.x, -half.y),
        middle + spin * Vec2::new(half.x, half.y),
        middle + spin * Vec2::new(-half.x, half.y),
    ]
}

/// Whether a drawn quad lies inside the window and clear of what the HUD
/// stands over the table: the two top corners (the arrangement pill and the
/// report button, with the square beside it) and the strips and the hand
/// along the bottom (the hand zone's top is `hand_top`). Bars are drawn
/// under the HUD (`GlobalZIndex(-1)`), so a plate there would be read
/// half-covered.
pub fn clear_of_the_hud(quad: &[Vec2; 4], window: Vec2, hand_top: f32) -> bool {
    const MARGIN: f32 = crate::hud::EDGE;
    let inside = quad.iter().all(|p| {
        p.x >= MARGIN
            && p.x <= window.x - MARGIN
            && p.y >= MARGIN
            && p.y <= hand_top - crate::hud::STRIPS_H
    });
    inside
        && crate::hud::hud_corners(window)
            .iter()
            .all(|corner| !overlaps(quad, &rect_quad(*corner)))
}

/// A rectangle's corners, round the loop.
fn rect_quad(rect: Rect) -> [Vec2; 4] {
    [
        rect.min,
        Vec2::new(rect.max.x, rect.min.y),
        rect.max,
        Vec2::new(rect.min.x, rect.max.y),
    ]
}

/// Whether two convex quads overlap: a separating-axis test on their edges'
/// normals.
pub fn overlaps(a: &[Vec2; 4], b: &[Vec2; 4]) -> bool {
    let span = |points: &[Vec2; 4], axis: Vec2| {
        points
            .iter()
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), p| {
                (lo.min(p.dot(axis)), hi.max(p.dot(axis)))
            })
    };
    let apart = |shape: &[Vec2; 4]| {
        (0..4).any(|i| {
            let edge = shape[(i + 1) % 4] - shape[i];
            let axis = Vec2::new(-edge.y, edge.x);
            let (a0, a1) = span(a, axis);
            let (b0, b1) = span(b, axis);
            a1 < b0 || b1 < a0
        })
    };
    !(apart(a) || apart(b))
}

/// Whether a drawn quad covers any other seat's place — its mat and its piles,
/// as the camera draws them.
fn on_another_seat(
    quad: &[Vec2; 4],
    layout: &baylee_client_core::layout::TableLayout,
    player: PlayerId,
    lens: &crate::table::Lens,
) -> bool {
    layout
        .on_felt()
        .filter(|other| other.player != player)
        .any(|other| {
            let (sin, cos) = other.facing.sin_cos();
            // Out to the mat as it is drawn, `MAT_MARGIN` past the playing
            // extent, which is where its band and the ink on it stand too.
            let half = other.footprint()
                + Vec2::splat(baylee_client_core::tabletop::MAT_MARGIN * other.scale);
            let at = |sx: f32, sy: f32| {
                let local = half * Vec2::new(sx, sy);
                other.footprint_center()
                    + Vec2::new(
                        cos.mul_add(local.x, sin * local.y),
                        (-sin).mul_add(local.x, cos * local.y),
                    )
            };
            lens.corners([at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)])
                .is_some_and(|place| overlaps(quad, &place))
        })
}

/// Where one panel sits on a seat's projected band, and how big.
///
/// Split out of [`place`] because it is the whole of the arithmetic and none
/// of the Bevy: `corners` is
/// [`SeatSlot::ledge_corners`](baylee_client_core::layout::SeatSlot::ledge_corners)'
/// loop already run through [`crate::table::Lens`], in the order that model
/// promises — the two on the rim first, then the two that meet the lane
/// behind it.
///
/// Returns the **top-left of the un-rotated box**, which is what a `Node`'s
/// `left`/`top` want, together with the turn and the scale
/// [`UiTransform`] applies about the box's own middle. The identity is at
/// the band's left end (the plate's last resort, [`plate_on`]) and the steps
/// at its right end (the owner, 08.10.2026: *"further to the right
/// corner"*), which leaves the middle to the dial.
pub fn pose_on(corners: [Vec2; 4], panel: Panel) -> (Vec2, f32, f32) {
    let [near_a, near_b, far_b, far_a] = corners;
    // Preserve the owner's left/right order, even for the opposing seat.
    // Only the text rotation is folded upright below.
    let end_a = near_a.midpoint(far_a);
    let end_b = near_b.midpoint(far_b);
    let (left, right) = (end_a, end_b);
    let axis = (right - left).normalize_or_zero();
    let width = left.distance(right);
    let depth = near_a.midpoint(near_b).distance(far_a.midpoint(far_b));
    // A shared scale keeps identity and phases separated as the band narrows.
    let scale = (width / (HEADER_W + TRACK_H + BAND_GAP * 3.0))
        .min(depth * 0.85 / HEADER_H.max(TRACK_W))
        .min(1.0);
    let middle = match panel {
        Panel::Identity => left + axis * (HEADER_W * scale * 0.5 + BAND_GAP * scale),
        Panel::Turn | Panel::Emblems { .. } => left.midpoint(right),
        Panel::Phases => right - axis * (TRACK_H * scale * 0.5 + BAND_GAP * scale),
    };
    (
        middle - panel.size() * 0.5,
        upright(axis.y.atan2(axis.x)),
        scale.max(0.0),
    )
}

/// An angle folded into a half-turn, so ink is never drawn upside-down: the
/// seat across the table has its band turned 180° and its ink the right way
/// up.
fn upright(angle: f32) -> f32 {
    if angle > std::f32::consts::FRAC_PI_2 {
        angle - std::f32::consts::PI
    } else if angle < -std::f32::consts::FRAC_PI_2 {
        angle + std::f32::consts::PI
    } else {
        angle
    }
}

/// Whether any of a box posed like this lies under the hand zone (#303) or
/// the strips standing on it.
///
/// `corner` is the top-left of the un-rotated box and `size` its size before
/// `scale`, which is what [`pose_on`] hands over; the turn and the scale are
/// about the box's own middle.
///
/// The bars stand under the whole HUD (`GlobalZIndex(-1)`), and the hand
/// zone's skirt is a veil over the table and not a lid on it
/// (`hud::hand::spawn_hand_zone`'s own note). So a bar the camera has put
/// behind the hand is read through it: aimed at an opponent, the camera
/// stands over the local seat's own mat, and that seat's name, life and
/// phases showed faintly under the cards. The felt under the veil is meant
/// to be seen; ink is not, because it is the one thing there that reads as
/// writing, and the seat's name and life are on the players' strip above the
/// bar anyway. A box any part of which would be covered is not drawn at all,
/// since half a name is worse than none.
pub fn under_the_hand(corner: Vec2, size: Vec2, tilt: f32, scale: f32, hand_top: f32) -> bool {
    let (sin, cos) = tilt.sin_cos();
    let half = size * scale * 0.5;
    let reach = sin.abs().mul_add(half.x, cos.abs() * half.y);
    corner.y + size.y * 0.5 + reach > hand_top
}

/// Where `player`'s plate is drawn this frame, for whatever stands beside
/// it (the decision clock's lane, 08.10.2026): read it rather than
/// repeating the plate's placement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlateBeside {
    /// The plate's four drawn corners: its top-left, top-right,
    /// bottom-right and bottom-left as it reads.
    pub quad: [Vec2; 4],
    /// Its turn, radians, as its `UiTransform` has it.
    pub tilt: f32,
    /// Its scale (the band's and the text step's), as its `UiTransform`
    /// has it.
    pub scale: f32,
    /// Along the mat's edge towards the seat's right: the plate's free
    /// side, since it hangs at the mat's left corner and slides right.
    pub along: Vec2,
    /// Square to the mat's edge, away from the battlefield.
    pub away: Vec2,
}

/// [`PlateBeside`] for `player` in `duel` through `lens` at text step
/// `step`, or `None` where the plate is not drawn.
pub fn plate_beside(
    duel: &Duel,
    lens: &crate::table::Lens,
    player: PlayerId,
    step: f32,
) -> Option<PlateBeside> {
    let (corner, tilt, scale) = pose(duel, Some(lens), player, Panel::Identity, step)?;
    let slot = duel.layout.as_ref()?.shown(player)?;
    let edge = mat_edge(slot, lens)?;
    Some(PlateBeside {
        quad: drawn_quad(corner, PLATE_SIZE, tilt, scale),
        tilt,
        scale,
        along: edge.along,
        away: edge.away,
    })
}

/// Screen-space centre of the life value on `player`'s plate, wherever the
/// plate stands: what an attack's arrow points at.
pub fn life_anchor(
    duel: &Duel,
    player: PlayerId,
    lens: &crate::table::Lens,
    step: f32,
) -> Option<Vec2> {
    let (corner, angle, scale, mirrored) =
        pose_facing(duel, Some(lens), player, Panel::Identity, step)?;
    let size = PLATE_SIZE;
    let centre = corner + size * 0.5;
    let life = Vec2::new(
        if mirrored {
            HEADER_H * 0.5
        } else {
            PLATE_W - HEADER_H * 0.5
        },
        HEADER_H * 0.5,
    );
    Some(centre + Rot2::radians(angle) * (life - size * 0.5) * scale)
}

fn frame(commands: &mut Commands, root: Entity, player: PlayerId, panel: Panel) -> Entity {
    let size = panel.size();
    let entity = commands
        .spawn((
            SeatBar {
                player,
                placed: None,
            },
            panel,
            UiTransform::default(),
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                width: px(size.x),
                height: px(size.y),
                // One direction for both panels: the band runs along the rim
                // and everything written on it runs with it.
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceEvenly,
                border: UiRect::ZERO,
                border_radius: BorderRadius::all(px(2)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor::all(palette::DOCK_EDGE.with_alpha(0.35)),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(root).add_child(entity);
    entity
}

/// Optional resources used to draw emblem thumbnails and localized names on
/// [`EmblemStrip`]; `Default` leaves them absent for headless tests without
/// texture or text stores.
#[derive(Default)]
pub(super) struct EmblemArt<'a> {
    pub(super) textures: Option<&'a mut crate::textures::CardTextures>,
    pub(super) assets: Option<&'a AssetServer>,
    pub(super) texts: Option<&'a crate::cardtext::CardTexts>,
}

/// Width of each badge when a seat controls two or more distinct emblems.
const EMBLEM_SLOT_W: f32 = 188.0;
/// Gap between emblem badges inside one [`EmblemStrip`].
const EMBLEM_GAP: f32 = 6.0;

#[allow(clippy::too_many_arguments)] // reuses the existing typed seat cells
pub(super) fn spawn(
    commands: &mut Commands,
    root: Entity,
    lang: Lang,
    reader: Option<PlayerId>,
    view: &PlayerView,
    statics: Option<&GameStatic>,
    seat: &SeatView,
    roles: (SeatRole, Option<baylee_core::preset::Role>),
    ai: Option<crate::participant_names::AiSign<'_>>,
    compact: bool,
    attackable: bool,
    orders: &PhaseOrders,
    fonts: &UiFonts,
    emblem_art: &mut EmblemArt<'_>,
) {
    spawn_identity(
        commands, root, lang, reader, view, statics, seat, roles, ai, fonts, compact, attackable,
    );
    spawn_emblems(commands, root, lang, view, statics, seat, fonts, emblem_art);
    spawn_phases(commands, root, lang, view, seat, orders, fonts);
}

/// A seat's centered emblem strip: sits horizontally centered above its
/// battlefield on the exact same row, height ([`HEADER_H`]), and scale as the
/// nameplate ([`Panel::Identity`]). One emblem uses the nameplate's exact
/// width ([`HEADER_W`]); multiple distinct emblems share a compact horizontal
/// strip, and identical emblems stack with a `×N` multiplier.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // one flat UI build for the emblem strip
fn spawn_emblems(
    commands: &mut Commands,
    root: Entity,
    lang: Lang,
    view: &PlayerView,
    statics: Option<&GameStatic>,
    seat: &SeatView,
    fonts: &UiFonts,
    emblem_art: &mut EmblemArt<'_>,
) {
    let emblems = baylee_client_core::board::emblems_of(view, seat.player);
    if emblems.is_empty() {
        return;
    }

    // Group identical emblems (same source name) in first-seen order so two
    // copies of the same emblem display cleanly as "×2" instead of duplicating.
    let mut groups: Vec<(&baylee_view::PublicObject, usize)> = Vec::new();
    for emblem in emblems {
        if let Some((_, count)) = groups
            .iter_mut()
            .find(|(rep, _)| rep.name == emblem.name && rep.rules == emblem.rules)
        {
            *count += 1;
        } else {
            groups.push((emblem, 1));
        }
    }

    #[allow(clippy::cast_precision_loss)] // a handful of emblems per seat
    let width = if groups.len() == 1 {
        HEADER_W
    } else {
        groups.len() as f32 * EMBLEM_SLOT_W + (groups.len() - 1) as f32 * EMBLEM_GAP
    };
    let strip = frame(
        commands,
        root,
        seat.player,
        Panel::Emblems {
            width,
            height: HEADER_H,
        },
    );
    commands.entity(strip).insert((
        EmblemStrip,
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            width: px(width),
            height: px(HEADER_H),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Stretch,
            column_gap: px(EMBLEM_GAP),
            ..default()
        },
        BackgroundColor(Color::NONE),
        BorderColor::all(Color::NONE),
        Pickable::IGNORE,
    ));

    for (emblem, count) in groups {
        let art = baylee_client_core::board::art_in(
            emblem,
            baylee_client_core::images::ArtSize::Small,
            crate::cardart::registry(),
            view,
        );
        let title = emblem_art.texts.map_or_else(
            || emblem.name.to_string(),
            |t| crate::face::name_in(emblem, view, t, lang),
        );
        let heading = if count > 1 {
            format!("{title} \u{00d7}{count}")
        } else {
            title
        };

        let badge = commands
            .spawn((
                EmblemBadge,
                crate::hud::ChoicePreview { object: emblem.id },
                Pickable::default(),
                bevy::picking::hover::PickingInteraction::default(),
                Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    min_width: px(0),
                    height: px(HEADER_H),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Stretch,
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(5)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                TurnedClip(Overflow::clip()),
                BackgroundColor(PLATE_GROUND),
                BorderColor::all(PLATE_RIM),
                palette::elevation_plate(),
            ))
            .id();

        let spine = commands
            .spawn((
                Node {
                    width: px(PLATE_SPINE),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(palette::CANDLE),
                Pickable::IGNORE,
            ))
            .id();

        let content = commands
            .spawn((
                Node {
                    flex_grow: 1.0,
                    min_width: px(0),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: px(8),
                    padding: UiRect::axes(px(8), px(5)),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();

        let thumb = commands
            .spawn((
                Node {
                    width: px(34),
                    height: px(45),
                    flex_shrink: 0.0,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(3)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                TurnedClip(Overflow::clip()),
                BackgroundColor(Color::srgba(0.14, 0.12, 0.08, 0.95)),
                BorderColor::all(palette::CANDLE.with_alpha(0.55)),
                Pickable::IGNORE,
            ))
            .id();

        let mut drew_art = false;
        if let (Some(key), Some(statics), Some(textures), Some(assets)) = (
            art,
            statics,
            emblem_art.textures.as_deref_mut(),
            emblem_art.assets,
        ) {
            let handle = textures.get(key, statics, assets);
            if textures.has_arrived(key) {
                let image = commands
                    .spawn((
                        ImageNode::new(handle),
                        Node {
                            width: percent(100),
                            height: percent(100),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .id();
                commands.entity(thumb).add_child(image);
                drew_art = true;
            }
        }
        if !drew_art {
            let placeholder = commands
                .spawn((
                    Text::new(glyph::MEDAL.to_string()),
                    icon_tf(fonts, 16.0),
                    TextColor(palette::CANDLE),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(thumb).add_child(placeholder);
        }

        let labels = commands
            .spawn((
                Node {
                    flex_grow: 1.0,
                    min_width: px(0),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    row_gap: px(LINE_GAP),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();

        let name_node = commands
            .spawn((
                Text::new(heading),
                tf_bold(fonts, 13.0),
                TextColor(palette::DIALOG_INK),
                TextLayout::linebreak(bevy::text::LineBreak::NoWrap),
                Node {
                    flex_shrink: 1.0,
                    min_width: px(0),
                    overflow: Overflow::clip_x(),
                    ..default()
                },
                TurnedClip(Overflow::clip_x()),
                Pickable::IGNORE,
            ))
            .id();

        let sub_row = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: px(4),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let medal = commands
            .spawn((
                Text::new(glyph::MEDAL.to_string()),
                icon_tf(fonts, 10.0),
                TextColor(palette::CANDLE),
                Pickable::IGNORE,
            ))
            .id();
        let sub_text = commands
            .spawn((
                Text::new("Emblem"),
                tf(fonts, 11.0),
                TextColor(palette::LEDGE_SOFT),
                TextLayout::linebreak(bevy::text::LineBreak::NoWrap),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(sub_row).add_children(&[medal, sub_text]);
        commands.entity(labels).add_children(&[name_node, sub_row]);
        commands.entity(content).add_children(&[thumb, labels]);
        commands.entity(badge).add_children(&[spine, content]);
        commands.entity(strip).add_child(badge);
    }
}

/// The plate's hint: what it says, and an AI player's badge read out.
fn plate_hint(
    plate: &SeatPlate,
    lang: Lang,
    called: &str,
    ai: Option<crate::participant_names::AiSign<'_>>,
) -> String {
    let words = |name: &str| plate.describe(lang, name);
    ai.map_or_else(|| words(called), |ai| ai.hint(called, lang, words))
}

/// The mirrored plate with an optional row of floating mana.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // one plate, one flat build
fn spawn_identity(
    commands: &mut Commands,
    root: Entity,
    lang: Lang,
    reader: Option<PlayerId>,
    view: &PlayerView,
    statics: Option<&GameStatic>,
    seat: &SeatView,
    (role, card): (SeatRole, Option<baylee_core::preset::Role>),
    ai: Option<crate::participant_names::AiSign<'_>>,
    fonts: &UiFonts,
    compact: bool,
    attackable: bool,
) {
    let Some(plate) = SeatPlate::of(view, seat.player) else {
        return;
    };
    let size = PLATE_SIZE;
    let called = super::called(lang, reader, statics, seat.player, role);
    let labelled = super::with_role(lang, called.clone(), card, view, seat.player);
    let labelled = super::emperor_hint(view, reader, lang, seat.player, labelled);
    let identity = frame(commands, root, seat.player, Panel::Identity);
    commands.entity(identity).insert((
        PlateTab {
            player: seat.player,
        },
        crate::hud::Hint(plate_hint(&plate, lang, &labelled, ai)),
        crate::hud::HintSeat(seat.player),
        crate::shellkit::pointer::Clickable,
        // The plate is the one thing here the pointer may land on.
        Pickable::default(),
        bevy::picking::hover::PickingInteraction::default(),
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            width: px(size.x),
            height: px(size.y),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::FlexStart,
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(HEADER_H * 0.5)),
            ..default()
        },
        BackgroundColor(Color::NONE),
        BorderColor::all(Color::NONE),
        palette::elevation_plate(),
    ));
    let lost = plate.lost;
    let away = role == baylee_client_core::board::SeatRole::Away;
    let ink = if lost {
        palette::DEAD
    } else if away {
        palette::LEDGE_DEAD
    } else {
        palette::DIALOG_INK
    };
    let soft = if lost || away {
        ink
    } else {
        palette::LEDGE_SOFT
    };
    let socket = if view.table.and_then(|table| table.emperor).is_some() {
        formation_badge(commands, fonts, view.seat, seat.player, lost)
    } else {
        crate::rank_art::table::portrait_socket(
            commands,
            fonts,
            seat.player,
            crate::hud::ledge::players::portrait_of(statics, seat.player)
                .filter(|_| ai.is_none())
                .as_deref(),
            SOCKET,
            lost || away,
            ai.map_or(glyph::PERSON, |ai| crate::aibadge::glyph(ai.kind)),
        )
    };
    let edge = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(SOCKET - 2.0),
                left: percent(40),
                right: percent(40),
                height: px(2),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(if lost {
                palette::DEAD
            } else {
                seat_colour(view.seat, statics, seat.player)
            }),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(identity).add_child(edge);

    let column = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                min_width: px(0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                row_gap: px(LINE_GAP),
                padding: UiRect::axes(px(PLATE_PAD_X), px(PLATE_PAD_Y)),
                overflow: Overflow::clip_x(),
                ..default()
            },
            TurnedClip(Overflow::clip_x()),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(identity).add_children(&[socket, column]);
    let kind = ai.map(|ai| ai.kind);
    let first = plate_first_line(
        commands,
        fonts,
        &plate,
        seat,
        view,
        &called,
        role,
        kind,
        ink,
        compact,
        (lang, card),
    );
    let life = plate_life(commands, fonts, &plate, ink, compact);
    crate::rank_art::table::portrait_frame(commands, life, seat.player, SOCKET);
    commands.entity(identity).add_child(life);
    commands.entity(column).add_child(first);
    if !lost && !compact {
        let second = plate_details(commands, fonts, &plate, ink, soft);
        commands.entity(column).add_child(second);
    }
    let mut pool = pool::Strip::default();
    if !lost {
        pool.show(commands, fonts, identity, seat.player, plate.pool);
    }
    commands.entity(identity).insert(pool);
    crate::rank_art::table::surface(commands, identity, seat.player, SOCKET, 0.);
    top_lines(commands, identity, seat.player);
    if attackable {
        attack_mark(commands, fonts, identity);
    }
}

// Keep the role in the portrait socket, clear of the monarch's own
// crown beside the name. The two shields match their emperor's field.
fn formation_badge(
    commands: &mut Commands,
    fonts: &UiFonts,
    viewer: PlayerId,
    player: PlayerId,
    lost: bool,
) -> Entity {
    let emperor = baylee_view::EmperorTable::emperor(player);
    let crown = player == emperor;
    let ally = baylee_view::EmperorTable::emperor(viewer) == emperor;
    let (ground, rim) = if lost {
        (PLATE_GROUND, palette::DEAD)
    } else if ally {
        (Color::srgb(0.04, 0.26, 0.28), Color::srgb(0.50, 0.92, 0.86))
    } else {
        (Color::srgb(0.37, 0.10, 0.13), Color::srgb(1.0, 0.65, 0.56))
    };
    let mark = if crown { glyph::CROWN } else { glyph::SHIELD };
    let ink = if crown && !lost {
        Color::srgb(1., 0.84, 0.38)
    } else {
        rim
    };
    let icon = plate_icon(commands, fonts, mark, 34., ink, ());
    let disc = commands
        .spawn((
            Node {
                width: px(SOCKET),
                height: px(SOCKET),
                flex_shrink: 0.,
                border: UiRect::all(px(3)),
                border_radius: BorderRadius::MAX,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BorderColor::all(ink),
            BackgroundColor(ground),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(disc).add_child(icon);
    disc
}

fn attack_mark(commands: &mut Commands, fonts: &UiFonts, identity: Entity) {
    let gold = Color::srgb(1., 0.83, 0.32);
    let target = plate_icon(commands, fonts, glyph::BULLSEYE, 38., gold, ());
    let rim = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(-5),
                right: px(-5),
                top: px(-5),
                bottom: px(-5),
                border: UiRect::all(px(5)),
                border_radius: BorderRadius::MAX,
                justify_content: JustifyContent::FlexEnd,
                align_items: AlignItems::Center,
                ..default()
            },
            BorderColor::all(gold),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(target).insert(Node {
        position_type: PositionType::Absolute,
        right: px(-54),
        ..default()
    });
    commands.entity(rim).add_child(target);
    commands.entity(identity).add_child(rim);
}

/// The turn's and the wait's lines along a plate's top edge, as on the chip.
fn top_lines(commands: &mut Commands, plate: Entity, player: PlayerId) {
    for kind in [crate::hud::TagKind::Turn, crate::hud::TagKind::Priority] {
        let line = commands
            .spawn(crate::hud::ledge::players::line(player, kind, true))
            .id();
        commands.entity(plate).add_child(line);
    }
}

/// The plate's first line with crown, mark and name.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // one line, one flat build
fn plate_first_line(
    commands: &mut Commands,
    fonts: &UiFonts,
    plate: &SeatPlate,
    seat: &SeatView,
    view: &PlayerView,
    called: &str,
    role: baylee_client_core::board::SeatRole,
    ai: Option<baylee_client_core::aiplayers::AiKind>,
    ink: Color,
    compact: bool,
    (lang, card): (Lang, Option<baylee_core::preset::Role>),
) -> Entity {
    let line = commands
        .spawn((
            Node {
                height: px(if compact {
                    LINE_1 + LINE_GAP + LINE_2
                } else {
                    LINE_1
                }),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px(5),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let mut parts = Vec::new();
    if plate.monarch {
        parts.push(plate_icon(
            commands,
            fonts,
            glyph::CROWN,
            12.0,
            palette::CANDLE,
            PlateMark {
                player: plate.player,
                kind: PlateMarkKind::Crown,
            },
        ));
    }
    if plate.initiative {
        parts.push(plate_icon(
            commands,
            fonts,
            glyph::COMPASS,
            12.0,
            palette::CANDLE,
            PlateMark {
                player: plate.player,
                kind: PlateMarkKind::Initiative,
            },
        ));
    }
    let profile = glyph::mcp_roster_profile(called);
    let mark = if plate.lost {
        Some(glyph::SKULL)
    } else if role == baylee_client_core::board::SeatRole::Away {
        Some(glyph::AWAY)
    } else if glyph::model_seat(called) {
        Some(glyph::AI_MODEL)
    } else if let Some(kind) = ai {
        // An AI player wears its kind's mark where a house chair wears
        // the robot (`aibadge`), its badge read out in the plate's hint.
        Some(crate::aibadge::glyph(kind))
    } else if role == baylee_client_core::board::SeatRole::House {
        Some(glyph::HOUSE)
    } else {
        None
    };
    // At overview scale the portrait already identifies an AI. Leave room
    // for the differentiating number in names like "Solide 3" and "Solide 4".
    if let Some(mark) = mark
        && (!compact || plate.lost || role == SeatRole::Away || mark == glyph::AI_MODEL)
    {
        parts.push(plate_icon(
            commands,
            fonts,
            mark,
            10.0,
            palette::LEDGE_SOFT,
            (),
        ));
    }
    let rest_name_ink = if seat.player == view.seat {
        palette::ACTIVE
    } else {
        ink
    };
    let name_ink = if plate.lost {
        ink
    } else if view.is_active(seat.player) {
        palette::CANDLE
    } else {
        rest_name_ink
    };
    let (display_name, _) =
        crate::rank_art::table::name_parts(profile.as_ref().map_or(called, |(_, name)| name));
    let display_name = if view.archenemy().is_some() {
        display_name
    } else {
        let display_name = super::with_role(lang, display_name, card, view, seat.player);
        if compact {
            display_name
        } else {
            super::emperor_name(view, lang, seat.player, display_name)
        }
    };
    let name_entity = commands
        .spawn((
            baylee_client_kit::elide::ElideText::new(&display_name),
            Text::new(display_name),
            tf_bold(fonts, if compact { 26. } else { 15. }),
            TextColor(name_ink),
            TextLayout::linebreak(bevy::text::LineBreak::NoWrap),
            // The name gives way, and has to be told to: a `NoWrap`
            // text's automatic minimum is the whole string.
            Node {
                flex_shrink: 1.0,
                min_width: px(0),
                overflow: Overflow::clip_x(),
                ..default()
            },
            TurnedClip(Overflow::clip_x()),
            Pickable::IGNORE,
        ))
        .id();
    if !plate.lost {
        commands.entity(name_entity).insert(SeatNameInk {
            player: seat.player,
            rest: rest_name_ink,
        });
    }
    parts.push(name_entity);
    commands.entity(line).add_children(&parts);
    line
}

/// The plate's life: a heart and the number, both in danger at five.
fn plate_life(
    commands: &mut Commands,
    fonts: &UiFonts,
    plate: &SeatPlate,
    ink: Color,
    compact: bool,
) -> Entity {
    let low = plate.life <= 5;
    let life = SeatLifeText {
        player: plate.player,
        rest_ink: ink,
        compact,
    };
    commands
        .spawn((
            LifeCell {
                player: plate.player,
            },
            Node {
                width: px(SOCKET),
                height: px(SOCKET),
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(Color::NONE),
            Pickable::IGNORE,
            children![
                (
                    SeatLifeHeart {
                        player: plate.player,
                    },
                    Text::new(
                        if plate.lost {
                            glyph::SKULL
                        } else {
                            glyph::HEART
                        }
                        .to_string()
                    ),
                    icon_tf(fonts, 8.0),
                    bevy::text::LineHeight::Px(9.0),
                    TextColor(if low {
                        palette::DANGER
                    } else {
                        palette::LEDGE_SOFT
                    }),
                    Pickable::IGNORE,
                ),
                (
                    life,
                    Text::new(plate.life.to_string()),
                    tf_bold(fonts, life.size(plate.life)),
                    bevy::text::LineHeight::Px(if compact { 30. } else { 19. }),
                    TextLayout::linebreak(bevy::text::LineBreak::NoWrap),
                    TextColor(if low { palette::DANGER } else { ink }),
                    Pickable::IGNORE,
                ),
            ],
        ))
        .id()
}

/// One of the things a plate says only sometimes, marked for
/// `/state.plates` and the tests: the crown, the ∞, the pool's line.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct PlateMark {
    /// Whose plate it stands on.
    pub player: PlayerId,
    /// Which.
    pub kind: PlateMarkKind,
}

/// What a [`PlateMark`] marks.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlateMarkKind {
    /// The crown before the monarch's name.
    Crown,
    /// The compass before the name of the player who has the initiative.
    Initiative,
    /// The ∞ beside a hand no maximum size applies to.
    Unlimited,
    /// The detached strip of mana floating in the seat's pool.
    Pool,
}

/// An icon on the plate, pointer-transparent, with whatever marker it wears.
fn plate_icon(
    commands: &mut Commands,
    fonts: &UiFonts,
    mark: char,
    size: f32,
    ink: Color,
    marker: impl Bundle,
) -> Entity {
    commands
        .spawn((
            Text::new(mark.to_string()),
            table_icon_tf(fonts, mark, size),
            TextColor(ink),
            Node {
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
            marker,
        ))
        .id()
}

/// The glyph a detail is drawn with: the audited zone set for the four
/// zones (`client_core::tableicons`), and the counters' own. `None` for the
/// Ring, whose mark is a picture of ours ([`ringmark`](crate::hud::ringmark)).
pub const fn detail_glyph(detail: Detail) -> Option<char> {
    use baylee_client_core::tableicons::{ENERGY, POISON, ZONES};
    Some(match detail {
        Detail::Hand { .. } => ZONES[0],
        Detail::Library(_) => ZONES[1],
        Detail::Graveyard(_) => ZONES[2],
        Detail::Exile(_) => ZONES[3],
        Detail::Poison(_) => POISON,
        Detail::Energy(_) => ENERGY,
        Detail::Rad(_) => 'R',
        Detail::Experience(_) => 'X',
        Detail::Named(_) => 'C',
        Detail::Speed(_) => 'S',
        Detail::Commander(_) => glyph::COMMANDER_DAMAGE,
        Detail::Ring(_) => return None,
    })
}

/// The plate's second line: an icon and a number per detail.
fn plate_details(
    commands: &mut Commands,
    fonts: &UiFonts,
    plate: &SeatPlate,
    ink: Color,
    soft: Color,
) -> Entity {
    let details = plate.on_the_line();
    let line = commands
        .spawn((
            Node {
                height: px(LINE_2),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceEvenly,
                column_gap: px(match details.len() {
                    0..=5 => 6,
                    6 | 7 => 2,
                    _ => 1,
                }),
                overflow: Overflow::clip_x(),
                ..default()
            },
            TurnedClip(Overflow::clip_x()),
            Pickable::IGNORE,
        ))
        .id();
    for detail in &details {
        let loud = if detail.dangerous() {
            palette::DANGER
        } else {
            ink
        };
        let group = commands
            .spawn((
                Node {
                    flex_shrink: 0.0,
                    align_items: AlignItems::Center,
                    column_gap: px(if details.len() > 5 { 1 } else { 3 }),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let size = if details.len() > 5 { 8.0 } else { 10.0 };
        let icon = if let Some(mark) = detail_glyph(*detail) {
            let ink = if detail.dangerous() { loud } else { soft };
            plate_icon(commands, fonts, mark, size, ink, ())
        } else {
            let level = plate
                .ring
                .map_or(0, baylee_client_core::seatplate::Ring::level);
            crate::hud::ringmark::mark(commands, plate.player, level, size * 1.6, None)
        };
        let number = commands
            .spawn((
                Text::new(detail.number()),
                tf(fonts, if details.len() > 5 { 9.0 } else { 11.5 }),
                TextColor(loud),
                Pickable::IGNORE,
            ))
            .id();
        if matches!(detail, Detail::Ring(_)) {
            commands
                .entity(number)
                .insert(crate::hud::ringmark::RingNumber(plate.player));
        }
        if let Some(kind) = BaseDetail::from_detail(*detail) {
            commands.entity(number).insert(SeatDetailText {
                player: plate.player,
                kind,
            });
        }
        commands.entity(group).add_children(&[icon, number]);
        if let Detail::Hand {
            unlimited: true, ..
        } = detail
        {
            let infinity = plate_icon(
                commands,
                fonts,
                glyph::INFINITY,
                10.0,
                palette::CANDLE,
                PlateMark {
                    player: plate.player,
                    kind: PlateMarkKind::Unlimited,
                },
            );
            commands.entity(group).add_child(infinity);
        }
        commands.entity(line).add_child(group);
    }
    line
}

#[allow(clippy::too_many_arguments)]
fn spawn_phases(
    commands: &mut Commands,
    root: Entity,
    lang: Lang,
    view: &PlayerView,
    seat: &SeatView,
    orders: &PhaseOrders,
    fonts: &UiFonts,
) {
    let track = frame(commands, root, seat.player, Panel::Phases);
    commands.entity(track).insert(Node {
        display: Display::None,
        position_type: PositionType::Absolute,
        width: px(TRACK_H),
        height: px(TRACK_W),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        // The tiles at the end that meets the battlefield, whichever way
        // `place` turns the column.
        justify_content: JustifyContent::FlexEnd,
        row_gap: px(6),
        ..default()
    });
    let current = RailRow::current(view.phase, view.step);
    let caption = spawn_phase_caption(
        commands,
        fonts,
        lang,
        current,
        seat.player,
        view.is_active(seat.player),
    );
    if baylee_client_core::planeworld::plane(view).is_some() {
        commands.entity(caption).insert(plane_ground());
        if !view.is_active(seat.player) {
            commands
                .entity(caption)
                .insert(TextColor(palette::DOCK_INK));
        }
    }
    let timeline = commands
        .spawn((
            Node {
                width: percent(100),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(track).add_children(&[caption, timeline]);
    let side = if baylee_client_core::decision::shares_turn(view, seat.player, view.seat) {
        RailSide::Mine
    } else {
        RailSide::Theirs
    };
    for phase in baylee_client_core::automation::RAIL_PHASES {
        let group = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: px(1),
                    ..default()
                },
                BackgroundColor(palette::DOCK_GROUND.with_alpha(0.65)),
                Pickable::IGNORE,
            ))
            .id();
        for row in phase.rows().iter().copied() {
            let tile = spawn_tile(
                commands,
                fonts,
                Density::Full,
                38.0,
                TileState {
                    player: seat.player,
                    side,
                    row,
                    stop: orders.stop(side, row),
                    live: row.grants_priority(),
                    now: row == current,
                    gold: view.is_active(seat.player),
                    selected: orders.selected() == Some((side, row)),
                    lost: seat.has_lost(),
                },
            );
            commands.entity(tile).insert(PhaseHint {
                player: seat.player,
                row,
            });
            commands.entity(tile).insert(Node {
                width: px(38),
                height: px(34),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                row_gap: px(2),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(3)),
                ..default()
            });
            commands.entity(group).add_child(tile);
        }
        commands.entity(timeline).add_child(group);
    }
}

fn spawn_phase_caption(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    current: RailRow,
    player: PlayerId,
    active: bool,
) -> Entity {
    commands
        .spawn((
            PhaseCaption {
                player,
                current,
                lang,
            },
            Text::new(current.name().text(lang)),
            tf_bold(fonts, 12.0),
            TextColor(if active {
                palette::CANDLE
            } else {
                palette::DOCK_INK.with_alpha(0.45)
            }),
            Pickable::IGNORE,
        ))
        .id()
}

mod pool;
pub use pool::{PoolMount, Strip as PoolStrip};

/// Tags a phase tile with its seat and rail row, so hovering it can name the step.
#[derive(Component)]
pub struct PhaseHint {
    player: PlayerId,
    row: RailRow,
}

/// Step caption drawn beside a seat's phase tiles and updated in place as steps advance.
#[derive(Component)]
pub struct PhaseCaption {
    /// The seat the caption belongs to.
    pub player: PlayerId,
    /// The rail row the caption names.
    pub current: RailRow,
    /// The language the caption is written in.
    pub lang: Lang,
}

/// Seat name text eased toward `palette::CANDLE` while that seat is active.
#[derive(Component, Clone, Copy, Debug)]
pub struct SeatNameInk {
    /// The seat the name belongs to.
    pub player: PlayerId,
    /// The ink the name rests in while its seat is not active.
    pub rest: Color,
}

/// Seat life total numeral updated in place when life changes without
/// tearing down the seat bar.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct SeatLifeText {
    player: PlayerId,
    rest_ink: Color,
    compact: bool,
}

impl SeatLifeText {
    fn size(self, life: i32) -> f32 {
        let (size, width) = if self.compact {
            (26., 45.)
        } else {
            (16.5, 35.)
        };
        super::life_number_size(life, size, width, 0.)
    }
}

/// Seat life heart icon whose color toggles to `DANGER` at low life in place.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct SeatLifeHeart {
    player: PlayerId,
}

/// The four always-present zone counts on a seat's plate.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum BaseDetail {
    Hand,
    Library,
    Graveyard,
    Exile,
}

impl BaseDetail {
    const fn from_detail(detail: Detail) -> Option<Self> {
        match detail {
            Detail::Hand { .. } => Some(Self::Hand),
            Detail::Library(_) => Some(Self::Library),
            Detail::Graveyard(_) => Some(Self::Graveyard),
            Detail::Exile(_) => Some(Self::Exile),
            _ => None,
        }
    }
}

/// Zone count numeral on a seat's plate updated in place on draws/plays.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct SeatDetailText {
    player: PlayerId,
    kind: BaseDetail,
}

/// One fixed-width digit cell of the turn numeral (`Panel::Turn`).
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct TurnDigit {
    index: usize,
}

/// How long the turn's number takes to come onto the hub, in seconds.
const NUMBER_COMES: f32 = 0.5;

/// Keeps the turn's number off the hub while the table rolls for the first
/// turn, and brings it on with that turn: the hand is still going round the
/// plate it stands on, and no turn has a number before somebody has it.
pub(crate) fn bring_the_turn_number(
    duel: Res<crate::Duel>,
    time: Res<Time>,
    prefs: Res<crate::prefs::Prefs>,
    mut digits: Query<(&mut TextColor, &mut UiTransform), With<TurnDigit>>,
    mut since: Local<Option<f32>>,
) {
    if duel.opening.keeps() {
        *since = Some(0.0);
    }
    let Some(t) = since.as_mut() else {
        return;
    };
    let come = if duel.opening.keeps() {
        0.0
    } else if prefs.all().reduce_motion {
        1.0
    } else {
        *t += time.delta_secs() / NUMBER_COMES;
        t.min(1.0)
    };
    // A little too large on the way, like everything that lands here.
    let size =
        (1.0 - come).powi(2).mul_add(-0.55, 1.0) + 0.16 * (come * std::f32::consts::PI).sin();
    for (mut ink, mut form) in &mut digits {
        ink.set_if_neq(TextColor(palette::CANDLE.with_alpha(come)));
        if form.scale != Vec2::splat(size) {
            form.scale = Vec2::splat(size);
        }
    }
    if come >= 1.0 {
        *since = None;
    }
}

/// Snapshot key guarding [`update_in_place`] so idle frames do zero query work.
#[derive(Default, PartialEq, Eq)]
pub(super) struct LiveBarKey {
    pub(super) seq: Option<u64>,
    pub(super) shown: Option<baylee_client_core::phasepace::Shown>,
    pub(super) lang: Option<Lang>,
    pub(super) roster: u64,
    pub(super) reader: Option<PlayerId>,
}

/// Live-updated text/tooltip queries inside the retained desktop seat bars.
#[derive(SystemParam)]
#[allow(clippy::type_complexity)]
pub struct SeatBarLive<'w, 's> {
    captions: Query<
        'w,
        's,
        (&'static mut PhaseCaption, &'static mut Text),
        (
            Without<TurnDigit>,
            Without<SeatLifeText>,
            Without<SeatDetailText>,
        ),
    >,
    turn_digits: Query<
        'w,
        's,
        (&'static TurnDigit, &'static mut Text),
        (
            Without<PhaseCaption>,
            Without<SeatLifeText>,
            Without<SeatDetailText>,
        ),
    >,
    life_texts: Query<
        'w,
        's,
        (
            &'static SeatLifeText,
            &'static mut TextFont,
            &'static mut Text,
            &'static mut TextColor,
        ),
        (
            Without<PhaseCaption>,
            Without<TurnDigit>,
            Without<SeatDetailText>,
            Without<SeatLifeHeart>,
        ),
    >,
    life_hearts:
        Query<'w, 's, (&'static SeatLifeHeart, &'static mut TextColor), Without<SeatLifeText>>,
    detail_texts: Query<
        'w,
        's,
        (&'static SeatDetailText, &'static mut Text),
        (
            Without<PhaseCaption>,
            Without<TurnDigit>,
            Without<SeatLifeText>,
        ),
    >,
    plate_hints: Query<
        'w,
        's,
        (
            Entity,
            &'static PlateTab,
            &'static mut crate::hud::Hint,
            &'static mut pool::Strip,
        ),
    >,
    pub(super) last: Local<'s, LiveBarKey>,
}

/// Updates the retained desktop seat bars' dynamic numerals, phase captions
/// and tooltips in place so stepping through phases or drawing cards never
/// despawns and respawns the seat bar tree.
pub(super) fn update_in_place(
    duel: &Duel,
    view: &PlayerView,
    lang: Lang,
    live: &mut SeatBarLive<'_, '_>,
    commands: &mut Commands,
    fonts: &UiFonts,
) {
    let current = RailRow::current(view.phase, view.step);
    for (mut caption, mut text) in &mut live.captions {
        if caption.current != current || caption.lang != lang {
            caption.current = current;
            caption.lang = lang;
            let label = current.name().text(lang);
            if text.0 != label {
                text.0 = label.to_string();
            }
        }
    }
    let turn_digits: Vec<char> = view.turn.to_string().chars().collect();
    for (slot, mut text) in &mut live.turn_digits {
        if let Some(&ch) = turn_digits.get(slot.index) {
            let want = ch.to_string();
            if text.0 != want {
                text.0 = want;
            }
        }
    }
    for (life, mut font, mut text, mut color) in &mut live.life_texts {
        let Some(seat) = view.seat(life.player) else {
            continue;
        };
        let want_text = seat.life.to_string();
        if text.0 != want_text {
            font.font_size = bevy::text::FontSize::Px(life.size(seat.life) * UI_SCALE);
            text.0 = want_text;
        }
        let want_color = if seat.life <= 5 {
            palette::DANGER
        } else {
            life.rest_ink
        };
        if color.0 != want_color {
            color.0 = want_color;
        }
    }
    for (heart, mut color) in &mut live.life_hearts {
        let Some(seat) = view.seat(heart.player) else {
            continue;
        };
        let want = if seat.life <= 5 {
            palette::DANGER
        } else {
            palette::LEDGE_SOFT
        };
        if color.0 != want {
            color.0 = want;
        }
    }
    for (detail, mut text) in &mut live.detail_texts {
        let Some(seat) = view.seat(detail.player) else {
            continue;
        };
        let count = match detail.kind {
            BaseDetail::Hand => seat.hand_count,
            BaseDetail::Library => seat.library_count,
            BaseDetail::Graveyard => seat.graveyard_count,
            BaseDetail::Exile => view
                .exile
                .get(detail.player.get() as usize)
                .map_or(0, |pile| u32::try_from(pile.len()).unwrap_or(u32::MAX)),
        };
        let want = count.to_string();
        if text.0 != want {
            text.0 = want;
        }
    }
    for (entity, tab, mut hint, mut pool) in &mut live.plate_hints {
        let Some(plate) = SeatPlate::of(view, tab.player) else {
            continue;
        };
        let role = super::role_of(duel, tab.player);
        let called = super::called(
            lang,
            duel.reader(),
            duel.display_statics(),
            tab.player,
            role,
        );
        let called = super::with_role(
            lang,
            called,
            super::shown_role(duel, tab.player),
            view,
            tab.player,
        );
        let called = super::emperor_hint(view, duel.reader(), lang, tab.player, called);
        let want = plate_hint(&plate, lang, &called, duel.ai_sign(tab.player));
        if hint.0 != want {
            hint.0 = want;
        }
        if !plate.lost && !pool.matches(&plate.pool) {
            pool.show(commands, fonts, entity, tab.player, plate.pool);
        }
    }
}

/// Hover explains a glyph in the track's existing caption, without a popup.
pub fn describe_phase(
    tiles: Query<(&PhaseHint, &bevy::picking::hover::PickingInteraction)>,
    mut captions: Query<(&PhaseCaption, &mut Text)>,
) {
    for (caption, mut text) in &mut captions {
        let row = tiles
            .iter()
            .find_map(|(hint, interaction)| {
                (hint.player == caption.player
                    && *interaction != bevy::picking::hover::PickingInteraction::None)
                    .then_some(hint.row)
            })
            .unwrap_or(caption.current);
        let label = row.name().text(caption.lang);
        if text.0 != label {
            text.0 = label.to_string();
        }
    }
}

/// How a plate is lit: offered to a target question, aimed at by the
/// keyboard, under the pointer, chosen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlateLight {
    /// Nothing asks about this seat.
    Rest,
    /// A question can target it.
    Offered,
    /// Offered, and the pointer or the keyboard's aim is on it.
    Aimed,
    /// Chosen as a target.
    Chosen,
}

impl PlateLight {
    /// The light `player`'s plate wears in `duel`, `hovered` or not.
    pub fn of(duel: &Duel, player: PlayerId, hovered: bool) -> Self {
        let Some(i) = duel.interaction.as_ref().filter(|i| i.is_mine()) else {
            return Self::Rest;
        };
        if i.is_seat_selected(player) {
            return Self::Chosen;
        }
        if duel.triggers.lit.player == Some(player) {
            return Self::Aimed;
        }
        let offered = matches!(
            i.pending(),
            baylee_engine::choice::Pending::ChooseTargets { player_options, .. }
                if player_options.contains(&player)
        );
        if !offered {
            return Self::Rest;
        }
        let aimed = i.aim() == Some(baylee_client_core::interaction::Pick::Seat(player));
        if hovered || aimed {
            Self::Aimed
        } else {
            Self::Offered
        }
    }

    /// The plate's ground and rim in this light.
    fn paint(self) -> (Color, Color) {
        match self {
            Self::Rest => (Color::NONE, Color::NONE),
            Self::Offered => (PLATE_GROUND, palette::CANDLE.with_alpha(0.55)),
            Self::Aimed => (
                mix(PLATE_GROUND, palette::CANDLE, 0.16),
                palette::CANDLE.with_alpha(0.90),
            ),
            Self::Chosen => (mix(PLATE_GROUND, palette::CANDLE, 0.26), palette::CANDLE),
        }
    }
}

/// `a` to `b` by `t`, keeping `a`'s alpha.
fn mix(a: Color, b: Color, t: f32) -> Color {
    crate::ambience::blend(a, b, t).with_alpha(a.alpha())
}

/// Lights each plate for the target question in hand; a write only where
/// the light changed.
pub fn highlight_player(
    duel: Res<Duel>,
    mut plates: Query<(
        &PlateTab,
        &bevy::picking::hover::PickingInteraction,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
) {
    for (tab, hover, mut background, mut border) in &mut plates {
        let hovered = *hover != bevy::picking::hover::PickingInteraction::None;
        let (ground, rim) = PlateLight::of(&duel, tab.player, hovered).paint();
        if background.0 != ground {
            background.0 = ground;
        }
        let rim = BorderColor::all(rim);
        if *border != rim {
            *border = rim;
        }
    }
}

/// The turn number's drawn em at scale 1, in logical pixels; [`place`]
/// scales the panel to the dial's size rule from here.
const TURN_EM: f32 = 40.0;

/// One digit's cell: [`baylee_client_core::dial::CELL_EM`] of the em, wide
/// enough for Faustina's widest figure at weight 800.
const TURN_CELL: f32 = baylee_client_core::dial::CELL_EM * TURN_EM;

/// Kept in the same retained tree as the seats, rebuilt only on game changes.
///
/// Each digit stands in a fixed cell of its own rather than in one run of
/// text: Faustina's figures are proportional (a `1` is 444/1000 em, a `0`
/// 616), so 99 → 100 would shuffle the digits and 7, 77, 777 would each sit
/// off the hub's centre by a different amount. Cells make the number
/// tabular without asking the font for `tnum` (DESIGN-v7 §3.4).
pub(super) fn spawn_turn(
    commands: &mut Commands,
    root: Entity,
    view: &PlayerView,
    fonts: &UiFonts,
) {
    let panel = frame(commands, root, view.seat, Panel::Turn);
    if baylee_client_core::planeworld::plane(view).is_some() {
        commands.entity(panel).insert(plane_ground());
    }
    let row = commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for (index, digit) in view.turn.to_string().chars().enumerate() {
        let cell = commands
            .spawn((
                Node {
                    width: px(TURN_CELL),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Pickable::IGNORE,
                children![(
                    TurnDigit { index },
                    Text::new(digit.to_string()),
                    tf_serif(fonts, TURN_EM / crate::hud::SERIF_SCALE, 800),
                    TextLayout::justify(Justify::Center),
                    bevy::text::LineHeight::Px(TURN_EM),
                    TextColor(palette::CANDLE),
                    Pickable::IGNORE,
                )],
            ))
            .id();
        commands.entity(row).add_child(cell);
    }
    commands.entity(panel).add_child(row);
}

const PLANE_GROUND: Color = Color::srgba(0.018, 0.029, 0.047, 0.96);

fn plane_ground() -> impl Bundle {
    (
        BackgroundColor(PLANE_GROUND),
        BoxShadow::new(
            Color::srgba(0.018, 0.029, 0.047, 0.76),
            px(0),
            px(0),
            px(3),
            px(5),
        ),
    )
}

#[cfg(test)]
mod tests;
