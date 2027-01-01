use super::card::{SAID_MAX_HEIGHT, WORDS_MAX_HEIGHT};
use super::*;
use crate::ui_button::{UiButton, testing};
use baylee_client_core::social::{ChatPhrase, ConvId};
use bevy::picking::pointer::{PointerAction, PointerButton, PointerId};

fn conversation() -> ConvId {
    ConvId::Table {
        game: "notice-test".into(),
    }
}

fn message() -> What {
    What::Social(ChatToast {
        phrase: ChatPhrase::ToastGroupLine,
        args: vec!["Somebody".into(), "hello".into()],
        about: About::Chat(conversation()),
        actions: Vec::new(),
        until_answered: false,
        line: None,
    })
}

/// Draws the lane and answers its presses, with no session behind it.
fn app() -> App {
    let mut app = testing::app();
    app.init_resource::<SocialHost>()
        .init_resource::<UiFonts>()
        .init_resource::<ChatUi>()
        .init_resource::<Notices>()
        .add_systems(Update, (presses, draw).chain());
    app.world_mut().resource_mut::<Notices>().lane.file(
        About::Chat(conversation()),
        message(),
        false,
    );
    app.update();
    app
}

fn control(app: &mut App, want: &NoticePress) -> Entity {
    app.world_mut()
        .query::<(Entity, &NoticePress)>()
        .iter(app.world())
        .find_map(|(entity, press)| (press == want).then_some(entity))
        .expect("a drawn control")
}

fn standing(app: &App) -> Vec<(u64, u32)> {
    let lane = &app.world().resource::<Notices>().lane;
    lane.up(false).map(|i| (i.id, i.count)).collect()
}

fn pointer(app: &mut App, at: Entity, action: PointerAction) {
    testing::frame(app, PointerId::Mouse, Some(at), &[action]);
}

#[test]
fn a_press_on_a_notice_opens_its_conversation_once_on_release() {
    let mut app = app();
    let open = control(&mut app, &NoticePress::Open(1));
    assert!(app.world().get::<UiButton>(open).is_some());
    pointer(&mut app, open, PointerAction::Press(PointerButton::Primary));
    assert!(app.world().resource::<SocialHost>().asks.is_empty());
    assert_eq!(standing(&app), [(1, 1)]);
    pointer(
        &mut app,
        open,
        PointerAction::Release(PointerButton::Primary),
    );
    assert_eq!(
        app.world().resource::<SocialHost>().asks,
        [UiAsk::Open(conversation())]
    );
    assert!(standing(&app).is_empty());
    assert!(app.world().get_entity(open).is_err(), "its card is gone");
    testing::frame(&mut app, PointerId::Mouse, None, &[]);
    assert_eq!(app.world().resource::<SocialHost>().asks.len(), 1);
}

#[test]
fn the_words_have_a_ceiling_and_clip_below_it() {
    let mut app = app();
    let open = control(&mut app, &NoticePress::Open(1));
    let node = app.world().get::<Node>(open).expect("the words' box");
    assert!(
        matches!(node.max_height, Val::Px(h) if h > 0.0 && h <= WORDS_MAX_HEIGHT * 2.0),
        "{:?}",
        node.max_height
    );
    assert_eq!(node.overflow, Overflow::clip());
}

/// What the lobby says may be an administrator's reason, which is read to its
/// end: it has room for twelve lines, and a ceiling all the same.
#[test]
fn what_the_lobby_says_has_room_for_a_reason() {
    let mut app = app();
    let said = "a table was closed. ".repeat(17);
    app.world_mut().resource_mut::<Notices>().lane.file(
        About::Trouble,
        What::Said(Tone::Refusal, said.clone()),
        false,
    );
    app.update();
    let world = app.world_mut();
    let words = world
        .query::<(&Text, &ChildOf)>()
        .iter(world)
        .find_map(|(text, of)| (text.0 == said).then_some(of.parent()))
        .expect("the words");
    let node = world.get::<Node>(words).expect("their box");
    let Val::Px(high) = node.max_height else {
        panic!("a ceiling: {:?}", node.max_height)
    };
    let five_lines = WORDS_MAX_HEIGHT * (high / SAID_MAX_HEIGHT);
    assert!(high >= five_lines * 12.0 / 5.0, "{high}");
    assert_eq!(node.overflow, Overflow::clip());
}

/// The harness's driver finds a card's cross by its spelling, and the
/// release's profile training clears the lane with it.
#[test]
fn the_harness_knows_a_cards_cross_and_nothing_else_by_its_spelling() {
    let mut app = app();
    let crosses: Vec<_> = app
        .world_mut()
        .query::<&NoticePress>()
        .iter(app.world())
        .filter(|press| format!("{press:?}").starts_with(baylee_client_e2e::CLOSE_NOTICE))
        .cloned()
        .collect();
    assert_eq!(crosses, [NoticePress::Close(1)]);
}

