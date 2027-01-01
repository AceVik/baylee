//! A count arriving between press and release keeps the target.

use baylee_client_core::social::ChatTab;
use bevy::picking::pointer::{PointerAction, PointerButton, PointerId};
use bevy::prelude::*;

use super::older::rig;
use super::pane::{Rig, view};
use crate::social::ChatUi;
use crate::social::rows::ChatRow;
use crate::social::window::ChatPress;
use crate::ui_button::testing;

const DOWN: PointerAction = PointerAction::Press(PointerButton::Primary);
const UP: PointerAction = PointerAction::Release(PointerButton::Primary);

#[test]
fn plus_and_inline_search_keep_the_conversation_in_place() {
    use crate::social::window::Part;
    use baylee_client_core::social::compose::Kind;
    let mut rig = rig();
    rig.bob_says("first");
    rig.open_by_door();
    rig.composer_says("draft ");
    rig.frames(4);
    let list = rig.part(Part::List);
    let press = |rig: &mut Rig, wanted: ChatPress| {
        let world = rig.app.world_mut();
        let at = world
            .query::<(Entity, &ChatPress)>()
            .iter(world)
            .find_map(|(id, p)| (*p == wanted).then_some(id))
            .expect("control");
        for action in [DOWN, UP] {
            testing::frame(&mut rig.app, PointerId::Touch(1), Some(at), &[action]);
        }
        rig.frames(2);
    };
    press(&mut rig, ChatPress::Share);
    assert!(rig.ui().typing);
    assert!(!rig.machine().composer().suggestions().unwrap().inline);
    for kind in Kind::available(false) {
        press(&mut rig, ChatPress::LinkKind(*kind));
        let c = rig.machine().composer();
        assert_eq!(c.suggestions().unwrap().kind, *kind);
        assert_eq!(c.text(), "draft ");
        assert_eq!(rig.part(Part::List), list);
    }
    press(&mut rig, ChatPress::Share);
    assert!(rig.machine().composer().suggestions().is_none());
    press(&mut rig, ChatPress::LinkKind(Kind::Face));
    press(&mut rig, ChatPress::LinkKind(Kind::Sticker));
    assert_eq!(
        rig.machine().composer().suggestions().unwrap().kind,
        Kind::Sticker
    );
    assert_eq!(rig.part(Part::List), list);
    press(&mut rig, ChatPress::Share);
    rig.composer_says("#Light");
    rig.frames(2);
    assert!(rig.machine().composer().suggestions().unwrap().inline);
    assert_eq!(rig.part(Part::List), list);
}

fn tab(rig: &mut Rig, tab: ChatTab) -> Entity {
    let world = rig.app.world_mut();
    let mut presses = world.query::<(Entity, &ChatPress)>();
    let wanted = ChatPress::Tab(view(tab));
    presses
        .iter(world)
        .find_map(|(entity, press)| (*press == wanted).then_some(entity))
        .expect("the tab is drawn")
}

fn shown(rig: &Rig) -> ChatTab {
    rig.app.world().resource::<ChatUi>().tab()
}

/// A finger that sends, or takes a suggestion, was on a control, though the one
/// goes dead with the words it sent and the other is gone once it is taken: one
/// writes on. Beside everything it puts the keyboard away.
#[cfg(feature = "dev-control")]
#[test]
fn what_a_finger_presses_in_the_chat_keeps_the_keyboard() {
    use crate::softkeys::SoftKeyboard;
    let mut rig = rig();
    crate::cursor::install(&mut rig.app);
    rig.app.init_resource::<SoftKeyboard>();
    rig.bob_says("first");
    rig.open_by_door();
    let control = |rig: &mut Rig, wanted: fn(&ChatPress) -> bool| {
        let world = rig.app.world_mut();
        let mut all = world.query::<(Entity, &ChatPress)>();
        let found = all.iter(world).find(|(_, press)| wanted(press));
        found.expect("it is drawn").0
    };
    // Whether a keyboard is there after a finger was on something, or beside it.
    let stays = |rig: &mut Rig, on: Entity, beside: f32| {
        // This rig lays nothing out, and only this has a size.
        rig.app.world_mut().entity_mut(on).insert((
            ComputedNode {
                size: Vec2::splat(60.),
                ..ComputedNode::DEFAULT
            },
            InheritedVisibility::VISIBLE,
        ));
        let pressed = (beside == 0.).then_some(on);
        testing::frame(&mut rig.app, PointerId::Touch(1), pressed, &[DOWN]);
        let mut soft = rig.app.world_mut().resource_mut::<SoftKeyboard>();
        soft.pretend(200);
        soft.pretend_tap(Vec2::new(beside, 0.));
        testing::frame(&mut rig.app, PointerId::Touch(1), pressed, &[UP]);
        rig.app.world().resource::<SoftKeyboard>().covered_height() > 0
    };
    rig.composer_says("#Light");
    rig.frames(2);
    let taken = control(&mut rig, |it| matches!(it, ChatPress::Suggestion(_)));
    assert!(stays(&mut rig, taken, 0.), "a suggestion");
    assert!(!rig.app.world().entities().contains(taken));
    let send = control(&mut rig, |it| *it == ChatPress::Send);
    assert!(!stays(&mut rig, send, 90.), "beside everything");
    assert!(stays(&mut rig, send, 0.), "the send button");
    assert_eq!(rig.machine().composer().text(), "", "it was sent");
}

