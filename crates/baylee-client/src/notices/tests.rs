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