#[test]
fn the_cross_waits_for_release_and_opens_nothing() {
    let mut app = app();
    let close = control(&mut app, &NoticePress::Close(1));
    pointer(
        &mut app,
        close,
        PointerAction::Press(PointerButton::Primary),
    );
    assert_eq!(standing(&app).len(), 1, "it still blocks what is under it");
    pointer(
        &mut app,
        close,
        PointerAction::Release(PointerButton::Primary),
    );
    assert!(standing(&app).is_empty());
    assert!(app.world().resource::<SocialHost>().asks.is_empty());
}

#[test]
fn a_right_click_neither_dismisses_nor_opens() {
    let mut app = app();
    for press in [NoticePress::Open(1), NoticePress::Close(1)] {
        let target = control(&mut app, &press);
        for action in [
            PointerAction::Press(PointerButton::Secondary),
            PointerAction::Release(PointerButton::Secondary),
        ] {
            pointer(&mut app, target, action);
        }
        assert_eq!(standing(&app).len(), 1);
        assert!(app.world().resource::<SocialHost>().asks.is_empty());
    }
    assert_eq!(
        app.world().resource::<testing::Activations>().0.len(),
        2,
        "native Activate events were actually delivered"
    );
}

/// The card under a finger was rebuilt for another notice between down and
/// up: that press answers neither.
#[test]
fn a_card_rebuilt_under_a_press_is_not_pressed() {
    let mut app = app();
    let old = control(&mut app, &NoticePress::Open(1));
    pointer(&mut app, old, PointerAction::Press(PointerButton::Primary));
    {
        let mut notices = app.world_mut().resource_mut::<Notices>();
        notices.lane.take(1);
        notices
            .lane
            .file(About::Chat(conversation()), message(), false);
    }
    app.update();
    let new = control(&mut app, &NoticePress::Open(2));
    testing::frame(&mut app, PointerId::Mouse, Some(new), &[]);
    pointer(
        &mut app,
        new,
        PointerAction::Release(PointerButton::Primary),
    );
    assert!(app.world().resource::<SocialHost>().asks.is_empty());
    assert_eq!(standing(&app).len(), 1);
    testing::click(&mut app, new);
    assert_eq!(app.world().resource::<SocialHost>().asks.len(), 1);
}

#[test]
fn more_of_the_same_is_one_card_with_a_count() {
    let mut app = app();
    for _ in 0..2 {
        app.world_mut().resource_mut::<Notices>().lane.file(
            About::Chat(conversation()),
            message(),
            false,
        );
    }
    app.update();
    assert_eq!(standing(&app), [(1, 3)]);
    let crosses = app
        .world_mut()
        .query::<&NoticePress>()
        .iter(app.world())
        .filter(|p| matches!(p, NoticePress::Close(_)))
        .count();
    assert_eq!(crosses, 1);
    assert!(
        app.world_mut()
            .query::<&Text>()
            .iter(app.world())
            .any(|t| t.0 == "3")
    );
}

#[test]
fn a_private_notice_has_a_return_address_and_no_chat() {
    use baylee_client_core::i18n::Phrase;
    use baylee_client_core::manage::notices::TableLine;
    let mut state = LobbyState::default();
    let mut notices = Notices::default();
    state.lobby.hear(
        Vec::new(),
        vec![TableLine {
            id: "private".into(),
            private: true,
            text: "Hello".into(),
            ..TableLine::default()
        }],
    );
    from_the_administration(&mut notices, &state);
    let item = notices.lane.up(true).next().unwrap();
    assert!(matches!(item.about, About::Administration { .. }));
    let What::Private(text) = &item.what else {
        panic!()
    };
    assert!(text.contains("Hello"));
    assert!(text.contains(Phrase::ReportKindFeedback.text(state.lobby.lang())));
}

