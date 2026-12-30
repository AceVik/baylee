use super::*;
use crate::ui_button::testing;
use bevy::picking::pointer::{PointerAction, PointerId};

#[test]
fn holding_a_line_opens_its_menu_holding_a_name_opens_the_book_and_tapping_whispers() {
    use crate::lobby::ranked_profile::{Page, table};
    use crate::ui_button::TOUCH_HOLD;
    use bevy::camera::NormalizedRenderTarget;
    use bevy::picking::{backend::HitData, pointer::Location};

    let mut app = testing::app();
    app.init_resource::<SocialHost>()
        .init_resource::<ChatUi>()
        .init_resource::<MenuAt>()
        .add_systems(Update, clicks_on_lines);
    table::install_links(&mut app);
    let key = LineKey {
        conv: baylee_client_core::social::ConvId::Global,
        id: "line".into(),
    };
    let row = app.world_mut().spawn(ChatRow { key: key.clone() }).id();
    let name = app
        .world_mut()
        .spawn((
            ChatName {
                handle: "Bob#0012".into(),
                tag: "0012".into(),
                guest: false,
            },
            ChildOf(row),
        ))
        .id();
    let position = Vec2::new(120., 80.);
    for (entity, duration, menu, book) in [
        (row, TOUCH_HOLD, true, false),
        (name, TOUCH_HOLD, false, true),
        (
            name,
            TOUCH_HOLD.saturating_sub(std::time::Duration::from_millis(1)),
            false,
            false,
        ),
    ] {
        app.world_mut().insert_resource(Page::default());
        app.world_mut().resource_mut::<ChatUi>().row_menu = None;
        app.world_mut().write_message(crate::test_pointer::aim(
            PointerId::Touch(1),
            Location {
                target: NormalizedRenderTarget::None {
                    width: 320,
                    height: 240,
                },
                position,
            },
            crate::test_pointer::Click {
                button: PointerButton::Primary,
                hit: HitData::new(entity, 0., None, None),
                duration,
                count: 1,
            },
            entity,
        ));
        app.update();
        let ui = app.world().resource::<ChatUi>();
        assert_eq!(ui.row_menu.as_ref(), menu.then_some(&key));
        assert_eq!(app.world().resource::<Page>().visible(), book);
        assert_eq!(ui.typing, !menu && !book);
        assert_eq!(app.world().resource::<MenuAt>().0, position);
    }
}

#[test]
fn swiping_a_name_neither_selects_nor_whispers_and_tapping_outside_closes() {
    let mut app = testing::app();
    app.init_resource::<SocialHost>()
        .init_resource::<ChatUi>()
        .init_resource::<MenuAt>()
        .init_resource::<Selected>()
        .add_systems(Update, (dismiss, clicks_on_lines, select_lines).chain())
        .add_systems(PostUpdate, touch_backdrop);
    let list = app.world_mut().spawn_empty().id();
    let key = LineKey {
        conv: baylee_client_core::social::ConvId::Global,
        id: "line".into(),
    };
    let row = app
        .world_mut()
        .spawn((
            ChatRow { key: key.clone() },
            Copyable::new(0, "message".into()),
            crate::ui_button::OwnTouch,
            ChildOf(list),
        ))
        .id();
    let name = app
        .world_mut()
        .spawn((
            ChatName {
                handle: "Bob#0012".into(),
                tag: "0012".into(),
                guest: false,
            },
            ChildOf(row),
        ))
        .id();
    let swipe = Vec2::Y * (crate::ui_button::TOUCH_SLOP + 1.);
    for action in [
        PointerAction::Press(PointerButton::Primary),
        PointerAction::Move { delta: swipe },
        PointerAction::Move { delta: -swipe },
        PointerAction::Release(PointerButton::Primary),
    ] {
        testing::frame(&mut app, PointerId::Touch(1), Some(name), &[action]);
    }
    assert!(!app.world().resource::<ChatUi>().typing);
    assert!(app.world().resource::<ChatUi>().row_menu.is_none());
    assert!(app.world().resource::<Selected>().span.is_none());
    app.world_mut().resource_mut::<ChatUi>().row_menu = Some(key);
    app.world_mut().spawn(RowMenu);
    app.update();
    let shield = app
        .world_mut()
        .query_filtered::<Entity, With<DismissMenu>>()
        .single(app.world())
        .unwrap();
    for action in [
        PointerAction::Press(PointerButton::Primary),
        PointerAction::Release(PointerButton::Primary),
    ] {
        testing::frame(&mut app, PointerId::Touch(1), Some(shield), &[action]);
    }
    assert!(app.world().resource::<ChatUi>().row_menu.is_none());
}

