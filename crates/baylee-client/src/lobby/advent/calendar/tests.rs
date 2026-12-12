use super::{Book, Screen, api};
use api::{Door, DoorState, Request, Response};

#[test]
fn advent_door_intro_card_shows_real_engine_puzzle_and_replay_in_both_languages() {
    use crate::{
        advent_duel::{AdventCommand, puzzle_meta},
        hud::UiFonts,
        lobby::advent::{Action, puzzle},
        shellkit::controls::Kit,
    };
    use bevy::{ecs::system::RunSystemOnce, prelude::*};

    let meta = puzzle_meta(1).expect("door 1 catalog meta");
    for (state, german) in [
        (DoorState::Open, true),
        (DoorState::Open, false),
        (DoorState::Claimed, true),
        (DoorState::Claimed, false),
    ] {
        let mut app = App::new();
        let mut book = Book::default();
        book.accept(Request::CurrentCalendar {}, Ok(canonical(OPEN, state)));
        book.screen = Screen::Door(1);
        app.insert_resource(book).add_message::<AdventCommand>();
        app.world_mut()
            .run_system_once(move |mut cmd: Commands, book: Res<Book>| {
                let root = cmd.spawn(Node::default()).id();
                let fonts = UiFonts::default();
                let kit = Kit {
                    fonts: &fonts,
                    m: crate::lobby::header::kit_metrics(1100., 720., default(), default()),
                    language: if german {
                        baylee_client_core::Lang::De
                    } else {
                        baylee_client_core::Lang::En
                    },
                };
                puzzle::draw(&mut cmd, root, kit, &book, 1);
            })
            .unwrap();
        let world = app.world_mut();
        let texts = world
            .query::<&Text>()
            .iter(world)
            .map(|t| t.0.clone())
            .collect::<Vec<_>>();
        let expected_cta = match (state, german) {
            (DoorState::Open, true) => "Türchen 1 starten",
            (DoorState::Open, false) => "Start door 1",
            (_, true) => "Nochmal spielen",
            (_, false) => "Play again",
        };
        let expected_title = meta.title.pick(german);
        let expected_goal = meta.goal.pick(german);
        for line in [
            if german { "Tür 1" } else { "Door 1" },
            expected_title,
            expected_goal,
            expected_cta,
        ] {
            assert!(
                texts.iter().any(|t| t == line),
                "{line:?} absent from {texts:?}"
            );
        }
        assert!(
            world
                .query::<&Action>()
                .iter(world)
                .any(|a| matches!(a, Action::PlayDoor { door: 1, .. })),
            "PlayDoor action missing for {state:?}"
        );
        assert!(
            texts.iter().all(|s| !s.contains('{') && !s.contains('}')),
            "{texts:?}"
        );
    }
}

#[test]
fn physical_clicks_open_the_full_width_plaque_and_its_shell_controls() {
    use crate::{
        hud::UiFonts,
        lobby::{
            advent::{Action, draw, seasonal},
            deck_appearance::EquipReward,
            header::kit_metrics,
        },
        shellkit::{controls::Kit, focus::Activated},
        ui_button::testing,
    };
    use bevy::{ecs::system::RunSystemOnce, prelude::*};
    let mut app = testing::app();
    let mut book = Book::default();
    book.accept(
        Request::CurrentCalendar {},
        Ok(canonical(OPEN, DoorState::Open)),
    );
    app.insert_resource(book)
        .add_message::<Activated>()
        .add_message::<EquipReward>()
        .add_message::<crate::advent_duel::AdventCommand>()
        .add_systems(Update, draw::actions);
    let (plaque, gallery) = app
        .world_mut()
        .run_system_once(|mut commands: Commands| {
            let fonts = UiFonts::default();
            let kit = Kit {
                fonts: &fonts,
                m: kit_metrics(1100., 720., default(), default()),
                language: baylee_client_core::Lang::En,
            };
            (
                seasonal::plaque(&mut commands, kit),
                draw::button(&mut commands, kit, "Gallery", Action::Gallery, "gallery", 0),
            )
        })
        .unwrap();
    app.update();
    let fixed = app.world().get::<Node>(plaque).unwrap().clone();
    assert_eq!(fixed.width, percent(100.));
    testing::click(&mut app, plaque);
    assert_eq!(app.world().resource::<Book>().screen, Screen::Calendar);
    testing::click(&mut app, gallery);
    assert_eq!(app.world().resource::<Book>().screen, Screen::Gallery);
    assert_eq!(app.world().get::<Node>(plaque).unwrap(), &fixed);
}

