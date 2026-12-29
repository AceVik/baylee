use super::*;
use crate::DuelPhase;

#[test]
fn both_logs_claim_the_escape_frame_and_release_the_next() {
    for phase in [DuelPhase::Playing, DuelPhase::Finished] {
        let mut app = App::new();
        app.init_resource::<Questions>()
            .insert_resource(State::new(phase));
        install(&mut app);
        app.world_mut().write_message(crate::OpenLogAssistant);
        app.update();
        assert!(app.world().resource::<Questions>().open);
        assert!(app.world().resource::<Held>().0);
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::Escape,
            logical_key: Key::Escape,
            state: bevy::input::ButtonState::Pressed,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        app.update();
        assert!(!app.world().resource::<Questions>().open);
        assert!(app.world().resource::<Held>().0);
        app.update();
        assert!(!app.world().resource::<Held>().0);
    }
}

#[test]
fn closing_releases_the_editor_but_preserves_the_rendered_draft_until_exit() {
    let mut app = App::new();
    app.init_resource::<Time>()
        .insert_resource(UiFonts::default())
        .insert_resource(Questions {
            open: true,
            prompt: "Why now?".into(),
            ..default()
        });
    install(&mut app);
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_millis(32));
    app.update();
    let mut labels = app.world_mut().query::<&Text>();
    let mut visible = |app: &App| labels.iter(app.world()).any(|line| line.0 == "Why now?");
    assert!(visible(&app));
    app.world_mut().resource_mut::<Questions>().close();
    app.update();
    let editor = app.world().resource::<Editor>();
    assert!(editor.closed && editor.text.is_empty() && !editor.edits.pending());
    app.update();
    assert!(visible(&app));
    app.update();
    app.update();
    assert!(!visible(&app));
}

#[test]
fn bounded_single_line_paste_respects_selection_and_unicode() {
    let mut text = TextBuffer::new(&"🌕".repeat(400));
    insert(&mut text, "x", 400);
    assert_eq!(text.text().chars().count(), 400);
    text.select_all();
    insert(&mut text, "A\nB\tC", 400);
    assert_eq!(text.text(), "A B C");
    insert(&mut text, &"🌕".repeat(500), 400);
    assert_eq!(text.text().chars().count(), 400);
}

#[test]
fn templates_only_fill_empty_drafts_and_never_ask() {
    let mut editor = Editor::default();
    let mut q = Questions {
        open: true,
        ..default()
    };
    draft(
        &mut q,
        &mut editor,
        Action::Template(Phrase::LogRecap, Lang::De),
    );
    draft(
        &mut q,
        &mut editor,
        Action::Template(Phrase::LogStackQuestion, Lang::De),
    );
    assert_eq!(q.prompt, Phrase::LogRecap.text(Lang::De));
    assert_eq!(editor.text.text(), q.prompt);
    assert!(!q.requested && q.progress.is_none());
    q.progress = Some((1, 15));
    draft(&mut q, &mut editor, Action::Clear);
    assert!(!q.prompt.is_empty());
    q.progress = None;
    draft(&mut q, &mut editor, Action::Clear);
    assert!(q.prompt.is_empty());
    assert_eq!(editor.text.text(), q.prompt);
}

#[test]
fn both_sheets_accept_free_text_after_success_without_replacing_the_answer() {
    for phase in [DuelPhase::Playing, DuelPhase::Finished] {
        let mut app = App::new();
        app.init_resource::<Questions>()
            .insert_resource(State::new(phase));
        install(&mut app);
        app.world_mut().write_message(crate::OpenLogAssistant);
        app.update();
        let key = |logical_key, text| KeyboardInput {
            key_code: KeyCode::KeyW,
            logical_key,
            state: bevy::input::ButtonState::Pressed,
            text,
            repeat: false,
            window: Entity::PLACEHOLDER,
        };
        app.world_mut()
            .write_message(key(Key::Character("Why?".into()), Some("Why?".into())));
        app.update();
        let mut q = app.world_mut().resource_mut::<Questions>();
        assert_eq!(q.prompt, "Why?");
        q.accept("Because of the trigger.".to_owned());
        app.update();
        assert!(app.world().resource::<Editor>().text.is_empty());
        app.world_mut()
            .write_message(key(Key::Character("Which?".into()), Some("Which?".into())));
        app.update();
        let q = app.world().resource::<Questions>();
        assert_eq!(q.answer.as_deref(), Some("Because of the trigger."));
        assert_eq!(q.prompt, "Which?");
        assert!(!q.requested);
        app.world_mut().write_message(key(Key::Enter, None));
        app.update();
        let q = app.world().resource::<Questions>();
        assert!(q.requested);
        assert_eq!(q.thread.current, "Why?");
        assert_eq!(q.prompt, "Which?");
    }
}