#[test]
fn row_actions_ignore_right_click_and_wait_for_primary_release() {
    let mut app = testing::app();
    let key = baylee_client_core::social::LineKey {
        conv: baylee_client_core::social::ConvId::Table {
            game: "test".into(),
        },
        id: "line".into(),
    };
    app.init_resource::<SocialHost>()
        .insert_resource(ChatUi {
            row_menu: Some(key.clone()),
            ..default()
        })
        .add_systems(Update, presses);
    let target = app
        .world_mut()
        .spawn((UiButton, RowPress::Whisper("0002".into())))
        .id();
    for action in [
        PointerAction::Press(PointerButton::Secondary),
        PointerAction::Release(PointerButton::Secondary),
    ] {
        testing::frame(&mut app, PointerId::Mouse, Some(target), &[action]);
        let ui = app.world().resource::<ChatUi>();
        assert_eq!(ui.row_menu.as_ref(), Some(&key));
        assert!(!ui.typing);
    }
    assert_eq!(app.world().resource::<testing::Activations>().0, [target]);
    testing::frame(
        &mut app,
        PointerId::Mouse,
        Some(target),
        &[PointerAction::Press(PointerButton::Primary)],
    );
    assert_eq!(
        app.world().resource::<ChatUi>().row_menu.as_ref(),
        Some(&key)
    );
    assert!(
        !app.world().resource::<ChatUi>().typing,
        "the menu still owns the down"
    );
    testing::frame(
        &mut app,
        PointerId::Mouse,
        Some(target),
        &[PointerAction::Release(PointerButton::Primary)],
    );
    let ui = app.world().resource::<ChatUi>();
    assert!(ui.row_menu.is_none());
    assert!(ui.typing);
    assert_eq!(ui.field, Field::Composer);
    assert!(app.world().get::<bevy::ui::Pressed>(target).is_none());
}

/// A guest's line offers neither a whisper nor a friend request, and says why
/// in their place; an account's offers both.
#[test]
fn a_guests_line_says_why_it_offers_no_way_to_reach_them() {
    let person = |guest| baylee_protocol::social::Person {
        tag: "1a2b".into(),
        handle: "Bob#1a2b".into(),
        guest,
    };
    let phrases = |ways: Vec<(ChatPhrase, RowPress)>| -> Vec<ChatPhrase> {
        ways.into_iter().map(|(phrase, _)| phrase).collect()
    };
    assert_eq!(
        phrases(ways_to_reach(&person(true), false, false)),
        vec![ChatPhrase::GuestNoContact]
    );
    assert_eq!(
        phrases(ways_to_reach(&person(false), false, false)),
        vec![ChatPhrase::WhisperButton, ChatPhrase::AddFriendButton]
    );
}

/// A press on a name whispers them. No whisper reaches a guest, so the press
/// opens the line's menu, which says why, and starts no message.
#[test]
fn a_press_on_a_guests_name_opens_the_reason_and_starts_no_whisper() {
    let mut app = testing::app();
    let key = baylee_client_core::social::LineKey {
        conv: baylee_client_core::social::ConvId::Table {
            game: "test".into(),
        },
        id: "line".into(),
    };
    app.init_resource::<SocialHost>()
        .init_resource::<ChatUi>()
        .init_resource::<MenuAt>()
        .add_systems(Update, clicks_on_lines);
    let row = app.world_mut().spawn(ChatRow { key: key.clone() }).id();
    let name = app
        .world_mut()
        .spawn((
            ChatName {
                handle: "Bob#1a2b".into(),
                tag: "1a2b".into(),
                guest: true,
            },
            ChildOf(row),
        ))
        .id();
    for action in [
        PointerAction::Press(PointerButton::Primary),
        PointerAction::Release(PointerButton::Primary),
    ] {
        testing::frame(&mut app, PointerId::Mouse, Some(name), &[action]);
    }
    let ui = app.world().resource::<ChatUi>();
    assert_eq!(ui.row_menu.as_ref(), Some(&key));
    assert!(!ui.typing);
}