/// The first press after the window opens, in any of its first frames, and
/// with a whisper coming in between the button's going down and coming up.
#[test]
fn a_tab_takes_the_press_it_was_given_while_its_count_changed() {
    for whisper in [false, true] {
        for wait in 1..6 {
            let mut rig = rig();
            rig.bob_says("first");
            rig.open_by_door();
            // Bob's whispers are read as they come while their tab is open.
            rig.app.world_mut().resource_mut::<ChatUi>().view = view(ChatTab::Global);
            rig.frames(wait);

            let pressed = tab(&mut rig, ChatTab::Private);
            testing::frame(&mut rig.app, PointerId::Mouse, Some(pressed), &[DOWN]);
            if whisper {
                rig.bob_says("hello");
                rig.frames(1);
                let again = tab(&mut rig, ChatTab::Private);
                assert_eq!(pressed, again, "the tab stayed mounted");
            }
            let now = tab(&mut rig, ChatTab::Private);
            testing::frame(&mut rig.app, PointerId::Mouse, Some(now), &[UP]);
            assert_eq!(
                shown(&rig),
                ChatTab::Private,
                "{wait} frames after it opened, whisper {whisper}"
            );
        }
    }
}

/// A finger is told what it is on as exactly as a mouse: on the words of a
/// message that is a span of the text, a level deeper than the bubble.
#[test]
fn a_finger_held_on_the_words_of_a_message_opens_its_menu() {
    use bevy::camera::NormalizedRenderTarget;
    use bevy::picking::{backend::HitData, pointer::Location};

    let mut rig = rig();
    crate::social::menu::install(&mut rig.app);
    rig.bob_says("hello there");
    rig.open_by_door();
    rig.app.world_mut().resource_mut::<ChatUi>().view = view(ChatTab::Private);
    rig.frames(6);

    let world = rig.app.world_mut();
    let mut spans = world.query::<(Entity, &TextSpan)>();
    let in_a_row = |span: Entity| {
        std::iter::successors(Some(span), |at| {
            world.get::<ChildOf>(*at).map(ChildOf::parent)
        })
        .any(|at| world.get::<ChatRow>(at).is_some())
    };
    let words = spans
        .iter(world)
        .find_map(|(entity, span)| {
            (span.0.contains("hello there") && in_a_row(entity)).then_some(entity)
        })
        .expect("the message is drawn");
    assert_eq!(world.resource::<ChatUi>().row_menu, None);
    let target = NormalizedRenderTarget::None {
        width: 320,
        height: 240,
    };
    world.write_message(crate::test_pointer::aim(
        PointerId::Touch(1),
        Location {
            target,
            position: Vec2::new(120., 80.),
        },
        crate::test_pointer::Click {
            button: PointerButton::Primary,
            hit: HitData::new(words, 0., None, None),
            duration: crate::ui_button::TOUCH_HOLD,
            count: 1,
        },
        words,
    ));
    rig.frames(1);
    let menu = rig.app.world().resource::<ChatUi>().row_menu.clone();
    assert!(menu.is_some(), "the message's menu is open");
}

/// The name of a new group is asked for in the drawer, so that has to be open.
#[test]
fn a_new_group_from_the_chat_shows_where_its_name_goes() {
    let mut rig = rig();
    rig.open_by_door();
    {
        let mut ui = rig.app.world_mut().resource_mut::<ChatUi>();
        ui.chip_menu = true;
        ui.drawer = false;
    }
    rig.frames(3);
    let world = rig.app.world_mut();
    let mut presses = world.query::<(Entity, &ChatPress)>();
    let new_group = presses
        .iter(world)
        .find_map(|(entity, press)| (*press == ChatPress::NewGroup).then_some(entity))
        .expect("the plus button's menu is drawn");
    for part in [DOWN, UP] {
        testing::frame(&mut rig.app, PointerId::Touch(1), Some(new_group), &[part]);
    }
    let ui = rig.app.world().resource::<ChatUi>();
    assert_eq!(ui.field, crate::social::Field::Entry);
    assert!(ui.drawer, "the drawer holds the box");
}