#[test]
fn typing_selecting_and_clearing_leave_the_sheet_and_answer_mounted() {
    let mut app = App::new();
    app.init_resource::<Questions>()
        .insert_resource(UiFonts::default())
        .insert_resource(State::new(DuelPhase::Finished));
    install(&mut app);
    app.world_mut().write_message(crate::OpenLogAssistant);
    app.update();
    app.world_mut()
        .resource_mut::<Questions>()
        .accept("An ability triggered.".into());
    app.update();
    let key = |logical_key| KeyboardInput {
        key_code: KeyCode::KeyW,
        logical_key,
        state: bevy::input::ButtonState::Pressed,
        text: None,
        repeat: false,
        window: Entity::PLACEHOLDER,
    };
    let mut roots = app.world_mut().query_filtered::<Entity, With<Root>>();
    let root = roots.single(app.world()).unwrap();
    let mut replies = app
        .world_mut()
        .query_filtered::<Entity, With<motion::Reply>>();
    let reply = replies.single(app.world()).unwrap();
    let mut enabled = app
        .world_mut()
        .query_filtered::<&Action, Without<Disabled>>();
    let mut can_send = |app: &App| enabled.iter(app.world()).any(|a| matches!(a, Action::Ask));
    assert!(!can_send(&app));
    app.world_mut()
        .write_message(key(Key::Character("hy".into())));
    app.update();
    assert_eq!(roots.single(app.world()).unwrap(), root);
    assert!(can_send(&app));
    app.world_mut().write_message(key(Key::Home));
    app.update();
    assert_eq!(roots.single(app.world()).unwrap(), root);
    app.world_mut()
        .write_message(key(Key::Character("W".into())));
    app.update();
    assert_eq!(app.world().resource::<Questions>().prompt, "Why");
    assert_eq!(roots.single(app.world()).unwrap(), root);
    assert_eq!(replies.single(app.world()).unwrap(), reply);
    let mut labels = app.world_mut().query::<&Text>();
    let expected = Phrase::AssistCount.fill(Lang::En, &["3", "280"]);
    assert!(labels.iter(app.world()).any(|line| line.0 == expected));
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::ControlLeft);
    app.world_mut()
        .write_message(key(Key::Character("a".into())));
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(KeyCode::ControlLeft);
    app.world_mut().write_message(key(Key::Backspace));
    app.update();
    assert!(app.world().resource::<Questions>().prompt.is_empty());
    // AltGr+2 is `@` on a Spanish keyboard, not the second suggestion.
    let alt_gr = [KeyCode::ControlLeft, KeyCode::AltRight];
    for held in alt_gr {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(held);
    }
    app.world_mut().write_message(KeyboardInput {
        key_code: KeyCode::Digit2,
        ..key(Key::Character("@".into()))
    });
    app.update();
    for held in alt_gr {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(held);
    }
    assert_eq!(app.world().resource::<Questions>().prompt, "@");
    app.world_mut().write_message(key(Key::Backspace));
    app.update();
    assert!(app.world().resource::<Questions>().prompt.is_empty());
    assert_eq!(roots.single(app.world()).unwrap(), root);
    assert_eq!(replies.single(app.world()).unwrap(), reply);
    assert!(!can_send(&app));
}

