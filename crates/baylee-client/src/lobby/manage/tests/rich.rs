//! Interaction with the blocks on a detail page.

use super::*;

fn picture_action(app: &mut App) -> Option<Action> {
    let world = app.world_mut();
    world
        .query::<&Action>()
        .iter(world)
        .find(|act| matches!(act, Action::Look(look::Preview::Picture(..))))
        .cloned()
}

#[test]
fn pictures_open_zoom_and_leave_with_the_page() {
    let mut app = app();
    for spec in ["reports broken-picture", "reports picture"] {
        stood(&mut app, spec);
        for _ in 0..500 {
            let world = app.world_mut();
            if world
                .query::<&picture::Source>()
                .iter(world)
                .next()
                .is_none()
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
            app.update();
        }
        if spec == "reports broken-picture" {
            let lang = app.world().resource::<LobbyState>().lobby.lang();
            assert!(says(&mut app, Phrase::ManagePictureFailed.text(lang)));
            assert!(picture_action(&mut app).is_none());
            continue;
        }
        let open = picture_action(&mut app).expect("decoded picture");
        presses(&mut app, &open);
        let world = app.world_mut();
        assert_eq!(world.query::<&picture::Stage>().iter(world).count(), 1);
        presses(&mut app, &Action::Zoom(true));
        assert_eq!(page(&app).zoom, 1);
        presses(&mut app, &Action::Zoom(false));
        assert_eq!(page(&app).zoom, 0);
        escape(&mut app);
        assert!(page(&app).is_open() && !page(&app).asks_something());
        presses(&mut app, &Action::Close);
        let world = app.world_mut();
        assert_eq!(world.query::<&picture::Plate>().iter(world).count(), 0);
        assert_eq!(world.query::<&ImageNode>().iter(world).count(), 0);
    }
}

#[test]
fn only_the_exact_account_can_borrow_a_cached_picture() {
    use crate::shellkit::avatar::Portraits;
    let mut app = app();
    stood(&mut app, "accounts open");
    let world = app.world_mut();
    let handle = world
        .query::<&picture::Source>()
        .iter(world)
        .find_map(|s| match s {
            picture::Source::Cached(
                baylee_client_core::manage::desk::sheet::PictureSource::Portrait(name),
                _,
            ) => Some(name.clone()),
            _ => None,
        })
        .expect("Central account");
    let mut cache = Portraits::default();
    cache.set(&format!("Other{handle}"), Handle::default());
    world.insert_resource(cache);
    app.update();
    assert!(picture_action(&mut app).is_none());
    app.world_mut()
        .resource_mut::<Portraits>()
        .set(&handle, Handle::default());
    app.update();
    let open = picture_action(&mut app).expect("cached thumbnail");
    presses(&mut app, &open);
    app.insert_resource(Portraits::default());
    app.update();
    assert!(picture_action(&mut app).is_none() && !page(&app).asks_something());
}

#[test]
fn opening_a_notice_shows_its_text_as_prose() {
    let mut app = app();
    stood(&mut app, "notices open");
    let blocks = &page(&app).sheet().unwrap().blocks;
    assert!(
        blocks
            .iter()
            .any(|b| matches!(b, Block::Prose { text } if !text.is_empty()))
    );
}

