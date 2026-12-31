//! One finger, one action. Bevy raises a `PointerClick` only when the press and the release land on the same entity, and this client despawns the node under the finger on every hover change and every arriving view, so reconciling press, release and click is the client's own work — these are its four cases: a tap across a rebuild, a press that drifts between one card's children, a tap the tree did hear (sent once, not twice), and a press dragged onto another card (sent not at all). Everything runs `touch::watch_the_finger` and `pointer` against hand-written `PointerPress`/`Release`/`Click` messages, and the two counter-tests are what make the fix worth anything — a flag raised by every release would turn each of them into a second land. Which `PlayerAction` a completed tap becomes is `arming`'s question, and the hover the same pointer leaves behind is `hover`'s.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;

/// A tap the tree ate still plays the card.
///
/// `docs/dev/observed-faults.md` 35. Bevy raises a `PointerClick` only
/// when the press and the release land on the same **entity**, and the
/// hand row is rebuilt on every hover change and on every arriving view
/// — so a finger that is down across one of those comes up on a node
/// born after the press and no click is ever raised. The card sank, came
/// back and played nothing.
#[test]
fn a_tap_that_spans_a_rebuild_still_plays_the_card() {
    let mut app = hand_app();
    let before = row_card(&mut app, obj(3));
    finger_down(&mut app, before);
    app.update();

    // The rebuild: the node the finger went down on is despawned and the
    // same card comes back as a different entity.
    app.world_mut().entity_mut(before).despawn();
    let after = row_card(&mut app, obj(3));
    finger_up(&mut app, after);
    app.update();

    assert_eq!(
        app.world().resource::<crate::Duel>().outbox(),
        [PlayerAction::PlayLand { card: obj(3) }],
        "the tap reached the card it was made on"
    );
}

/// The other half of the fault text, and no rebuild in it at all.
///
/// A card's art, its text and its rail are separate pickable children, so
/// a press that drifts across that seam is two entities and bevy raises
/// no click either. It rides on the same lineage walk a click does, which
/// is why one fix covers both.
#[test]
fn a_press_that_drifts_across_one_card_is_still_a_tap() {
    use bevy::prelude::*;

    let mut app = hand_app();
    let card = row_card(&mut app, obj(3));
    let art = app.world_mut().spawn(ChildOf(card)).id();
    let text = app.world_mut().spawn(ChildOf(card)).id();

    finger_down(&mut app, art);
    finger_up(&mut app, text);
    app.update();

    assert_eq!(
        app.world().resource::<crate::Duel>().outbox(),
        [PlayerAction::PlayLand { card: obj(3) }],
        "the art and the text are one card"
    );
}

/// A tap the tree *did* hear is sent once, not twice.
///
/// The counter-test the fix above is worth nothing without: the flag is
/// raised by every release over the card the finger is on, including the
/// ordinary ones, and is meant to be taken down again by the click that
/// answers them. Read before the clicks instead of after, this plays the
/// land and then plays it again.
#[test]
fn a_tap_the_tree_heard_is_sent_once() {
    let mut app = hand_app();
    let card = row_card(&mut app, obj(3));
    finger_down(&mut app, card);
    app.update();

    // Press and release on the same entity, so bevy raises the click too
    // — all three on the frame the release lands, as they arrive live.
    finger_up(&mut app, card);
    finger_click(&mut app, card);
    app.update();

    assert_eq!(
        app.world().resource::<crate::Duel>().outbox(),
        [PlayerAction::PlayLand { card: obj(3) }],
        "one tap is one land"
    );
}

/// A press dragged off its card and let go over another one asks nothing.
///
/// The second counter-test: a flag raised on every release, rather than
/// only on a release over the card the finger went down on, would turn
/// every dragged-off press into a tap on whatever it started on.
#[test]
fn a_press_let_go_over_another_card_sends_nothing() {
    let mut app = hand_app();
    let land = row_card(&mut app, obj(3));
    let other = row_card(&mut app, obj(5));
    finger_down(&mut app, land);
    app.update();
    finger_up(&mut app, other);
    app.update();

    assert_eq!(
        app.world().resource::<crate::Duel>().outbox(),
        [],
        "a press that moved on is not a tap"
    );
}

#[test]
fn another_finger_cannot_release_a_held_card() {
    use bevy::picking::pointer::{PointerButton, PointerId};

    let mut app = hand_app();
    let card = row_card(&mut app, obj(3));
    let location = pointer_at(&mut app);
    let press = crate::test_pointer::Press {
        button: PointerButton::Primary,
        hit: bevy::picking::backend::HitData::new(card, 0.0, None, None),
        count: 1,
    };
    app.world_mut().write_message(crate::test_pointer::aim(
        PointerId::Touch(1),
        location.clone(),
        press,
        card,
    ));
    app.update();
    let release = || crate::test_pointer::Release {
        button: PointerButton::Primary,
        hit: bevy::picking::backend::HitData::new(card, 0.0, None, None),
    };
    app.world_mut().write_message(crate::test_pointer::aim(
        PointerId::Touch(2),
        location.clone(),
        release(),
        card,
    ));
    app.update();
    assert!(app.world().resource::<crate::Duel>().outbox().is_empty());

    app.world_mut().write_message(crate::test_pointer::aim(
        PointerId::Touch(1),
        location,
        release(),
        card,
    ));
    app.update();
    assert_eq!(
        app.world().resource::<crate::Duel>().outbox(),
        [PlayerAction::PlayLand { card: obj(3) }]
    );
}

