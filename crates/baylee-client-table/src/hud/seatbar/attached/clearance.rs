//! Collision-free slots along the mat's edge.
#[allow(clippy::wildcard_imports)]
use super::*;

/// [`plate_on`], kept off `keep_off` as well: the room an open stack panel
/// takes (`stack::open_room`). The plate slides along its edge away from it
/// as it does from the HUD's corners, so the stack never covers a seat's
/// life (QA 06.12.2026, #7: the opponent's 37 stood under the stack).
pub fn plate_clear_of(
    layout: &baylee_client_core::layout::TableLayout,
    lens: &crate::table::Lens,
    player: PlayerId,
    lines_of: impl Fn(PlayerId) -> u8,
    (step, hand_top): (f32, f32),
    keep_off: Option<Rect>,
) -> Option<(Vec2, f32, f32)> {
    // Seat by seat in the table's order, each plate kept off the ones placed
    // before it: two mats whose edges face across a narrow hearth (a duel's)
    // set their plates at opposite ends instead of on each other. A fixed
    // array, because this runs for every plate on every frame.
    let mut placed = [[Vec2::ZERO; 4]; 8];
    let mut count = 0;
    // The room to keep off goes first, so a plate with nowhere clear of it
    // can still be tried against the others alone: a plate the stack covers
    // a corner of is better than a seat with no life drawn at all.
    let mut kept_off = 0;
    if let Some(rect) = keep_off {
        placed[0] = rect_quad(rect);
        count = 1;
        kept_off = 1;
    }
    for slot in layout.on_felt() {
        let pose = lens.corners(slot.ledge_corners()).and_then(|corners| {
            let size = plate_size(lines_of(slot.player));
            let clear_of = |from: usize| {
                plate_at(
                    layout,
                    (slot, lens, corners),
                    size,
                    (step, hand_top),
                    &placed[from..count],
                )
            };
            clear_of(0).or_else(|| (kept_off > 0).then(|| clear_of(kept_off)).flatten())
        });
        if slot.player == player {
            return pose.map(|(at, tilt, scale, _)| (at, tilt, scale));
        }
        if let Some((_, _, _, quad)) = pose
            && count < placed.len()
        {
            placed[count] = quad;
            count += 1;
        }
    }
    None
}

/// One seat's plate, as [`plate_on`] tries it: flush at the corner, then
/// sliding along the edge, clear of the HUD, other seats' places and the
/// plates in `placed`. With the quad it is drawn as.
fn plate_at(
    layout: &baylee_client_core::layout::TableLayout,
    (slot, lens, corners): (
        &baylee_client_core::layout::SeatSlot,
        &crate::table::Lens,
        [Vec2; 4],
    ),
    size: Vec2,
    (step, hand_top): (f32, f32),
    placed: &[[Vec2; 4]],
) -> Option<(Vec2, f32, f32, [Vec2; 4])> {
    let (_, _, band_scale) = pose_on(corners, Panel::Identity);
    let MatEdge {
        left: corner,
        right,
        along,
        away,
    } = mat_edge(slot, lens)?;
    // Turned with the edge itself, folded upright as every panel is.
    let tilt = upright(along.y.atan2(along.x));
    let window = lens.window();
    let phase_width = Panel::Phases.size().x * band_scale;
    let plate_width = size.x + super::super::plateclock::RESERVE_W;
    let length = corner.distance(right);
    let scale = (band_scale * step).min((length - phase_width - 1.0) / plate_width);
    if scale <= 0.0 {
        return None;
    }
    let half = size * scale * 0.5;
    let room = (length - phase_width - plate_width * scale - 1.0).max(0.0);
    // Every seat's steps: its own stand on the same shelf at its right end,
    // and across a narrow hearth another seat's can reach this edge.
    let mut steps = [[Vec2::ZERO; 4]; 8];
    let mut count = 0;
    for other in layout.on_felt() {
        if let Some(corners) = lens.corners(other.ledge_corners())
            && count < steps.len()
            && let Some((at, tilt, scale, _)) = steps_on(other, lens, corners)
        {
            steps[count] = drawn_quad(at, Panel::Phases.size(), tilt, scale);
            count += 1;
        }
    }
    let steps = &steps[..count];
    (0..=12u8)
        .map(|k| f32::from(k) * half.x * 0.5)
        .take_while(|slide| *slide <= room.max(0.0))
        .find_map(|slide| {
            let middle = corner + along * (half.x + slide) + away * (half.y + BAND_AIR);
            let at = middle - size * 0.5;
            let quad = drawn_quad(at, size, tilt, scale);
            (clear_of_the_hud(&quad, window, hand_top)
                && !on_another_seat(&quad, layout, slot.player, lens)
                && !placed.iter().any(|other| overlaps(&quad, other))
                && !steps.iter().any(|other| overlaps(&quad, other)))
            .then_some((at, tilt, scale, quad))
        })
}
