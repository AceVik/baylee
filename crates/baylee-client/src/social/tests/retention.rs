//! The mounted window at rest and under a full inbox.
use super::pane::Rig;
use crate::social::window::{Arrive, Part};
use baylee_client_core::social::ChatTab;
use bevy::prelude::*;

#[test]
fn no_layout_or_ink_is_written_on_a_quiet_frame() {
    let mut rig = Rig::new(false);
    rig.bob_says("first");
    rig.open(ChatTab::Private);
    rig.frames(45);
    let stamp = |rig: &mut Rig| {
        let root = rig.root();
        let children = rig.below(root);
        let world = rig.app.world();
        std::iter::once(root)
            .chain(children)
            .map(|id| {
                let at = world.entity(id);
                (
                    id,
                    [
                        at.get_ref::<Node>().map(|c| c.last_changed()),
                        at.get_ref::<Text>().map(|c| c.last_changed()),
                        at.get_ref::<TextSpan>().map(|c| c.last_changed()),
                        at.get_ref::<TextColor>().map(|c| c.last_changed()),
                        at.get_ref::<UiTransform>().map(|c| c.last_changed()),
                        at.get_ref::<BackgroundColor>().map(|c| c.last_changed()),
                        at.get_ref::<Visibility>().map(|c| c.last_changed()),
                        at.get_ref::<ScrollPosition>().map(|c| c.last_changed()),
                    ],
                )
            })
            .collect::<Vec<_>>()
    };
    let before = stamp(&mut rig);
    rig.frames(3);
    let after = stamp(&mut rig);
    assert_eq!(before.len(), after.len());
    for (a, b) in before.iter().zip(after) {
        assert_eq!(*a, b, "a quiet frame changed a mounted node");
    }
}

#[test]
fn typing_and_a_burst_keep_the_chrome_and_every_surviving_message() {
    let mut rig = Rig::new(false);
    rig.bob_says("one");
    rig.open(ChatTab::Private);
    rig.frames(40);
    let bands = |rig: &mut Rig| {
        [Part::Head, Part::List, Part::Composer].map(|p| {
            let id = rig.part(p);
            (id, rig.children(id))
        })
    };
    let [head, list, editor] = bands(&mut rig);
    let first = rig.rows()[0].0;
    let message = rig.below(first);
    rig.composer_says("hello");
    for i in 0..10 {
        rig.bob_says(&format!("more {i}"));
    }
    rig.frames(1);
    let [new_head, new_list, new_editor] = bands(&mut rig);
    assert_eq!(new_head, head);
    assert_eq!(new_editor, editor);
    assert_eq!(new_list.0, list.0);
    assert_eq!(rig.below(first), message);
    let rows = rig.rows();
    assert_eq!(rows.len(), 11);
    for (row, _) in rows {
        assert!(rig.app.world().get::<Arrive>(row).is_none());
    }
}