#[test]
fn another_finger_press_does_not_replace_the_held_card() {
    use bevy::picking::pointer::{PointerButton, PointerId};

    let mut app = hand_app();
    let card = row_card(&mut app, obj(3));
    let other = row_card(&mut app, obj(5));
    let location = pointer_at(&mut app);
    for (id, entity) in [(1, card), (2, other)] {
        let press = crate::test_pointer::Press {
            button: PointerButton::Primary,
            hit: bevy::picking::backend::HitData::new(entity, 0.0, None, None),
            count: 1,
        };
        app.world_mut().write_message(crate::test_pointer::aim(
            PointerId::Touch(id),
            location.clone(),
            press,
            entity,
        ));
        app.update();
    }
    let release = crate::test_pointer::Release {
        button: PointerButton::Primary,
        hit: bevy::picking::backend::HitData::new(card, 0.0, None, None),
    };
    app.world_mut().write_message(crate::test_pointer::aim(
        PointerId::Touch(1),
        location,
        release,
        card,
    ));
    app.update();
    assert_eq!(
        app.world().resource::<crate::Duel>().outbox(),
        [PlayerAction::PlayLand { card: obj(3) }]
    );
}

#[test]
fn secondary_and_middle_buttons_do_not_play_a_card() {
    use bevy::picking::pointer::{PointerButton, PointerId};

    for button in [PointerButton::Secondary, PointerButton::Middle] {
        let mut app = hand_app();
        let card = row_card(&mut app, obj(3));
        let location = pointer_at(&mut app);
        let hit = || bevy::picking::backend::HitData::new(card, 0.0, None, None);
        app.world_mut().write_message(crate::test_pointer::aim(
            PointerId::Mouse,
            location.clone(),
            crate::test_pointer::Press {
                button,
                hit: hit(),
                count: 1,
            },
            card,
        ));
        app.world_mut().write_message(crate::test_pointer::aim(
            PointerId::Mouse,
            location.clone(),
            crate::test_pointer::Release { button, hit: hit() },
            card,
        ));
        app.world_mut().write_message(crate::test_pointer::aim(
            PointerId::Mouse,
            location,
            crate::test_pointer::Click {
                button,
                hit: hit(),
                duration: std::time::Duration::from_millis(10),
                count: 1,
            },
            card,
        ));
        app.update();
        assert!(app.world().resource::<crate::Duel>().outbox().is_empty());
    }
}

#[test]
fn another_fingers_click_does_not_consume_the_held_tap() {
    use bevy::picking::pointer::{PointerButton, PointerId};

    let mut app = hand_app();
    let card = row_card(&mut app, obj(3));
    let other = row_card(&mut app, obj(5));
    let location = pointer_at(&mut app);
    let hit = |entity| bevy::picking::backend::HitData::new(entity, 0.0, None, None);
    app.world_mut().write_message(crate::test_pointer::aim(
        PointerId::Touch(1),
        location.clone(),
        crate::test_pointer::Press {
            button: PointerButton::Primary,
            hit: hit(card),
            count: 1,
        },
        card,
    ));
    app.update();
    app.world_mut().write_message(crate::test_pointer::aim(
        PointerId::Touch(2),
        location.clone(),
        crate::test_pointer::Click {
            button: PointerButton::Primary,
            hit: hit(other),
            duration: std::time::Duration::from_millis(10),
            count: 1,
        },
        other,
    ));
    app.update();
    app.world_mut().write_message(crate::test_pointer::aim(
        PointerId::Touch(1),
        location,
        crate::test_pointer::Release {
            button: PointerButton::Primary,
            hit: hit(card),
        },
        card,
    ));
    app.update();
    assert_eq!(
        app.world().resource::<crate::Duel>().outbox(),
        [PlayerAction::PlayLand { card: obj(3) }]
    );
}