const DAY: i64 = 86400;
// 1 December 2026 00:00 UTC and the server-selected close, 7 January midnight.
const OPEN: i64 = 1_796_083_200;
const CLOSE: i64 = OPEN + 37 * DAY;
fn canonical(now: i64, state: DoorState) -> Response {
    Response::Calendar {
        year: 2026,
        starts_at: OPEN,
        closes_at: CLOSE,
        now,
        hero: None,
        doors: (1..=24)
            .map(|door| Door {
                door,
                state: if door == 1 { state } else { DoorState::Locked },
                enables_at: OPEN + i64::from(door - 1) * DAY,
            })
            .collect(),
    }
}
#[test]
fn fresh_clients_use_centrals_year_through_new_year_and_close_at_the_authoritative_boundary() {
    for (now, eligible) in [
        (OPEN - 1, false),
        (OPEN, true),
        (OPEN + 30 * DAY, true),
        (OPEN + 31 * DAY, true),
        (CLOSE - 1, true),
        (CLOSE, false),
    ] {
        let mut book = Book::default();
        book.accept(
            Request::CurrentCalendar {},
            Ok(canonical(now, DoorState::Open)),
        );
        assert_eq!(book.year(), 2026);
        assert_eq!(book.released(), eligible);
        book.screen = Screen::Calendar;
        book.retry();
        assert!(
            book.work
                .iter()
                .any(|r| matches!(r, Request::CurrentCalendar {}))
        );
    }
    let mut missing = Book::default();
    missing.accept(Request::CurrentCalendar {}, Ok(Response::NoCalendar {}));
    assert!(!missing.released());
}
#[test]
fn an_unrevealed_solved_door_remains_collectible_and_drives_the_attention_state() {
    let mut book = Book::default();
    book.accept(
        Request::CurrentCalendar {},
        Ok(canonical(OPEN + DAY, DoorState::Solved)),
    );
    assert!(book.unsolved());
    assert!(book.work.iter().any(|r| matches!(
        r,
        Request::Claim {
            year: 2026,
            door: 1
        }
    )));
    let mut late = Book::default();
    late.accept(
        Request::Calendar { year: 2026 },
        Ok(canonical(CLOSE, DoorState::Solved)),
    );
    assert!(!late.released());
    assert!(late.work.iter().any(|r| matches!(
        r,
        Request::Claim {
            year: 2026,
            door: 1
        }
    )));
}

fn reward(id: u8) -> api::Reward {
    api::Reward {
        id: [id; 16],
        kind: api::Kind::Sleeve,
        title: api::Text {
            de: "Test".into(),
            en: "Test".into(),
        },
        asset: api::AssetMeta {
            mat_framing: None,
            mime: api::Mime::Webp,
            tier: api::Finish::Standard,
            digest: [id; 32],
            size: 16,
            width: 2,
            height: 2,
        },
        year: 2026,
        door: id,
        earned_at: OPEN + i64::from(id) * DAY,
    }
}
#[test]
fn pagination_keeps_the_published_gallery_intact_until_the_final_page() {
    let mut book = Book::default();
    let one = api::collection::Item::from(reward(1));
    let two = api::collection::Item::from(reward(2));
    book.accept(
        Request::Collection { after: None },
        Ok(Response::Collection {
            items: vec![one.clone()],
            next: None,
        }),
    );
    let unchanged = book.revision;
    book.accept(
        Request::Collection { after: None },
        Ok(Response::Collection {
            items: vec![two.clone()],
            next: Some(two.id),
        }),
    );
    assert_eq!(book.inventory, std::slice::from_ref(&one));
    assert_eq!(book.revision, unchanged);
    book.accept(
        Request::Collection {
            after: Some(two.id),
        },
        Err(baylee_account::Error::Unavailable),
    );
    assert!(book.inventory_retry.is_some());
    assert_eq!(book.inventory, std::slice::from_ref(&one));
    book.accept(
        Request::Collection { after: None },
        Ok(Response::Collection {
            items: vec![two.clone()],
            next: Some(two.id),
        }),
    );
    book.accept(
        Request::Collection {
            after: Some(two.id),
        },
        Ok(Response::Collection {
            items: vec![one.clone()],
            next: None,
        }),
    );
    assert_eq!(book.inventory, vec![two, one]);
    assert!(book.inventory_retry.is_none());
}
#[test]
fn repeat_calendar_refresh_and_late_previous_year_submit_do_not_repaint_a_door() {
    let mut book = Book::default();
    book.accept(
        Request::CurrentCalendar {},
        Ok(canonical(OPEN, DoorState::Open)),
    );
    book.screen = Screen::Door(1);
    let revision = book.revision;
    book.accept(
        Request::CurrentCalendar {},
        Ok(canonical(OPEN + 2, DoorState::Open)),
    );
    assert_eq!(book.revision, revision);
    book.accept(
        Request::Submit {
            year: 2025,
            door: 1,
            line: api::puzzle::Line(Vec::new()),
        },
        Ok(Response::Submission { won: true }),
    );
    assert_eq!(book.revision, revision);
    assert_eq!(book.door(1).unwrap().state, DoorState::Open);
    book.accept(
        Request::Submit {
            year: 2026,
            door: 1,
            line: api::puzzle::Line(Vec::new()),
        },
        Ok(Response::Submission { won: true }),
    );
    assert_eq!(book.screen, Screen::Door(1));
    assert_eq!(book.door(1).unwrap().state, DoorState::Claimed);
    assert!(!book.unsolved());
    let revision = book.revision;
    book.accept(
        Request::CurrentCalendar {},
        Ok(canonical(OPEN + 5, DoorState::Claimed)),
    );
    assert_eq!(book.revision, revision);
}

