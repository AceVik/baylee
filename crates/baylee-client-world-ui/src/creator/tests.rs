mod origins;
mod sculpt;

use crate::tests::{
    app, control,
    layout::{bounds, layout},
    press, show,
};
use baylee_client_kit::controls::Disabled;
use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{
    Appearance, Command as Intent, Event as UpdateEvent, Gender, HERO_LIMIT, Hero, People, Zone,
};
use bevy::{
    input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
    },
    prelude::*,
};
use uuid::Uuid;

fn hero(name: &str) -> Hero {
    Hero {
        id: Uuid::now_v7(),
        name: name.into(),
        appearance: Appearance {
            people: People::Elf,
            ..default()
        },
        starter: 1,
        zone: Zone::Forest,
    }
}

fn key(game: &mut App, logical_key: Key) {
    let text = match &logical_key {
        Key::Character(s) => Some(s.clone()),
        _ => None,
    };
    game.world_mut().write_message(KeyboardInput {
        key_code: KeyCode::KeyX,
        logical_key,
        state: ButtonState::Pressed,
        text,
        repeat: false,
        window: Entity::PLACEHOLDER,
    });
    game.update();
}

fn client(game: &App) -> &WorldClient {
    game.world().resource()
}

fn disabled(game: &mut App) -> bool {
    let enter = control(game, "enter", 0).unwrap();
    game.world().get::<Disabled>(enter).is_some()
}

fn slider(game: &mut App, id: &str) -> Entity {
    use baylee_client_kit::{controls::Slider, focus::Stop};
    let world = game.world_mut();
    world
        .query_filtered::<(Entity, &Stop), With<Slider>>()
        .iter(world)
        .find(|(_, stop)| stop.id == id)
        .unwrap()
        .0
}

#[test]
fn ancestry_preview_uses_the_selected_peoples_starting_attributes() {
    use baylee_client_core::Lang;
    use baylee_client_table::settings::ClientSettings;
    use baylee_world_protocol::rpg::{Attribute, attributes};

    let mut game = app();
    game.world_mut().resource_mut::<ClientSettings>().lang = "en".into();
    show(&mut game, UpdateEvent::Create);
    for (index, people) in (0u8..).zip(People::PLAYABLE) {
        press(&mut game, "people", index);
        let expected = attributes(people, 1, [0; Attribute::ALL.len()]);
        let world = game.world_mut();
        let mut labels = world.query::<(&Text, &ChildOf)>();
        for attribute in Attribute::ALL {
            let name = crate::rpg::attribute_name(attribute).text(Lang::En);
            let (_, label) = labels
                .iter(world)
                .find(|(text, _)| text.0 == name)
                .expect("attribute label");
            let row = world.get::<ChildOf>(label.parent()).unwrap().parent();
            let value = world
                .get::<Children>(row)
                .unwrap()
                .iter()
                .find_map(|entity| world.get::<Text>(entity))
                .expect("attribute value");
            assert_eq!(
                value.0,
                expected[attribute.index()].to_string(),
                "{people:?}"
            );
        }
    }
}