#[test]
fn cancelled_touch_releases_ownership_for_the_next_finger() {
    use bevy::input::touch::{TouchInput, TouchPhase, Touches, touch_screen_input_system};
    use bevy::picking::pointer::{PointerButton, PointerId};
    use bevy::prelude::*;

    let mut app = hand_app();
    app.init_resource::<Touches>()
        .add_message::<TouchInput>()
        .add_systems(PreUpdate, touch_screen_input_system);
    let card = row_card(&mut app, obj(3));
    let location = pointer_at(&mut app);
    let hit = || bevy::picking::backend::HitData::new(card, 0.0, None, None);
    app.world_mut().write_message(crate::test_pointer::aim(
        PointerId::Touch(1),
        location.clone(),
        crate::test_pointer::Press {
            button: PointerButton::Primary,
            hit: hit(),
            count: 1,
        },
        card,
    ));
    app.update();
    let window = app
        .world_mut()
        .query_filtered::<Entity, With<bevy::window::PrimaryWindow>>()
        .single(app.world())
        .unwrap();
    app.world_mut().write_message(TouchInput {
        phase: TouchPhase::Canceled,
        position: Vec2::ZERO,
        window,
        force: None,
        id: 1,
    });
    app.update();
    assert!(app.world().resource::<crate::Duel>().outbox().is_empty());

    app.world_mut().write_message(crate::test_pointer::aim(
        PointerId::Touch(2),
        location.clone(),
        crate::test_pointer::Press {
            button: PointerButton::Primary,
            hit: hit(),
            count: 1,
        },
        card,
    ));
    app.update();
    app.world_mut().write_message(crate::test_pointer::aim(
        PointerId::Touch(2),
        location,
        crate::test_pointer::Release {
            button: PointerButton::Primary,
            hit: hit(),
        },
        card,
    ));
    app.update();
    assert_eq!(
        app.world().resource::<crate::Duel>().outbox(),
        [PlayerAction::PlayLand { card: obj(3) }]
    );
}

/// A press on a scrollbar scrolls and chooses nothing (the owner,
/// 08.10.2026). A stack row's sentence has its bar inside the row, and the
/// row stands for its object, so the click on the bar's thumb — or the one a
/// drag of it ends in — would otherwise reach the object through the
/// lineage: a target taken, a stop marked. The second half is the
/// counter-test: the row itself still answers.
#[test]
fn a_click_on_a_scrollbar_inside_a_card_s_row_chooses_nothing() {
    use bevy::prelude::*;
    use bevy::ui_widgets::{ControlOrientation, Scrollbar};
    let mut app = hand_app();
    let row = app
        .world_mut()
        .spawn(crate::hud::HandCardVisual { object: obj(3) })
        .id();
    let text_box = app.world_mut().spawn(ChildOf(row)).id();
    let track = app
        .world_mut()
        .spawn((
            Scrollbar::new(text_box, ControlOrientation::Vertical, 20.0),
            ChildOf(row),
        ))
        .id();
    let thumb = app.world_mut().spawn(ChildOf(track)).id();
    finger_click(&mut app, thumb);
    app.update();
    assert_eq!(app.world().resource::<crate::Duel>().outbox(), []);
    finger_click(&mut app, row);
    app.update();
    assert_eq!(
        app.world().resource::<crate::Duel>().outbox(),
        [PlayerAction::PlayLand { card: obj(3) }],
        "the row answers for its card"
    );
}

/// The hand of a phone sinks as a card is chosen, so the second tap falls on
/// a hand that peeks: it plays the chosen card and does not open the hand.
#[test]
fn over_a_hand_that_peeks_only_the_chosen_card_is_played() {
    use baylee_client_core::BoardModel;
    use baylee_client_core::board::Openings;
    use baylee_client_core::test_support::ViewBuilder;

    let view = ViewBuilder::new(2)
        .with_hand(vec![("Ornithopter", 0, 30), ("Ornithopter", 0, 31)])
        .build();
    let board = BoardModel::from_view(&view, Openings::none(), &[], crate::cardart::registry());
    let [chosen, other] = [board.hand[0].id, board.hand[1].id];
    let mut app = hand_app();
    *app.world_mut().resource_mut::<crate::Duel>() = crate::Duel {
        board: Some(board),
        hand_keeps: 45.0,
        ..window_with(vec![], vec![chosen, other])
    };
    let tap = |app: &mut bevy::app::App, object| {
        let card = row_card(app, object);
        finger_down(app, card);
        app.update();
        finger_up(app, card);
        finger_click(app, card);
        app.update();
        let duel = app.world().resource::<crate::Duel>();
        (
            duel.armed.as_ref().map(|a| a.object),
            duel.outbox().to_vec(),
        )
    };
    assert_eq!(tap(&mut app, chosen), (None, vec![]), "it opens the hand");
    app.world_mut()
        .resource_mut::<crate::Duel>()
        .hand_drawn_open = true;
    assert_eq!(tap(&mut app, chosen), (Some(chosen), vec![]));
    app.world_mut()
        .resource_mut::<crate::Duel>()
        .hand_drawn_open = false;
    assert_eq!(tap(&mut app, other), (Some(chosen), vec![]), "it opens it");
    let sent = vec![PlayerAction::CastSpell { card: chosen }];
    assert_eq!(tap(&mut app, chosen), (None, sent));
}