#[test]
fn quoting_is_an_explicit_edit_and_changing_topic_forgets_context() {
    let mut q = Questions {
        open: true,
        prompt: "Why?".into(),
        ..default()
    };
    q.accept("An ability triggered.".into());
    let mut editor = Editor::default();
    draft(&mut q, &mut editor, Action::Quote);
    assert_eq!(q.prompt, "«An ability triggered.» ");
    assert!(!q.requested);
    act(&mut q, Action::NewTopic);
    assert!(q.answer.is_none() && q.thread.current.is_empty());
    assert!(!q.requested);
}

#[test]
fn previous_turn_invalidates_a_reply_and_tracks_latest_only_by_request() {
    let mut q = Questions {
        open: true,
        latest: 3,
        answer: Some("last".into()),
        ..default()
    };
    act(&mut q, Action::Earlier);
    assert!(q.answer.is_none());
    assert_eq!(ending(&q), 2);
    q.latest = 4;
    assert_eq!(ending(&q), 2);
    act(&mut q, Action::Later);
    assert_eq!(ending(&q), 3);
    act(&mut q, Action::Latest);
    assert_eq!(ending(&q), 4);
    q.progress = Some((1, 15));
    act(&mut q, Action::Earlier);
    assert_eq!(ending(&q), 4);
}

#[test]
fn another_turn_request_requires_its_own_confirmation() {
    let mut q = Questions {
        open: true,
        turns: 3,
        more: Some(2),
        prompt: "Why?".into(),
        ..default()
    };
    act(&mut q, Action::Ask);
    assert!(q.progress.is_none());
    assert_eq!(q.turns, 3);
    q.hold = Some(Phrase::AssistExhausted);
    act(&mut q, Action::Expand);
    assert!(q.progress.is_none());
}

#[test]
fn narrow_sheet_keeps_consent_and_treats_the_reply_as_inert_text() {
    let fonts = UiFonts::default();
    let kit = crate::report::form::kit_for(
        &fonts,
        Vec2::new(640., 440.),
        InputClass::Pointer,
        Lang::De,
        1.,
    );
    let reply = "[button](https://example.invalid)";
    let q = Questions {
        open: true,
        prompt: "Warum?".into(),
        via: "Central".into(),
        latest: 7,
        answer: Some(reply.into()),
        evidence: vec![(3, 5, crate::LogMarkKind::Cause)],
        evidence_text: vec!["Draw a card".into()],
        ..default()
    };
    let mut world = World::new();
    sheet(&mut world.commands(), kit, &q, ());
    world.flush();
    for expected in [
        Phrase::LogQuestionConsent.text(Lang::De),
        Phrase::LogQuestionCaution.text(Lang::De),
        reply,
    ] {
        assert!(
            world
                .query::<&Text>()
                .iter(&world)
                .any(|line| line.0 == expected)
        );
    }
    assert_eq!(
        world
            .query::<&Action>()
            .iter(&world)
            .filter(|a| matches!(a, Action::Jump(0)))
            .count(),
        1
    );
    assert!(
        world
            .query::<&Text>()
            .iter(&world)
            .any(|s| s.0.contains("#3–5"))
    );
    assert_eq!(
        world
            .query::<&Action>()
            .iter(&world)
            .filter(|a| matches!(a, Action::Ask))
            .count(),
        1
    );
}

/// A phone's keyboard and an input method write into the field that says it has
/// the caret; a raw-key field that does not say so cannot be typed into in a
/// browser.
#[test]
fn an_open_question_says_that_it_has_the_caret() {
    use crate::softkeys::{Place, SoftKeyboard};
    let mut app = App::new();
    app.init_resource::<Questions>()
        .init_resource::<SoftKeyboard>()
        .insert_resource(State::new(DuelPhase::Playing));
    install(&mut app);
    app.update();
    assert!(app.world().resource::<SoftKeyboard>().served().is_none());
    app.world_mut().write_message(crate::OpenLogAssistant);
    app.update();
    app.update();
    let served = app.world().resource::<SoftKeyboard>().served().unwrap();
    assert_eq!(served.place, Place::Assistant);
}
