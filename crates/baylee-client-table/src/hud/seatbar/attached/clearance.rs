//! Collision-free slots along the mat's edge.
#[allow(clippy::wildcard_imports)]
use super::*;

/// Interpolate along the *current* projected edge. The camera can rotate
/// during the slide and an interrupted slide reverses where it stands.
pub(in crate::hud::seatbar) fn slide(
    previous: Option<f32>,
    open: bool,
    dt: f32,
    still: bool,
) -> f32 {
    let target = if open { 1. } else { 0. };
    let Some(t) = previous.filter(|&t| (t - target).abs() >= 0.001 && !still) else {
        return target;
    };
    let rate = if open { 24. } else { 16. };
    let next = t + (target - t) * crate::hud::motion::exp_step(rate, dt, false);
    if (target - next).abs() < 0.001 {
        target
    } else {
        next
    }
}

/// Only compute both endpoints during the transition. The two poses
/// differ solely in distance along the edge, so no angle or zoom lags.
pub(super) fn shown_plate(
    duel: &Duel,
    layout: &baylee_client_core::layout::TableLayout,
    lens: &crate::table::Lens,
    player: PlayerId,
    metrics: (f32, f32),
) -> Option<(Vec2, f32, f32)> {
    let pose = |room| {
        plate_clear_of(
            layout,
            lens,
            player,
            |p| plate_lines(duel, p),
            metrics,
            room,
        )
    };
    let Some(t) = duel.plate_shift else {
        return pose(crate::hud::stack::open_room(duel, lens.window()));
    };
    if t <= 0. {
        return pose(None);
    }
    let clear = pose(Some(crate::hud::stack::room_rect(lens.window())));
    if t >= 1. {
        return clear;
    }
    let free = pose(None);
    match (free, clear) {
        (Some((from, tilt, scale)), Some((to, _, _))) => Some((from.lerp(to, t), tilt, scale)),
        _ => clear.or(free),
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stack_clearance_reverses_smoothly_and_respects_reduced_motion() {
        let frame = 1. / 60.;
        let opening = slide(Some(0.), true, frame, false);
        let closing = slide(Some(opening), false, frame, false);
        assert!(0. < closing && closing < opening && opening < 1.);
        let twice = slide(Some(opening), true, frame, false);
        let once = slide(Some(0.), true, frame * 2., false);
        assert!((once - twice).abs() < 0.0001);
        assert!(slide(Some(closing), true, 0., true) >= 1.);
        assert!(slide(Some(opening), false, 0., true) <= 0.);
        assert!(slide(None, true, 0., false) >= 1.);
    }

    #[test]
    fn clock_and_life_target_follow_the_whole_slide() {
        use crate::table::{CameraRig, Canvas, Lens};
        use baylee_client_core::layout::TableLayout;

        let player = PlayerId::new(1);
        let mut moved = false;
        for size in [
            Vec2::new(1280., 720.),
            Vec2::new(1708., 1032.),
            Vec2::new(1920., 1080.),
        ] {
            let canvas = Canvas::hud(size);
            let layout = TableLayout::new(&[PlayerId::new(0), player], canvas.aspect(), None);
            let lens = Lens::new(CameraRig::home(&layout, canvas), size);
            let mut duel = Duel {
                layout: Some(layout),
                ..default()
            };
            let mut at = |t| {
                duel.plate_shift = Some(t);
                let beside = plate_beside(&duel, &lens, player, 1.).unwrap();
                let life = life_anchor(&duel, player, &lens, 1.).unwrap();
                (beside.quad[0], life)
            };
            let start = at(0.);
            let end = at(1.);
            moved |= start.0.distance(end.0) > 10.;
            for t in [0.25, 0.6, 0.8, 0.45, 0.] {
                let (plate, target) = at(t);
                assert!(plate.abs_diff_eq(start.0.lerp(end.0, t), 0.002));
                assert!(target.abs_diff_eq(start.1.lerp(end.1, t), 0.002));
            }
        }
        assert!(moved, "the stack must displace an opponent in this fixture");
    }
}