#[test]
fn drag_rotates_creation_and_roster_without_editing_the_hero() {
    use super::portrait::Stage;
    use baylee_client_table::shellkit::KitHolds;
    use bevy::{
        camera::{ManualTextureViewHandle, NormalizedRenderTarget},
        picking::{
            events::Pointer,
            pointer::{Location, PointerId},
        },
    };
    let mut game = app();
    for event in [UpdateEvent::Create, UpdateEvent::Roster(vec![hero("Ira")])] {
        show(&mut game, event);
        let appearance = client(&game).appearance;
        let selection = client(&game).selected;
        let world = game.world_mut();
        let stage = world
            .query_filtered::<Entity, With<Stage>>()
            .single(world)
            .unwrap();
        let drag = |delta: Vec2| PointerDrag {
            entity: stage,
            pointer: Pointer::new(
                PointerId::Mouse,
                Location {
                    target: NormalizedRenderTarget::TextureView(ManualTextureViewHandle(1)),
                    position: vec2(710., 404.),
                },
            ),
            button: PointerButton::Primary,
            distance: delta,
            delta,
        };
        let before = client(&game).preview_yaw;
        game.world_mut().resource_mut::<KitHolds>().0 = true;
        game.world_mut().trigger(drag(vec2(90., 0.)));
        game.world_mut().resource_mut::<KitHolds>().0 = false;
        game.world_mut().trigger(drag(vec2(0., 60.)));
        assert!((client(&game).preview_yaw - before).abs() < f32::EPSILON);
        game.world_mut().trigger(drag(vec2(70., 0.)));
        assert!(client(&game).preview_yaw > before + 0.1);
        game.world_mut().trigger(drag(vec2(-70., 0.)));
        assert!((client(&game).preview_yaw - before).abs() < 0.001);
        assert_eq!(client(&game).appearance, appearance);
        assert_eq!(client(&game).selected, selection);
        assert!(client(&game).outbox.is_empty());
    }
}

#[test]
fn drag_and_keyboard_shape_only_the_draft_until_entering() {
    use bevy::{
        camera::{ManualTextureViewHandle, NormalizedRenderTarget},
        input_focus::{FocusCause, InputFocus},
        picking::{
            events::Pointer,
            pointer::{Location, PointerId},
        },
    };
    let mut game = layout(UVec2::new(1280, 720));
    show(&mut game, UpdateEvent::Create);
    game.update();
    let height = slider(&mut game, "height");
    for (x, expected) in [(0., -25), (0.5, 0), (1., 25)] {
        // The page still glides to its place, by the real clock: where the
        // track stands is asked anew before each drag.
        let track = bounds(game.world(), height);
        assert!(track.width() >= 120.);
        game.world_mut().trigger(PointerDrag {
            entity: height,
            pointer: Pointer::new(
                PointerId::Mouse,
                Location {
                    target: NormalizedRenderTarget::TextureView(ManualTextureViewHandle(1)),
                    position: vec2(track.min.x + track.width() * x, track.center().y),
                },
            ),
            button: PointerButton::Primary,
            distance: Vec2::ZERO,
            delta: Vec2::ZERO,
        });
        game.update();
        assert_eq!(client(&game).appearance.height, expected);
        assert_eq!(slider(&mut game, "height"), height);
    }
    let fullness = slider(&mut game, "fullness");
    game.world_mut()
        .resource_mut::<InputFocus>()
        .set(fullness, FocusCause::Navigated);
    key(&mut game, Key::Home);
    assert_eq!(client(&game).appearance.fullness, -50);
    key(&mut game, Key::Space);
    assert_eq!(client(&game).appearance.fullness, 0);
    key(&mut game, Key::End);
    key(&mut game, Key::ArrowLeft);
    press(&mut game, "people", 3);
    game.update();
    let appearance = Appearance {
        people: People::Dwarf,
        height: 25,
        fullness: 49,
        ..default()
    };
    assert_eq!(client(&game).appearance, appearance);
    assert!(client(&game).outbox.is_empty());
    press(&mut game, "hero-name", 0);
    key(&mut game, Key::Character("Bryn".into()));
    press(&mut game, "enter", 0);
    assert_eq!(
        client(&game).outbox,
        [Intent::CreateNamed {
            name: "Bryn".into(),
            appearance,
            starter: 0
        }]
    );
}

