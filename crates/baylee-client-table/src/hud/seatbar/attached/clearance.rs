//! Collision-free slots along the mat's edge.
#[allow(clippy::wildcard_imports)]
use super::*;

/// [`plate_on`]'s placing: seat by seat in the table's order, each plate
/// kept off the ones placed before it, so two mats whose edges face across a
/// narrow hearth (a duel's) set their plates at opposite ends instead of on
/// each other.
///
/// Nothing else moves a plate. An open stack panel did until 16.12.2026
/// (QA 06.12.2026, #7: a plate slid away from the column the panel may grow
/// into); the owner took that back once the panel could be dragged aside
/// (`hud::stack` drag), so a plate stands where its seat puts it whatever
/// the stack does.
pub(super) fn plate_placed(
    layout: &baylee_client_core::layout::TableLayout,
    lens: &crate::table::Lens,
    player: PlayerId,
    (step, hand_top): (f32, f32),
    formation: bool,
) -> Option<(Vec2, f32, f32)> {
    use baylee_client_core::tableview::TableFrame;
    let window = lens.window();
    let compact_row = formation && TableFrame::of(window.x, window.y) == TableFrame::Phone;
    // A fixed array, because this runs for every plate on every frame.
    let mut placed = [[Vec2::ZERO; 4]; 8];
    let mut count = 0;
    for slot in layout.on_felt() {
        let pose = lens.corners(slot.ledge_corners()).and_then(|corners| {
            plate_at(
                layout,
                (slot, lens, corners),
                PLATE_SIZE,
                (step, hand_top),
                &placed[..count],
                compact_row,
            )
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
    compact_row: bool,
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
    #[cfg(feature = "dev-control")]
    let bare = crate::staged::filmed();
    #[cfg(not(feature = "dev-control"))]
    let bare = false;
    // The phone's phase bar lives below the table. Give its share of
    // each mat to the name and role, aligned with the opposite guard.
    let bare = bare || compact_row;
    let phase_width = if bare {
        0.0
    } else {
        Panel::Phases.size().x * band_scale
    };
    let plate_width = size.x + super::super::plateclock::RESERVE_W;
    let length = corner.distance(right);
    let preferred = if compact_row {
        band_scale.max(0.5)
    } else {
        band_scale
    };
    let scale = (preferred * step).min((length - phase_width - 1.0) / plate_width);
    if scale <= 0.0 {
        return None;
    }
    let half = size * scale * 0.5;
    let room = if compact_row {
        0.0
    } else {
        (length - phase_width - plate_width * scale - 1.0).max(0.0)
    };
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
    let steps = if bare { &steps[..0] } else { &steps[..count] };
    let search = |off_other_seats: bool| {
        (0..=12u8)
            .map(|k| f32::from(k) * half.x * 0.5)
            .take_while(|slide| *slide <= room)
            .find_map(|slide| {
                let offset = if compact_row {
                    length * 0.5
                } else {
                    half.x + slide
                };
                let middle = corner + along * offset + away * (half.y + BAND_AIR);
                let at = middle - size * 0.5;
                let quad = drawn_quad(at, size, tilt, scale);
                (clear_of_the_hud(&quad, window, hand_top)
                    && (!off_other_seats || !on_another_seat(&quad, layout, slot.player, lens))
                    && !placed.iter().any(|other| overlaps(&quad, other))
                    && !steps.iter().any(|other| overlaps(&quad, other)))
                .then_some((at, tilt, scale, quad))
            })
    };
    // A board the player laid over another (the free table: no other
    // arrangement lets two boards meet) keeps its plate where the boards
    // meet rather than losing it: over the other board's felt, still clear
    // of the HUD, the plates placed before it and every seat's steps.
    search(true).or_else(|| {
        layout
            .on_felt()
            .any(|other| {
                other.player != slot.player
                    && baylee_client_core::layout::free::overlap(slot, other)
            })
            .then(|| search(false))
            .flatten()
    })
}