/// What the administration tells is shown once each, for as long as the
/// gateway lists it, and a line to the table also while the player is asked.
#[test]
fn what_the_administration_says_comes_up_once_and_goes_when_it_is_taken_back() {
    use baylee_client_core::manage::notices::{Announcement, TableLine};
    let mut state = LobbyState::default();
    let mut notices = Notices::default();
    let said = |id: &str, weight: Weight| Announcement {
        id: id.into(),
        weight,
        text: format!("{id} says"),
        ..Announcement::default()
    };
    let line = TableLine {
        id: "line".into(),
        text: "Two minutes".into(),
        ..TableLine::default()
    };
    let up = |notices: &Notices, held: bool| {
        notices
            .lane
            .up(held)
            .map(|item| match &item.what {
                What::Announced(_, text) | What::ToTheTable(text) => text.clone(),
                what => panic!("{what:?}"),
            })
            .collect::<Vec<_>>()
    };
    state.lobby.hear(
        vec![said("new", Weight::Note), said("old", Weight::Warning)],
        vec![line.clone()],
    );
    from_the_administration(&mut notices, &state);
    assert_eq!(up(&notices, false), ["Two minutes", "new says", "old says"]);
    // Over a question only what is of the next minutes.
    assert_eq!(up(&notices, true), ["Two minutes", "old says"]);
    assert_eq!(notices.cues.len(), 2, "a note makes no sound");
    // Put away, it does not come back with the next push.
    let first = notices.lane.up(false).next().expect("a card").id;
    notices.lane.take(first);
    from_the_administration(&mut notices, &state);
    assert_eq!(up(&notices, false), ["new says", "old says"]);
    // Taken back, it goes; and the id is forgotten with it.
    state
        .lobby
        .hear(vec![said("new", Weight::Note)], vec![line]);
    from_the_administration(&mut notices, &state);
    assert_eq!(up(&notices, false), ["new says"]);
    assert_eq!(notices.told, ["new", "line"]);
    state.lobby.hear(Vec::new(), Vec::new());
    from_the_administration(&mut notices, &state);
    assert!(notices.lane.is_empty() && notices.told.is_empty());
}

/// The bell's list and the cards never say the same thing side by side; what
/// the lobby answered is not in the list and stays.
#[test]
fn the_open_bell_takes_its_lines_off_the_screen() {
    let mut state = LobbyState::default();
    let mut notices = Notices {
        place: Place::Lobby,
        ..Notices::default()
    };
    let lane = &mut notices.lane;
    lane.file(About::Chat(conversation()), message(), true);
    lane.file(
        About::MyTable,
        What::Table(baylee_client_core::lobby::strips::BellItem::Filled),
        false,
    );
    let refusal = What::Said(Tone::Refusal, "No".into());
    lane.file(About::Trouble, refusal.clone(), false);
    behind_the_bell(&mut notices, &state);
    assert_eq!(notices.lane.up(false).count(), 3);
    state.header_menu = Some(crate::lobby::HeaderMenu::Bell);
    behind_the_bell(&mut notices, &state);
    let left: Vec<_> = notices.lane.up(false).map(|item| &item.what).collect();
    assert_eq!(left, [&refusal]);
}

/// At a table there is room for one card: what is said at once comes up one
/// after the other, and a note once the player owes no answer.
#[test]
fn at_a_table_each_announcement_has_its_turn() {
    use baylee_client_core::manage::notices::{Announcement, TableLine};
    use baylee_client_core::notices::STANDS;
    let mut state = LobbyState::default();
    let said = |id: &str, weight: Weight| Announcement {
        id: id.into(),
        weight,
        text: id.into(),
        ..Announcement::default()
    };
    let line = TableLine {
        id: "line".into(),
        text: "line".into(),
        ..TableLine::default()
    };
    state.lobby.hear(
        vec![
            said("note", Weight::Note),
            said("update", Weight::Maintenance),
            said("warning", Weight::Warning),
        ],
        vec![line],
    );
    let mut notices = Notices {
        place: Place::Table,
        ..Notices::default()
    };
    let mut seen = Vec::new();
    for deciding in [true, true, true, true, false, false] {
        from_the_administration(&mut notices, &state);
        let most = room(notices.place);
        seen.extend(
            notices
                .lane
                .up(deciding)
                .take(most)
                .map(|item| match &item.what {
                    What::Announced(_, text) | What::ToTheTable(text) => text.clone(),
                    what => panic!("{what:?}"),
                }),
        );
        notices.lane.step(STANDS + 0.1, deciding, most);
    }
    assert_eq!(seen, ["line", "update", "warning", "note"]);
}