#[test]
fn facial_hair_and_cuts_wrap_and_incompatible_choices_are_cleared() {
    let mut game = app();
    show(&mut game, UpdateEvent::Create);
    press(&mut game, "cut-before", 0);
    press(&mut game, "beard", 0);
    assert_eq!(client(&game).appearance.style, 9);
    assert_eq!(client(&game).appearance.beard, 7);
    press(&mut game, "gender", 1);
    assert_eq!(client(&game).appearance.beard, 0);
    assert!(control(&mut game, "beard", 0).is_none());
    press(&mut game, "cut-after", 0);
    assert_eq!(client(&game).appearance.style, 0);
    press(&mut game, "gender", 1);
    press(&mut game, "beard", 1);
    press(&mut game, "people", 4);
    assert!(control(&mut game, "beard", 0).is_none());
    assert_eq!(client(&game).appearance.beard, 0);
    press(&mut game, "people", 0);
    press(&mut game, "beard", 1);
    press(&mut game, "people", 1);
    assert!(control(&mut game, "beard", 0).is_none());
    assert_eq!(client(&game).appearance.beard, 0);
    assert!(client(&game).appearance.valid());
}

#[test]
fn edit_unicode_after_validation_redraw_then_confirm_the_preview() {
    let mut game = app();
    show(&mut game, UpdateEvent::Create);
    assert!(disabled(&mut game));
    press(&mut game, "enter", 0);
    assert!(client(&game).outbox.is_empty());
    press(&mut game, "hero-name", 0);
    key(&mut game, Key::Character("É".into()));
    assert!(disabled(&mut game));
    key(&mut game, Key::Character("la".into()));
    assert!(!disabled(&mut game));
    key(&mut game, Key::ArrowLeft);
    key(&mut game, Key::Character("i".into()));
    key(&mut game, Key::Escape);
    assert!(!client(&game).exit);
    assert_eq!(client(&game).name, "Élia");
    assert_eq!(client(&game).appearance.gender, Gender::Masculine);
    press(&mut game, "gender", 1);
    assert_eq!(client(&game).appearance.gender, Gender::Feminine);
    press(&mut game, "gender", 1);
    assert_eq!(client(&game).appearance.gender, Gender::Masculine);
    press(&mut game, "gender", 0);
    press(&mut game, "face", 0);
    press(&mut game, "build", 1);
    let appearance = Appearance {
        gender: Gender::Feminine,
        face: 7,
        physique: 1,
        ..default()
    };
    assert_eq!(client(&game).appearance, appearance);
    assert!(client(&game).outbox.is_empty());
    press(&mut game, "enter", 0);
    assert_eq!(
        client(&game).outbox,
        [Intent::CreateNamed {
            name: "Élia".into(),
            appearance,
            starter: 0,
        }]
    );
}

#[test]
fn new_slots_require_distinct_names_and_escape_returns_to_the_roster() {
    let mut game = app();
    let first = hero("Éva");
    let id = first.id;
    show(&mut game, UpdateEvent::Roster(vec![first]));
    assert_eq!(client(&game).selected, Some(id));
    press(&mut game, "hero-new", 0);
    assert!(disabled(&mut game));
    press(&mut game, "hero-name", 0);
    key(&mut game, Key::Character("éVA".into()));
    key(&mut game, Key::Enter);
    assert!(disabled(&mut game));
    press(&mut game, "enter", 0);
    assert!(client(&game).outbox.is_empty());
    key(&mut game, Key::Escape);
    assert!(!client(&game).exit);
    assert_eq!(client(&game).selected, Some(id));
    assert!(client(&game).name.is_empty());
    press(&mut game, "hero-new", 0);
    press(&mut game, "hero-name", 0);
    key(&mut game, Key::Character("Anne-Marie".into()));
    press(&mut game, "enter", 0);
    assert_eq!(
        client(&game).outbox,
        [Intent::CreateNamed {
            name: "Anne-Marie".into(),
            appearance: default(),
            starter: 0,
        }]
    );
}