#[test]
fn links_including_image_descriptions_must_be_confirmed() {
    let mut app = app();
    stood(&mut app, "reports prose");
    let world = app.world_mut();
    let links: Vec<_> = world
        .query::<&Action>()
        .iter(world)
        .filter_map(|a| match a {
            Action::Look(look::Preview::Link(address)) => Some(address.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(links.len(), 2);
    let opened = |app: &App| {
        app.world()
            .resource::<LobbyState>()
            .opened_urls
            .lock()
            .unwrap()
            .clone()
    };
    assert!(opened(&app).is_empty());
    for link in &links {
        presses(&mut app, &Action::Look(look::Preview::Link(link.clone())));
        assert!(says(&mut app, link.url()));
        escape(&mut app);
        assert!(!page(&app).asks_something() && page(&app).is_open());
        assert!(opened(&app).is_empty());
    }
    let link = &links[0];
    presses(&mut app, &Action::Look(look::Preview::Link(link.clone())));
    presses(&mut app, &Action::Visit(link.clone()));
    assert_eq!(opened(&app), [link.url()]);
}

#[test]
fn a_long_log_keeps_only_the_visible_controls() {
    let mut app = app();
    stood(&mut app, "log long-code");
    let rows = |world: &mut World| {
        world
            .query::<(Entity, &code::Press)>()
            .iter(world)
            .filter_map(|(id, press)| match press.1 {
                code::Do::Copy(Some(line)) => Some((line, id)),
                _ => None,
            })
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    let start = rows(app.world_mut());
    assert_eq!(start.len(), 14);
    for (offset, nearby) in [(12.0, true), (200_000.0, false)] {
        let world = app.world_mut();
        world
            .query_filtered::<&mut ScrollPosition, With<code::Viewer>>()
            .single_mut(world)
            .unwrap()
            .y = offset;
        app.update();
        let visible = rows(app.world_mut());
        assert!(matches!(visible.len(), 14 | 15));
        if nearby {
            assert_eq!(visible[&2], start[&2]);
        } else {
            assert!(visible.keys().all(|i| *i > 1_000));
        }
    }
    presses(&mut app, &Action::Close);
    assert!(rows(app.world_mut()).is_empty());
}

#[test]
fn enter_and_shift_enter_visit_hits_inside_the_viewer() {
    use bevy::input_focus::FocusCause;
    let mut app = app();
    stood(&mut app, "log part1 open");
    let world = app.world_mut();
    let field = world
        .query::<(Entity, &Field)>()
        .iter(world)
        .find(|(_, f)| **f == Field::Source)
        .unwrap()
        .0;
    world
        .resource_mut::<InputFocus>()
        .set(field, FocusCause::Navigated);
    let text = world
        .query::<&TextSpan>()
        .iter(world)
        .map(|s| s.0.as_str())
        .collect::<String>();
    let count = text.matches(':').count();
    assert!(count >= 2);
    writes(&mut app, Field::Source, ":");
    assert!(says(&mut app, &format!("1 / {count}")));
    for (back, hit) in [(false, 2), (true, 1), (true, count)] {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            for (key_code, logical_key) in [
                (KeyCode::ShiftLeft, Key::Shift),
                (KeyCode::Enter, Key::Enter),
            ] {
                if key_code == KeyCode::ShiftLeft && !back {
                    continue;
                }
                app.world_mut().write_message(KeyboardInput {
                    key_code,
                    logical_key,
                    state,
                    text: None,
                    repeat: false,
                    window: Entity::PLACEHOLDER,
                });
            }
            app.update();
        }
        assert!(says(&mut app, &format!("{hit} / {count}")));
    }
}

#[test]
fn a_viewer_keeps_idle_rows_and_copies_the_unfolded_source() {
    let mut app = app();
    stood(&mut app, "log code");
    let find = |app: &mut App, deed: code::Do| {
        let world = app.world_mut();
        world
            .query::<(Entity, &code::Press)>()
            .iter(world)
            .find(|(_, press)| press.1 == deed)
            .map(|(e, press)| (e, press.0))
            .expect("source control")
    };
    let (fold, viewer) = find(&mut app, code::Do::Fold(0));
    app.update();
    assert_eq!(find(&mut app, code::Do::Fold(0)).0, fold);
    testing::click(&mut app, fold);
    app.update();
    let world = app.world_mut();
    let copies: Vec<_> = world
        .query::<(Entity, &code::Press)>()
        .iter(world)
        .filter(|(_, press)| press.0 == viewer && matches!(press.1, code::Do::Copy(_)))
        .map(|(e, p)| (e, p.1))
        .collect();
    assert_eq!(copies.len(), 2);
    for (button, action) in copies {
        testing::click(&mut app, button);
        app.update();
        let text = app
            .world()
            .resource::<LobbyState>()
            .clipboard_out
            .as_deref()
            .unwrap();
        if action == code::Do::Copy(None) {
            assert!(text.contains("Autumn"));
        } else {
            assert_eq!(text, "{");
        }
    }
}
