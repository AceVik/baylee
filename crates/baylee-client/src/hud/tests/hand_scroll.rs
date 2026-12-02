//! Where the preview panel opens.
//!
//! A hand card has a place in the HUD's own layout and the bubble has always
//! pointed at it. Nothing else does: a permanent is on the felt, a pile is
//! beside a mat, a stack card is in a panel that scrolls — so those anchor at
//! the pointer, and the arithmetic that keeps the panel beside the pointer
//! rather than on top of it, off the window's own top edge and off the hand
//! bar, is the whole of the placement.
//! Reported twice, as two bugs: "the hand flickers" and "cards jump on
//! hover". They are one branch — the hand scrolling a hovered card into view
//! for a pointer that was already on it.

use super::*;
use crate::hud::hand::hand_scroll_to;

/// Thirty cards in a bar that fits about four: everything below is far
/// enough off the end to move if anything is going to.
fn crowded() -> (crate::hud::HandLayout, f32) {
    let available = 400.0;
    (hand_layout(30, HAND_CARD_W, available), available)
}

#[test]
fn a_pointer_hover_never_moves_the_hand() {
    let (layout, available) = crowded();
    for index in [0, 7, 29] {
        let after = hand_scroll_to(300.0, Some(index), true, layout, available);
        assert!(
            (after - 300.0).abs() < 1e-6,
            "card {index} is under the pointer, so it is already on the \
             screen — scrolling it into view is what made the hand jump, \
             and it moved to {after}"
        );
    }
}

#[test]
fn the_keyboard_cursor_pulls_its_card_into_view_from_either_end() {
    let (layout, available) = crowded();
    let far = hand_scroll_to(0.0, Some(20), false, layout, available);
    assert!(
        far > 0.0,
        "a card off the right-hand end is scrolled to, or the cursor is \
         on something nobody can see"
    );
    let start = 20.0 * layout.step;
    assert!(
        (far - (start + HAND_CARD_W - available)).abs() < 1e-3,
        "and only just far enough: its right edge lands on the bar's"
    );
    let back = hand_scroll_to(600.0, Some(2), false, layout, available);
    assert!(
        (back - 2.0 * layout.step).abs() < 1e-3,
        "and from the other side, its left edge on the bar's"
    );
}

#[test]
fn a_card_already_in_view_holds_the_hand_still() {
    let (layout, available) = crowded();
    let scroll = 5.0 * layout.step;
    assert!(
        (hand_scroll_to(scroll, Some(6), false, layout, available) - scroll).abs() < 1e-6,
        "the keyboard cursor moves the hand only when it has to"
    );
    assert!(
        (hand_scroll_to(scroll, None, false, layout, available) - scroll).abs() < 1e-6,
        "and a hover on nothing in the hand moves nothing at all"
    );
}

#[test]
fn grouped_hands_leave_air_and_keyboard_scroll_includes_the_gaps() {
    use crate::hand_order::HandGroup;
    let groups = [
        HandGroup { start: 0, key: 0 },
        HandGroup { start: 3, key: 1 },
        HandGroup { start: 20, key: 2 },
    ];
    let available = 800.0;
    let layout = grouped_hand_layout(67, available, &groups);
    assert!(layout.scrollable);
    assert!(layout.step >= HAND_CARD_W * 0.65);
    assert!(layout.start(3) - (layout.start(2) + HAND_CARD_W) >= 19.9);
    let end = hand_scroll_to(0.0, Some(66), false, layout, available);
    assert!((end + available - layout.content_width).abs() < 0.01);
    assert!((hand_scroll_to(end, Some(3), true, layout, available) - end).abs() < f32::EPSILON);
}

/// A hand nobody scrolls is not written: the duel (whose `hand_scroll` the
/// system keeps) stays unchanged from one frame to the next. Red while the
/// scroll was assigned through the `ResMut` every frame.
#[test]
fn a_hand_at_rest_leaves_the_duel_unchanged() {
    use baylee_client_core::test_support::ViewBuilder;
    let mut duel = crate::Duel::default();
    duel.receive_view(ViewBuilder::new(2).build());
    crate::rebuild_board(&mut duel);
    let mut app = App::new();
    app.insert_resource(duel)
        .add_systems(Update, crate::hud::apply_hand_scroll);
    let mut window = Window::default();
    window.resolution.set(1708.0, 1032.0);
    app.world_mut().spawn(window);
    app.update();
    let tick = app.world().read_change_tick();
    app.update();
    let duel = app.world().resource_ref::<crate::Duel>();
    assert!(
        !duel
            .last_changed()
            .is_newer_than(tick, app.world().read_change_tick()),
        "the hand's scroll wrote the duel at rest"
    );
}

#[test]
fn hand_scroll_metrics_clamps_and_computes_exact_thumb_and_arrows() {
    use crate::hud::hand::HandScrollMetrics;
    let (layout, available) = crowded();
    assert!(layout.scrollable);

    let at_start = HandScrollMetrics::compute(layout, available, -50.0);
    assert_eq!(at_start.scroll, 0.0);
    assert!(!at_start.show_prev);
    assert!(at_start.show_next);
    assert!(at_start.thumb_width >= 20.0 && at_start.thumb_width < available);
    assert_eq!(at_start.thumb_left, 0.0);

    let at_mid = HandScrollMetrics::compute(layout, available, at_start.max_scroll * 0.5);
    assert!(at_mid.show_prev);
    assert!(at_mid.show_next);
    assert!(at_mid.thumb_left > 0.0);
    assert!(at_mid.thumb_left + at_mid.thumb_width < available);

    let at_end = HandScrollMetrics::compute(layout, available, at_start.max_scroll + 500.0);
    assert!((at_end.scroll - at_start.max_scroll).abs() < 1e-4);
    assert!(at_end.show_prev);
    assert!(!at_end.show_next);
    assert!((at_end.thumb_left + at_end.thumb_width - available).abs() < 1e-3);
}
