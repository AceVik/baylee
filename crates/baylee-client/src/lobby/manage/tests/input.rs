//! Exercise the report keys with the shell's ordinary focus walker installed.
use super::*;
use crate::shellkit::focus::{self, WalkerYields};
use bevy::clipboard::ClipboardRead;
use bevy::input_focus::FocusCause;

fn keyboard() -> App {
    let mut app = app();
    focus::install(&mut app);
    crate::shellkit::entry::install::<writing::Writing>(&mut app);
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
                writing::keys.after(FocusSystems),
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
        Some(&Field::Line(0))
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

    let mut page = app.world_mut().resource_mut::<Page>();
    page.paste = Some((find, ClipboardRead::Ready(Ok("discard".into()))));
    page.close();
    assert!(page.paste.is_none());
}

/// Types `text` a key at a time.
fn types(app: &mut App, text: &str) {
    for c in text.chars() {
        let text = c.to_string();
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::KeyX,
            logical_key: Key::Character(text.as_str().into()),
            state: ButtonState::Pressed,
            text: Some(text.as_str().into()),
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        app.update();
    }
}

#[test]
fn a_line_has_a_caret_and_enter_goes_on_to_the_answer() {
    let mut app = keyboard();
    stood(&mut app, "seasons gap ask");
    assert_eq!(
        app.world().get::<Field>(focused(&app)),
        Some(&Field::Line(0))
    );
    types(&mut app, "Wnter");
    for _ in 0..4 {
        key(&mut app, KeyCode::ArrowLeft, Key::ArrowLeft);
    }
    types(&mut app, "i");
    assert_eq!(written(&app, 0), "Winter");
    key(&mut app, KeyCode::Delete, Key::Delete);
    assert_eq!(written(&app, 0), "Witer");
    let asked = page(&app).desk.asked().unwrap();
    assert_eq!(asked.text(0), "Witer", "the form has it with every key");
    // The longest name Central takes, and not a letter more.
    let (most, _) = asked.room(0);
    writes(&mut app, Field::Line(0), &"é".repeat(most + 7));
    assert_eq!(written(&app, 0).chars().count(), most);
    key(&mut app, KeyCode::Enter, Key::Enter);
    assert_eq!(action(&app), &Action::Do(Act::Go));
    assert!(!page(&app).desk.asked().unwrap().sent, "one sees it first");
    escape(&mut app);
    assert!(page(&app).desk.asked().is_none());
    assert_eq!(written(&app, 0), "");
}

#[test]
fn a_wrong_line_takes_the_caret_and_the_others_keep_their_place() {
    let mut app = keyboard();
    stood(&mut app, "broadcasts ask");
    let fields = |app: &mut App| {
        let world = app.world_mut();
        let mut all: Vec<_> = (world.query::<(&Field, Entity)>().iter(world))
            .filter_map(|(field, entity)| match field {
                Field::Line(at) => Some((*at, entity)),
                _ => None,
            })
            .collect();
        all.sort_unstable();
        all
    };
    let before = fields(&mut app);
    assert!(before.len() > 2, "{before:?}");
    let lines = page(&app).desk.asked().unwrap().said(Lang::En).lines;
    for (at, line) in lines.iter().enumerate() {
        use baylee_client_core::manage::desk::orders::Asks;
        if let Asks::Written { short, .. } = line.asks {
            // A day without a moment is none.
            let text = if short { "2027-01-04" } else { "Snow falls." };
            writes(&mut app, Field::Line(u8::try_from(at).unwrap()), text);
        }
    }
    does(&mut app, Act::Go);
    let after = page(&app).desk.asked().expect("it was not taken");
    let wrong = after.said(Lang::En).lines.iter().position(|l| l.wrong);
    let wrong = u8::try_from(wrong.expect("a line is wrong")).unwrap();
    assert_eq!(
        app.world().get::<Field>(focused(&app)),
        Some(&Field::Line(wrong))
    );
    for ((at, was), (_, is)) in before.into_iter().zip(fields(&mut app)) {
        assert_eq!(was != is, at == wrong, "line {at} was drawn anew");
    }
    assert_eq!(written(&app, usize::from(wrong)), "2027-01-04");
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
fn provider_input_never_reaches_a_text_node() {
    use baylee_client_core::manage::desk::orders::Asks;
    let mut app = keyboard();
    let secret = (1..9).find_map(|which| {
        stood(&mut app, &format!("service part1 ask{which}"));
        let lines = page(&app).desk.asked()?.said(Lang::En).lines;
        let secret = |line: &_| matches!(line, Asks::Written { secret: true, .. });
        lines.iter().position(|line| secret(&line.asks))
    });
    let line = u8::try_from(secret.expect("the provider's key")).unwrap();
    let field = {
        let world = app.world_mut();
        let mut fields = world.query::<(Entity, &Field)>();
        fields
            .iter(world)
            .find(|(_, field)| **field == Field::Line(line))
            .unwrap()
            .0
    };
    let mut focus = app.world_mut().resource_mut::<InputFocus>();
    focus.set(field, FocusCause::Navigated);
    app.update();
    let example = "synthetic";
    types(&mut app, example);
    app.update();
    assert_eq!(written(&app, usize::from(line)), example);
    assert!(!says(&mut app, example));
    assert!(says(&mut app, &"•".repeat(example.len())));
    escape(&mut app);
    assert!(!says(&mut app, "•"));
    assert_eq!(written(&app, usize::from(line)), "");
}
