//! The table, hand and stack as seen by a local UI driver.

use super::{Believed, Duel, Vec2, Visibility, quoted};

/// Where every drawn card is on screen, and which card it is.
///
/// This is the endpoint's answer to the thing that has cost this harness the
/// most time by a distance: **finding a card to click**. The advice was to
/// read the object out of the view, the lane out of the board and the pixels
/// out of a screenshot — three lookups, the last of them by eye on a
/// downscaled image, and every one of them repeated after the lane repacked.
/// `at_x`/`at_y` are logical pixels and go straight into `/pointer`.
///
/// **Every part of the question**, because a caller that can find a permanent
/// but not a card in hand still cannot play a game, and one that can find
/// both but not a spell on the stack cannot answer a counterspell: `zone` is
/// `table` for the 3D scene, `hand` for the row and `stack` for the panel,
/// and all three answer in the same logical pixels, so a caller need not know
/// which kind of thing it is clicking.
///
/// Two things it is careful about. A table card's rect is measured from the
/// **live** `Transform`, so a card mid-glide reports where it is rather than
/// where it is going. And the box is the card's own four corners put through
/// that transform, so a tapped card reports the wider, shorter box it
/// actually covers rather than an upright one around its middle. The height a
/// card is drawn at is *not* one of the careful parts: `CARD_LIFT` moves a
/// card 0.14 px at a duel, which is why aiming at the felt under one has
/// worked all along.
pub(super) fn cards_json(believed: &Believed, duel: &Duel, window: Vec2) -> String {
    let Some(rig) = believed.rig.as_deref().and_then(|shown| shown.rig()) else {
        return "null".to_string();
    };
    if window.x <= 0.0 || window.y <= 0.0 {
        return "null".to_string();
    }
    let lens = crate::table::Lens::new(rig, window);
    let on_the_table = believed.cards.iter().filter_map(|(visual, at, seen)| {
        if *seen == Visibility::Hidden {
            return None;
        }
        let (mut mid, size) = crate::table::card_box(&lens, at)?;
        // An attached card lies tucked under its host permanent, with only
        // its peeking strip (`ATTACH_PEEK`) exposed past the host's edge.
        // Report `at_x`/`at_y` on that visible strip so clicking its `/state`
        // coordinates hits the attachment rather than the host covering its middle.
        if let Some(host_id) = duel
            .view
            .as_ref()
            .and_then(|v| v.object(visual.object))
            .and_then(|o| o.attached_to)
            && let Some((_, host_at, _)) = believed
                .cards
                .iter()
                .find(|(v, _, s)| v.object == host_id && *s != Visibility::Hidden)
            && let Some((host_mid, _)) = crate::table::card_box(&lens, host_at)
        {
            let delta = mid - host_mid;
            if delta.length_squared() > 1.0 {
                let dir = delta.normalize();
                mid += Vec2::new(dir.x * size.x * 0.42, dir.y * size.y * 0.42);
            }
        }
        Some(card_row(
            duel,
            "table",
            visual.object,
            visual.count,
            mid,
            size,
        ))
    });
    // The hand is `bevy_ui` and needs no projection at all: the layout has
    // already put the node somewhere, in *physical* pixels, and
    // `inverse_scale_factor` is the way back to the logical ones `/pointer`
    // speaks. Reading the computed node rather than recomputing the row's
    // arithmetic is also what carries the scroll offset and whatever `touch`
    // has the card doing under the finger.
    let in_the_hand = believed.hand.iter().map(|(visual, computed, place)| {
        let scale = computed.inverse_scale_factor * believed.ui();
        card_row(
            duel,
            "hand",
            visual.object,
            1,
            place.translation * scale,
            computed.size() * scale,
        )
    });
    // The stack reads exactly like the hand — a `bevy_ui` node whose computed
    // box is already in physical pixels — and reports the *row*, not the
    // picture on it, because the row is what answers a click now.
    let on_the_stack = believed.stack.iter().map(|(visual, computed, place)| {
        let scale = computed.inverse_scale_factor * believed.ui();
        card_row(
            duel,
            "stack",
            visual.object,
            1,
            place.translation * scale,
            computed.size() * scale,
        )
    });
    // By zone and then by object, so two runs of the same board answer in the
    // same order and a diff between them is about the table rather than about
    // the ECS.
    let mut rows: Vec<(&str, u32, String)> = on_the_table
        .chain(in_the_hand)
        .chain(on_the_stack)
        .collect();
    rows.sort_unstable_by_key(|(zone, object, _)| (*zone, *object));
    let rows: Vec<String> = rows.into_iter().map(|(_, _, row)| row).collect();
    format!("[{}]", rows.join(","))
}

/// One card of the answer, wherever it is drawn.
fn card_row(
    duel: &Duel,
    zone: &'static str,
    object: baylee_core::ids::ObjectId,
    count: usize,
    mid: Vec2,
    size: Vec2,
) -> (&'static str, u32, String) {
    (
        zone,
        object.slot(),
        format!(
            "{{\"object\":{object},\"zone\":\"{zone}\",\"count\":{count},\"name\":{name},\
             \"at_x\":{x:.1},\"at_y\":{y:.1},\"w\":{w:.1},\"h\":{h:.1}}}",
            object = object.slot(),
            name = name_of(duel, object),
            x = mid.x,
            y = mid.y,
            w = size.x,
            h = size.y,
        ),
    )
}

/// What the board model calls this object, if it is drawing it.
///
/// The board's name and not the view's: it is the name on the card the player
/// is looking at, and for a group of identical permanents it is the one name
/// that stands for all of them. The lanes, the piles and the hand are all
/// searched, because every one of them draws a card a caller may want to
/// click and the handle has to be the same in each.
///
/// `null` is a real answer rather than a failure: a library is face down to
/// everybody, its owner included (CR 401.2), so it has no name to give. The
/// object is still there and still clickable.
fn name_of(duel: &Duel, object: baylee_core::ids::ObjectId) -> String {
    let Some(board) = duel.board.as_ref() else {
        return "null".to_string();
    };
    board
        .group(object)
        .map(|group| group.name.clone())
        .or_else(|| {
            board
                .pods
                .iter()
                .flat_map(|pod| pod.piles.iter())
                .find(|pile| pile.top == Some(object))
                .and_then(|pile| pile.name.clone())
        })
        .or_else(|| {
            board
                .hand
                .iter()
                .find(|held| held.id == object)
                .map(|held| held.name.clone())
        })
        .or_else(|| {
            board
                .stack
                .iter()
                .find(|item| item.id == object)
                .map(|item| item.name.clone())
        })
        .map_or_else(|| "null".to_string(), |name| quoted(&name))
}