/// The plaque stands from the lobby's first frame on the window the last
/// session was told, a press on it is answered once Central's own answer
/// arrives, and that answer rules (owner, 02.12.2026: the plaque popped in
/// late and pushed the modes down).
#[test]
fn the_plaque_stands_on_last_sessions_season_until_central_answers() {
    use crate::{
        hud::UiFonts,
        lobby::{
            advent::{seasonal, unix_now},
            deck_appearance::EquipReward,
            header::kit_metrics,
        },
        shellkit::{controls::Kit, focus::Activated},
        ui_button::testing,
    };
    use bevy::{ecs::system::RunSystemOnce, prelude::*};
    let now = unix_now();
    let mut app = testing::app();
    let book = Book {
        hint: Some((now - DAY, now + DAY)),
        ..Book::default()
    };
    assert!(book.offered() && !book.released());
    app.insert_resource(book)
        .add_message::<Activated>()
        .add_message::<EquipReward>()
        .add_message::<crate::advent_duel::AdventCommand>()
        .add_systems(Update, crate::lobby::advent::draw::actions);
    let plaque = app
        .world_mut()
        .run_system_once(|mut commands: Commands| {
            let fonts = UiFonts::default();
            let kit = Kit {
                fonts: &fonts,
                m: kit_metrics(1100., 720., default(), default()),
                language: baylee_client_core::Lang::En,
            };
            seasonal::plaque(&mut commands, kit)
        })
        .unwrap();
    app.update();
    testing::click(&mut app, plaque);
    let mut book = app.world_mut().resource_mut::<Book>();
    assert_eq!(book.screen, Screen::Closed, "nothing to show yet");
    assert_eq!(
        book.season,
        crate::lobby::advent::Season::Asked { open: true }
    );
    book.accept(
        Request::CurrentCalendar {},
        Ok(canonical(OPEN + DAY, DoorState::Open)),
    );
    assert_eq!(book.screen, Screen::Calendar, "the press is answered");
    assert!(!book.hinted() && book.offered());

    let mut ended = Book {
        hint: Some((now - DAY, now + DAY)),
        season: crate::lobby::advent::Season::Asked { open: true },
        ..Book::default()
    };
    ended.accept(Request::CurrentCalendar {}, Ok(Response::NoCalendar {}));
    assert!(!ended.offered(), "Central's answer takes the plaque down");
    assert_eq!(ended.season, crate::lobby::advent::Season::Answered);
    assert_eq!(ended.screen, Screen::Closed);

    let stale = Book {
        hint: Some((now - 2 * DAY, now - DAY)),
        ..Book::default()
    };
    assert!(!stale.offered(), "a window that passed offers nothing");
}

#[test]
fn the_season_memo_keeps_two_numbers_and_forgets_an_ended_season() {
    use crate::lobby::advent::SeasonMemo;
    assert_eq!(SeasonMemo::parse("1 2\n"), Some((1, 2)));
    for junk in ["2 1", "1 1", "1 2 3", "x 2", "1", ""] {
        assert_eq!(SeasonMemo::parse(junk), None, "{junk:?}");
    }
    let dir = std::env::temp_dir().join(format!("baylee-season-{}", uuid::Uuid::now_v7()));
    let path = dir.join(SeasonMemo::FILE);
    let mut memo = SeasonMemo {
        path: Some(path.clone()),
        window: None,
    };
    memo.store(Some((OPEN, CLOSE)));
    let text = std::fs::read_to_string(&path).unwrap();
    assert_eq!(SeasonMemo::parse(&text), Some((OPEN, CLOSE)));
    memo.store(None);
    assert!(!path.exists());
    let _ = std::fs::remove_dir_all(&dir);
}