/// The countdown stands while a maintenance is announced, changes its words
/// alone, and goes with the announcement.
#[test]
fn a_maintenance_is_counted_down_to_in_one_plate() {
    use baylee_client_core::manage::desk::moments;
    use baylee_client_core::manage::notices::Announcement;
    let mut app = testing::app();
    app.init_resource::<UiFonts>()
        .init_resource::<Notices>()
        .init_resource::<LobbyState>()
        .add_systems(Update, countdown::draw);
    let announce = |app: &mut App, at: Option<i64>| {
        let said = at.map(|at| Announcement {
            id: "m".into(),
            weight: Weight::Maintenance,
            text: "An update".into(),
            starts_at: moments::written(at),
            ..Announcement::default()
        });
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.hear(said.into_iter().collect(), Vec::new());
        app.update();
        app.update();
    };
    let words = |app: &mut App| {
        app.world_mut()
            .query_filtered::<(Entity, &Text), With<countdown::Left>>()
            .iter(app.world())
            .map(|(entity, text)| (entity, text.0.clone()))
            .collect::<Vec<_>>()
    };
    assert!(words(&mut app).is_empty());
    let now = crate::wallclock::unix();
    announce(&mut app, Some(now + 900));
    let first = words(&mut app);
    assert_eq!(first.len(), 1);
    assert!(first[0].1.contains("in 1"), "{first:?}");
    announce(&mut app, Some(now + 300));
    let later = words(&mut app);
    assert_eq!(later[0].0, first[0].0, "the plate stands");
    assert_ne!(later[0].1, first[0].1);
    announce(&mut app, Some(now - 5));
    assert_eq!(
        words(&mut app)[0].1,
        baylee_client_core::i18n::Phrase::MaintenanceNow.text(Lang::En)
    );
    announce(&mut app, None);
    assert!(words(&mut app).is_empty());
}

#[test]
fn a_new_line_keeps_the_card_and_both_press_targets() {
    let mut app = app();
    let body = control(&mut app, &NoticePress::Open(1));
    let close = control(&mut app, &NoticePress::Close(1));
    for _ in 0..3 {
        app.world_mut().resource_mut::<Notices>().lane.file(
            About::Chat(conversation()),
            message(),
            false,
        );
        app.update();
        assert_eq!(control(&mut app, &NoticePress::Open(1)), body);
        assert_eq!(control(&mut app, &NoticePress::Close(1)), close);
    }
    assert_eq!(standing(&app), [(1, 4)]);
}

#[test]
fn the_folded_count_does_not_open_the_conversation_below_it() {
    use crate::lobby::{HeaderPress, Press};
    let mut app = app();
    app.insert_resource(crate::shellkit::InputClass::Touch);
    let world = app.world_mut();
    world
        .query::<&mut Window>()
        .single_mut(world)
        .unwrap()
        .resolution
        .set(844., 390.);
    app.world_mut().resource_mut::<Notices>().lane.file(
        About::Chat(ConvId::Group { id: "more".into() }),
        message(),
        false,
    );
    app.update();
    let world = app.world_mut();
    let pill = world
        .query::<(Entity, &Press)>()
        .iter(world)
        .find_map(|(e, p)| matches!(p, Press::Header(HeaderPress::Bell)).then_some(e))
        .expect("count opens the bell");
    assert!(world.resource::<Notices>().on_glass);
    pointer(&mut app, pill, PointerAction::Press(PointerButton::Primary));
    pointer(
        &mut app,
        pill,
        PointerAction::Release(PointerButton::Primary),
    );
    assert!(app.world().resource::<SocialHost>().asks.is_empty());
    assert_eq!(standing(&app).len(), 2);
}

#[test]
fn the_fourth_is_one_line_and_table_cards_have_no_reply_field() {
    let mut app = app();
    let original = app.world().resource::<Notices>().cards.get(&1).unwrap().0;
    for n in 0..4 {
        app.world_mut().resource_mut::<Notices>().lane.file(
            About::Chat(ConvId::Group {
                id: format!("group-{n}"),
            }),
            message(),
            false,
        );
    }
    app.update();
    let notices = app.world().resource::<Notices>();
    // The previously visible card stays mounted while it is folded.
    assert_eq!(notices.cards.get(&1).unwrap().0, original);
    assert_eq!(
        app.world().get::<Visibility>(original),
        Some(&Visibility::Hidden)
    );
    assert_eq!(
        app.world().get::<Node>(original).unwrap().position_type,
        PositionType::Absolute
    );
    let shown = notices
        .cards
        .entities()
        .iter()
        .filter(|&&e| app.world().get::<Visibility>(e) != Some(&Visibility::Hidden))
        .count();
    assert_eq!(shown, 3);
    assert_eq!(notices.drawn.as_ref().unwrap().extra, 2);
    let more = notices.more.expect("overflow line");
    app.world_mut().resource_mut::<Notices>().lane.file(
        About::Chat(ConvId::Group {
            id: "another".into(),
        }),
        message(),
        false,
    );
    app.update();
    let notices = app.world().resource::<Notices>();
    assert_eq!(notices.more, Some(more));
    assert_eq!(notices.drawn.as_ref().unwrap().extra, 3);
    app.world_mut().resource_mut::<Notices>().place = Place::Table;
    app.update();
    let notices = app.world().resource::<Notices>();
    assert_eq!(notices.cards.entities().len(), 1);
    assert!(notices.more.is_none());
    assert!(
        !app.world_mut()
            .query::<&NoticePress>()
            .iter(app.world())
            .any(|p| matches!(p, NoticePress::Reply(_)))
    );
}
