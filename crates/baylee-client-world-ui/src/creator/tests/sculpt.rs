use super::{
    Intent, People, UpdateEvent, app, bounds, client, control, hero, key, layout, press, show,
    slider,
};
use baylee_client_kit::{Role, controls::Slider};
use bevy::{
    input::keyboard::Key,
    input_focus::{FocusCause, InputFocus},
    prelude::*,
};

const PAGES: [[&str; 4]; 3] = [
    ["sculpt-width", "sculpt-jaw", "sculpt-chin", "sculpt-cheeks"],
    [
        "sculpt-eye-size",
        "sculpt-spacing",
        "sculpt-tilt",
        "sculpt-brow",
    ],
    [
        "sculpt-nose-width",
        "sculpt-nose-length",
        "sculpt-mouth",
        "sculpt-lips",
    ],
];

#[test]
fn all_twelve_landmarks_are_local_until_the_new_hero_is_confirmed() {
    let mut game = app();
    show(&mut game, UpdateEvent::Create);
    press(&mut game, "face", 1);
    press(&mut game, "zoom", 0);
    let framing = client(&game).preview_zoom;
    press(&mut game, "sculpt", 0);
    assert!((client(&game).preview_zoom - 4.).abs() < f32::EPSILON);
    let mut expected = [0; 12];
    for (page, group) in PAGES.iter().enumerate() {
        for (i, id) in group.iter().enumerate() {
            let index = 4 * page + i;
            let entity = slider(&mut game, id);
            game.world_mut()
                .resource_mut::<InputFocus>()
                .set(entity, FocusCause::Navigated);
            key(&mut game, Key::End);
            assert_eq!(client(&game).appearance.sculpt[index], 50);
            key(&mut game, Key::Home);
            assert_eq!(client(&game).appearance.sculpt[index], -50);
            key(&mut game, Key::Space);
            assert_eq!(client(&game).appearance.sculpt[index], 0);
            key(&mut game, Key::ArrowRight);
            expected[index] = 1;
            assert_eq!(client(&game).appearance.sculpt, expected);
            assert_eq!(slider(&mut game, id), entity);
        }
        press(&mut game, "sculpt-after", 0);
    }
    press(&mut game, "sculpt-before", 0);
    let lips = slider(&mut game, "sculpt-lips");
    assert_eq!(game.world().get::<Slider>(lips).unwrap().value, 51);
    press(&mut game, "sculpt-reset", 0);
    let lips = slider(&mut game, "sculpt-lips");
    assert_eq!(game.world().get::<Slider>(lips).unwrap().value, 50);
    assert_eq!(client(&game).appearance.sculpt, [0; 12]);
    assert_eq!(client(&game).appearance.face, 1);
    game.world_mut()
        .resource_mut::<InputFocus>()
        .set(lips, FocusCause::Navigated);
    key(&mut game, Key::ArrowLeft);
    press(&mut game, "sculpt-back", 0);
    assert!((client(&game).preview_zoom - framing).abs() < f32::EPSILON);
    for index in [1, 2, 0, 3] {
        press(&mut game, "people", index);
        assert!(control(&mut game, "sculpt", 0).is_some());
        assert_eq!(client(&game).appearance.sculpt[11], -1);
    }
    assert!(client(&game).outbox.is_empty());
    press(&mut game, "hero-name", 0);
    key(&mut game, Key::Character("Bryn".into()));
    press(&mut game, "enter", 0);
    assert!(
        matches!(client(&game).outbox.front(), Some(Intent::CreateNamed { appearance, .. })
        if appearance.people == People::Dwarf && appearance.sculpt[11] == -1)
    );
}

#[test]
fn escape_steps_out_of_the_magnifier_before_leaving_the_draft() {
    let mut game = app();
    let saved = hero("Ira");
    show(&mut game, UpdateEvent::Roster(vec![saved.clone()]));
    assert!(control(&mut game, "sculpt", 0).is_none());
    press(&mut game, "hero-new", 0);
    press(&mut game, "sculpt", 0);
    key(&mut game, Key::Escape);
    assert!(control(&mut game, "sculpt", 0).is_some());
    key(&mut game, Key::Escape);
    assert_eq!(client(&game).selected, Some(saved.id));
    assert_eq!(client(&game).appearance, saved.appearance);
    assert!(client(&game).face_editor.is_none());
}

#[test]
fn age_is_shared_between_the_outfit_and_face_without_changing_old_defaults() {
    let mut game = layout(UVec2::new(1280, 720));
    show(&mut game, UpdateEvent::Create);
    game.update();
    assert_eq!(client(&game).appearance.apparent_age(), 30);
    let age = slider(&mut game, "age");
    let opener = control(&mut game, "sculpt", 0).unwrap();
    assert!(bounds(game.world(), age).max.y <= bounds(game.world(), opener).min.y);
    game.world_mut()
        .resource_mut::<InputFocus>()
        .set(age, FocusCause::Navigated);
    key(&mut game, Key::Home);
    assert_eq!(client(&game).appearance.age, 18);
    key(&mut game, Key::End);
    assert_eq!(client(&game).appearance.age, 80);
    key(&mut game, Key::Space);
    assert_eq!(client(&game).appearance.apparent_age(), 30);
    key(&mut game, Key::ArrowRight);
    assert_eq!(client(&game).appearance.age, 31);
    assert_eq!(slider(&mut game, "age"), age);
    press(&mut game, "sculpt", 0);
    let age = slider(&mut game, "age");
    game.world_mut()
        .resource_mut::<InputFocus>()
        .set(age, FocusCause::Navigated);
    key(&mut game, Key::ArrowRight);
    press(&mut game, "sculpt-reset", 0);
    press(&mut game, "sculpt-back", 0);
    assert_eq!(client(&game).appearance.age, 32);
    assert!(client(&game).outbox.is_empty());
    press(&mut game, "hero-name", 0);
    key(&mut game, Key::Character("Mira".into()));
    press(&mut game, "enter", 0);
    assert!(matches!(
        client(&game).outbox.front(),
        Some(Intent::CreateNamed { appearance, .. }) if appearance.age == 32
    ));
}

#[test]
fn every_face_slider_leaves_room_for_both_ends_of_the_thumb() {
    for size in [UVec2::new(1024, 640), UVec2::new(1280, 720)] {
        let mut game = layout(size);
        show(&mut game, UpdateEvent::Create);
        press(&mut game, "sculpt", 0);
        for page in PAGES {
            game.update();
            game.update();
            for id in page {
                let entity = slider(&mut game, id);
                let world = game.world();
                let track = bounds(world, entity);
                assert!(
                    track.width() >= 96. && track.height() >= 43.,
                    "{id} {track:?}"
                );
                let mut ancestor = entity;
                while world.get::<Role>(ancestor) != Some(&Role::Scroll) {
                    ancestor = world.get::<ChildOf>(ancestor).unwrap().parent();
                }
                let clip = bounds(world, ancestor);
                assert!(
                    track.min.x >= clip.min.x + 10.
                        && track.max.x <= clip.max.x - 10.
                        && clip.contains(track.center()),
                    "{id} {track:?} in {clip:?}"
                );
            }
            press(&mut game, "sculpt-after", 0);
        }
    }
}
