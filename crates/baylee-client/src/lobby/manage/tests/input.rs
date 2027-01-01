//! Exercise the report keys with the shell's ordinary focus walker installed.
use super::*;
use crate::shellkit::focus::{self, WalkerYields};
use bevy::clipboard::ClipboardRead;
use bevy::input_focus::FocusCause;

fn keyboard() -> App {
    let mut app = app();
    focus::install(&mut app);
    focus::register(&mut app, &[&stops::QUESTION, &stops::PAGE]);
    app.init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>>()
        .add_plugins(bevy::camera::visibility::VisibilityPlugin)
        .add_systems(
            Update,
            (
                (
                    |mut walker: ResMut<WalkerYields>| walker.0 = false,
                    keys::shortcuts,
                )
                    .chain()
                    .before(act),
                keys::paste.after(FocusSystems).before(typed),
            ),
        );
    app
}

fn key(app: &mut App, code: KeyCode, logical: Key) {
    for state in [ButtonState::Pressed, ButtonState::Released] {
        app.world_mut().write_message(KeyboardInput {
            key_code: code,
            logical_key: logical.clone(),
            state,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        app.update();
    }
}

fn focused(app: &App) -> Entity {
    app.world()
        .resource::<InputFocus>()
        .get()
        .expect("focused control")
}

fn action(app: &App) -> &Action {
    app.world().get::<Action>(focused(app)).expect("an action")
}

#[test]
fn report_arrows_move_once_and_shortcuts_use_the_visible_controls() {
    let mut app = keyboard();
    stood(&mut app, "reports");
    let rows: Vec<_> = page(&app)
        .sheet()
        .unwrap()
        .blocks
        .iter()
        .find_map(|block| {
            if let Block::Table(t) = block
                && t.id == "reports"
            {
                return Some(
                    t.rows
                        .iter()
                        .map(|r| Action::Do(r.opens.clone().unwrap()))
                        .collect(),
                );
            }
            None
        })
        .unwrap();
    key(&mut app, KeyCode::ArrowDown, Key::ArrowDown);
    assert_eq!(action(&app), &rows[0]);
    key(&mut app, KeyCode::ArrowDown, Key::ArrowDown);
    assert_eq!(action(&app), &rows[1]);
    key(&mut app, KeyCode::ArrowUp, Key::ArrowUp);
    assert_eq!(action(&app), &rows[0]);
    key(&mut app, KeyCode::Enter, Key::Enter);
    let first = page(&app).desk.detail().cloned();
    assert!(matches!(first, Some(Detail::Report(_))));
    key(&mut app, KeyCode::KeyJ, Key::Character("j".into()));
    assert_ne!(page(&app).desk.detail(), first.as_ref());
    let second = page(&app).desk.detail().cloned();
    key(&mut app, KeyCode::KeyK, Key::Character("k".into()));
    assert_ne!(page(&app).desk.detail(), second.as_ref());
    key(&mut app, KeyCode::KeyS, Key::Character("s".into()));
    assert!(matches!(
        action(&app),
        Action::Do(Act::Ask(Intent::ReportState { .. }))
    ));
    assert!(!page(&app).asks_something());
    key(&mut app, KeyCode::KeyN, Key::Character("n".into()));
    assert!(matches!(
        page(&app).desk.asked().map(|a| &a.intent),
        Some(Intent::ReportNote { .. })
    ));
    assert_eq!(
        app.world().get::<Field>(focused(&app)),
        Some(&Field::Reason)
    );
    let reading = page(&app).desk.detail().cloned();
    key(&mut app, KeyCode::KeyJ, Key::Character("j".into()));
    assert_eq!(page(&app).desk.detail(), reading.as_ref());
    escape(&mut app);
    does(&mut app, Act::Back);
    assert!(page(&app).desk.detail().is_none());
}

#[test]
fn a_paste_belongs_to_the_original_field_and_dies_with_the_page() {
    let mut app = keyboard();
    stood(&mut app, "reports");
    let world = app.world_mut();
    let find = world
        .query::<(Entity, &Field)>()
        .iter(world)
        .find(|(_, field)| **field == Field::Find)
        .unwrap()
        .0;
    world
        .resource_mut::<InputFocus>()
        .set(find, FocusCause::Navigated);
    let later = Arc::new(Mutex::new(None));
    world.resource_mut::<Page>().paste = Some((find, ClipboardRead::Pending(later.clone())));
    app.update();
    assert!(page(&app).paste.is_some());
    key(&mut app, KeyCode::ArrowDown, Key::ArrowDown);
    assert_eq!(focused(&app), find);
    app.world_mut().resource_mut::<InputFocus>().clear();
    *later.lock().unwrap() = Some(Ok("late reply".into()));
    app.update();
    assert!(page(&app).paste.is_none());
    assert!(page(&app).desk.find().is_empty());

    stood(&mut app, "seasons gap ask");
    let field = focused(&app);
    let text = format!("A\r\nB\t{}", "é".repeat(100));
    app.world_mut().resource_mut::<Page>().paste = Some((field, ClipboardRead::Ready(Ok(text))));
    app.update();
    assert_eq!(
        app.world().get::<ShellField>(field).unwrap().value,
        format!("AB{}", "é".repeat(94))
    );
    let mut page = app.world_mut().resource_mut::<Page>();
    page.paste = Some((field, ClipboardRead::Ready(Ok("discard".into()))));
    page.close();
    assert!(page.paste.is_none());
}

#[test]
fn a_failed_copy_never_leaves_a_one_time_reply_in_the_lobby_queue() {
    for (spec, prefix) in [
        ("gateways part1 receipt", "brt_"),
        ("gateways part2 receipt", "bat_"),
    ] {
        let mut app = app();
        stood(&mut app, spec);
        assert!(says(&mut app, prefix));
        assert!(
            !app.world()
                .contains_resource::<bevy::clipboard::Clipboard>()
        );
        does(&mut app, Act::CopyReceipt);
        let lang = app.world().resource::<LobbyState>().lobby.lang();
        assert_eq!(
            page(&app).desk.said().unwrap().text,
            Phrase::ReportCopyFailed.text(lang)
        );
        assert!(app.world().resource::<LobbyState>().clipboard_out.is_none());
        escape(&mut app);
        assert!(!page(&app).is_open());
        assert!(!says(&mut app, prefix));
        assert!(app.world().resource::<LobbyState>().clipboard_out.is_none());
    }
}

#[test]
fn provider_input_never_reaches_a_text_node_or_the_confirmation() {
    let mut app = keyboard();
    stood(&mut app, "service part1 ask");
    writes(&mut app, Field::Reason, "https://provider.example");
    does(&mut app, Act::Go);
    assert!(page(&app).desk.asked().unwrap().hidden());
    let field = focused(&app);
    let example = "synthetic-input-for-ui-test-only";
    app.world_mut().resource_mut::<Page>().paste =
        Some((field, ClipboardRead::Ready(Ok(example.into()))));
    app.update();
    assert_eq!(app.world().get::<ShellField>(field).unwrap().value, example);
    assert!(!says(&mut app, example));
    assert!(says(&mut app, "••••"));
    does(&mut app, Act::Go);
    assert!(!says(&mut app, example));
    assert!(app.world().get::<ShellField>(field).is_none());
    assert!(!page(&app).desk.asked().unwrap().hidden());
}