#[test]
fn name_stays_below_the_preview_and_both_selectors_remain_visible() {
    use bevy::text::TextLayoutInfo;
    for size in [UVec2::new(1280, 720), UVec2::new(1920, 1080)] {
        let mut game = layout(size);
        show(&mut game, UpdateEvent::Create);
        game.update();
        game.update();
        let field = control(&mut game, "hero-name", 0).unwrap();
        let start = bounds(game.world(), field);
        let screen = size.as_vec2();
        assert!(
            (0.45..0.61).contains(&(start.center().x / screen.x)),
            "{start:?}"
        );
        assert!(start.min.y > screen.y * 0.82 && start.max.y < screen.y);
        let enter = control(&mut game, "enter", 0).unwrap();
        let submit = bounds(game.world(), enter);
        assert!(submit.min.y > start.max.y && submit.max.y <= screen.y);
        assert!((submit.center().x - start.center().x).abs() <= 1.);
        assert!((submit.center().x - screen.x * 0.5).abs() <= 1.);
        for (id, index) in [
            ("look-random", 0),
            ("look-reset", 0),
            ("cloak", 5),
            ("beard", 1),
            ("cut-before", 0),
        ] {
            let entity = control(&mut game, id, index).unwrap();
            let rect = bounds(game.world(), entity);
            let mut cursor = entity;
            while let Some(parent) = game.world().get::<ChildOf>(cursor) {
                cursor = parent.parent();
                if game.world().get::<baylee_client_kit::Role>(cursor)
                    == Some(&baylee_client_kit::Role::Scroll)
                {
                    let clip = bounds(game.world(), cursor);
                    assert!(clip.contains(rect.center()), "{id} {rect:?} in {clip:?}");
                }
            }
        }
        let world = game.world_mut();
        // The disabled start button has an identically worded tooltip.
        // Only the input's own hint is expected to occupy the field.
        let mut children = world.query::<&Children>();
        let field_nodes: Vec<_> = children.query(world).iter_descendants(field).collect();
        let mut text = world.query::<(Entity, &Text, &TextLayoutInfo)>();
        let (hint, _, glyphs) = text
            .iter(world)
            .find(|(id, label, _)| label.0 == "Namen wählen" && field_nodes.contains(id))
            .expect("required-name hint");
        let rect = bounds(world, hint);
        assert!(
            !glyphs.glyphs.is_empty()
                && rect.width() > 0.
                && rect.height() > 0.
                && rect.min.cmpge(start.min).all()
                && rect.max.cmple(start.max).all(),
            "hint {rect:?} in {start:?}"
        );
        let mut selectors = 0;
        for (entity, _, glyphs) in text
            .iter(world)
            .filter(|(_, label, _)| label.0 == "Ausgewogen")
        {
            let rect = bounds(world, entity);
            assert!(
                !glyphs.glyphs.is_empty()
                    && rect.height() < 34.
                    && rect.min.x > start.max.x
                    && rect.max.x < screen.x,
                "{rect:?}"
            );
            selectors += 1;
        }
        assert_eq!(selectors, 2);
    }
}

#[test]
fn a_full_roster_previews_before_confirming_even_for_the_same_appearance() {
    let mut game = layout(UVec2::new(1280, 720));
    let heroes: Vec<_> = (0..HERO_LIMIT).map(|i| hero(&format!("Lia {i}"))).collect();
    let second = heroes[1].clone();
    show(&mut game, UpdateEvent::Roster(heroes));
    game.update();
    assert!(control(&mut game, "hero-new", 0).is_none());
    assert!(control(&mut game, "hero-name", 0).is_none());
    let last = control(&mut game, "hero", 4).unwrap();
    let enter = control(&mut game, "enter", 0).unwrap();
    let slot = bounds(game.world(), last);
    let submit = bounds(game.world(), enter);
    assert!(
        slot.max.y <= submit.min.y,
        "last {slot:?}, submit {submit:?}"
    );
    press(&mut game, "hero", 1);
    assert_eq!(client(&game).selected, Some(second.id));
    assert_eq!(client(&game).appearance, second.appearance);
    assert_eq!(client(&game).starter, second.starter);
    assert!(client(&game).outbox.is_empty());
    press(&mut game, "enter", 0);
    assert_eq!(client(&game).outbox, [Intent::Select(second.id)]);
}
