//! One press in the chat is one press, whatever comes in during it: the tabs
//! carry counts and the head is drawn anew with every one.

use baylee_client_core::social::ChatTab;
use bevy::picking::pointer::{PointerAction, PointerButton, PointerId};
use bevy::prelude::*;

use super::older::rig;
use super::pane::{Rig, view};
use crate::social::ChatUi;
use crate::social::window::ChatPress;
use crate::ui_button::testing;

const DOWN: PointerAction = PointerAction::Press(PointerButton::Primary);
const UP: PointerAction = PointerAction::Release(PointerButton::Primary);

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

/// The first press after the window opens, in any of its first frames, and
/// with a whisper coming in between the button's going down and coming up.
#[test]
fn a_tab_takes_the_press_it_was_given_while_its_head_was_drawn_anew() {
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
                assert_ne!(pressed, again, "the head was drawn anew");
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
