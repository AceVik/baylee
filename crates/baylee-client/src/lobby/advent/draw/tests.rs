use super::{
    Action, Book, CalendarCloseButton, Root, Screen, Scroller, SheetSurface, actions, render,
};
use crate::{
    advent_duel::AdventCommand,
    lobby::{
        LobbyState,
        advent::seasonal::{DoorTile, OpenedNiche, advance_opening, animate_doors},
        deck_appearance::EquipReward,
    },
    prefs::Prefs,
    shellkit::{
        focus::Activated,
        role::Role,
        surfaces::{ModalKey, ModalScrim},
    },
    ui_button::testing,
};
use baylee_account::{
    advent::{
        AssetMeta, AssetScope, Door, DoorState, Finish, Kind, Mime, Request, Response,
        Text as ApiText,
        collection::{Item, Source},
        puzzle::{Goal, Keyword, NewTurn, Phase, Puzzle, Side, Spell, Step, Unit},
    },
    ranked::League,
};
use baylee_client_core::Lang;
use bevy::{
    picking::pointer::PointerId,
    prelude::*,
    ui::UiTransform,
    window::{PrimaryWindow, WindowResolution},
};
use std::time::Duration;

const DAY: i64 = 86400;
const OPEN: i64 = 1_796_083_200;
const CLOSE: i64 = OPEN + 37 * DAY;

fn sample_calendar() -> Response {
    Response::Calendar {
        year: 2026,
        starts_at: OPEN,
        closes_at: CLOSE,
        now: OPEN + 3 * DAY,
        hero: None,
        doors: (1..=24)
            .map(|door| Door {
                door,
                state: match door {
                    1 => DoorState::Open,
                    2 => DoorState::Solved,
                    3 => DoorState::Claimed,
                    _ => DoorState::Locked,
                },
                enables_at: OPEN + i64::from(door - 1) * DAY,
            })
            .collect(),
    }
}

fn sample_item(n: u8, title_de: &str, title_en: &str, kind: Kind, source: Source) -> Item {
    let (width, height) = match kind {
        Kind::Playmat => (360, 144),
        Kind::Sleeve => (180, 252),
    };
    Item {
        id: [n; 16],
        kind,
        title: ApiText {
            de: title_de.into(),
            en: title_en.into(),
        },
        earned_at: OPEN + i64::from(n) * DAY,
        source,
        asset: AssetMeta {
            mime: Mime::Webp,
            tier: Finish::Standard,
            size: 64,
            width,
            height,
            digest: [n; 32],
            mat_framing: None,
        },
    }
}

fn dense_puzzle() -> Puzzle {
    let rich_unit = Unit {
        power: 3,
        toughness: 4,
        keywords: vec![
            Keyword::FirstStrike,
            Keyword::Deathtouch,
            Keyword::Trample,
            Keyword::Lifelink,
        ],
        tapped: true,
    };
    let blocker = Unit {
        power: 2,
        toughness: 3,
        keywords: vec![Keyword::Flying, Keyword::Reach, Keyword::Vigilance],
        tapped: false,
    };
    Puzzle {
        goal: Goal::Survive,
        life: [14, 11],
        mana: 5,
        units: [
            vec![rich_unit.clone(), blocker.clone(), rich_unit],
            vec![blocker.clone(), blocker],
        ],
        hand: vec![Spell::Might, Spell::Wings, Spell::Rally],
        steps: vec![
            Step {
                new_turn: None,
                draw: None,
                phase: Phase::Cast,
            },
            Step {
                new_turn: Some(NewTurn {
                    active: Side::You,
                    mana: 4,
                }),
                draw: Some(Spell::Bolt),
                phase: Phase::Attack {
                    guards: [Some(0), Some(1), None],
                },
            },
            Step {
                new_turn: Some(NewTurn {
                    active: Side::Opponent,
                    mana: 3,
                }),
                draw: Some(Spell::Edge),
                phase: Phase::Block { attackers: 0b011 },
            },
        ],
    }
}

fn advent_layout_app(w: f32, h: f32, lang: Lang, book: Book) -> App {
    use bevy::camera::{ComputedCameraValues, RenderTargetInfo};

    let (mut app, fonts) = crate::face::testing::layout_app();
    let mut lobby = LobbyState::default();
    lobby.lobby.set_lang(lang);
    app.insert_resource(fonts)
        .insert_resource(lobby)
        .insert_resource(book)
        .add_systems(Update, render);

    let (uw, uh) = (w as u32, h as u32);
    let win = Window {
        resolution: WindowResolution::new(uw, uh).with_scale_factor_override(1.0),
        ..default()
    };
    app.world_mut().spawn((win, PrimaryWindow));
    app.world_mut().spawn((
        Camera2d,
        bevy::ui::IsDefaultUiCamera,
        Camera {
            computed: ComputedCameraValues {
                target_info: Some(RenderTargetInfo {
                    physical_size: UVec2::new(uw, uh),
                    scale_factor: 1.0,
                }),
                ..default()
            },
            ..default()
        },
    ));
    for _ in 0..6 {
        app.update();
    }
    app
}

fn advent_interactive_app(book: Book, reduce_motion: bool) -> App {
    let mut app = testing::app();
    let (_, fonts) = crate::face::testing::layout_app();
    let mut lobby = LobbyState::default();
    lobby.lobby.set_lang(Lang::De);
    let mut prefs = Prefs::default();
    prefs.edit().reduce_motion = reduce_motion;
    app.insert_resource(fonts)
        .insert_resource(lobby)
        .insert_resource(book)
        .insert_resource(prefs)
        .init_resource::<Time>()
        .add_message::<Activated>()
        .add_message::<EquipReward>()
        .add_message::<AdventCommand>()
        .add_systems(
            Update,
            (actions, advance_opening, render, animate_doors).chain(),
        );
    if let Ok(mut win) = app
        .world_mut()
        .query_filtered::<&mut Window, With<PrimaryWindow>>()
        .single_mut(app.world_mut())
    {
        win.resolution = WindowResolution::new(1440, 900).with_scale_factor_override(1.0);
    }
    app.update();
    app.update();
    app
}

fn rect_of(world: &World, entity: Entity) -> Rect {
    let cn = world.get::<ComputedNode>(entity).expect("laid out");
    let gt = world
        .get::<UiGlobalTransform>(entity)
        .expect("UI transform");
    let inv = cn.inverse_scale_factor();
    Rect::from_center_size(gt.translation * inv, cn.size() * inv)
}

#[test]
#[allow(clippy::too_many_lines)]
fn calendar_dialog_is_borderless_full_bleed_with_zero_tab_bar_across_desktop_resolutions() {
    for (w, h) in [(1280.0, 720.0), (1440.0, 900.0), (1920.0, 1080.0)] {
        for lang in [Lang::De, Lang::En] {
            let mut book = Book::default();
            book.accept(Request::CurrentCalendar {}, Ok(sample_calendar()));
            book.screen = Screen::Calendar;
            let mut app = advent_layout_app(w, h, lang, book);
            let world = app.world_mut();

            // Root carries ModalKey so rebuilds never replay modal entrance animations.
            let root = world
                .query_filtered::<Entity, (With<Root>, With<ModalScrim>, With<ModalKey>)>()
                .single(world)
                .expect("advent root with ModalKey");
            assert!(rect_of(world, root).width() > 0.0);

            // Zero Kalender / Meine Sammlung tab bar on the Advent calendar dialog.
            let tab_count = world
                .query::<&Role>()
                .iter(world)
                .filter(|r| **r == Role::Tab)
                .count();
            assert_eq!(tab_count, 0, "{w}x{h} {lang:?}: tab strip must be removed");
            assert!(
                world
                    .query::<&Action>()
                    .iter(world)
                    .all(|a| !matches!(a, Action::Gallery)),
                "{w}x{h} {lang:?}: Meine Sammlung tab action must not appear on calendar"
            );

            let surface = world
                .query_filtered::<Entity, With<SheetSurface>>()
                .single(world)
                .expect("advent sheet surface");
            let sheet_rect = rect_of(world, surface);
            assert!(
                sheet_rect.min.x >= 0.0
                    && sheet_rect.max.x <= w + 0.5
                    && sheet_rect.min.y >= 0.0
                    && sheet_rect.max.y <= h + 0.5,
                "{w}x{h} {lang:?}: sheet {sheet_rect:?} exceeded viewport"
            );

            // Mosaic preserves exact 3:2 aspect ratio and fills 100% of SheetSurface edge-to-edge
            // (only the 2px outer border separates sheet_rect and mosaic_rect — zero inner gutters!).
            let mosaic_entity = world
                .query::<(Entity, &Name)>()
                .iter(world)
                .find(|(_, n)| n.as_str() == "Advent winter tavern")
                .map(|(e, _)| e)
                .expect("mosaic node");
            let mosaic_rect = rect_of(world, mosaic_entity);
            assert!(
                ((mosaic_rect.width() / mosaic_rect.height()) - 1.5).abs() < 0.02,
                "{w}x{h}: mosaic lost 3:2 ratio: {mosaic_rect:?}"
            );
            let horizontal_chrome = (sheet_rect.width() - mosaic_rect.width()).abs();
            let vertical_chrome = (sheet_rect.height() - mosaic_rect.height()).abs();
            assert!(
                horizontal_chrome <= 3.5,
                "{w}x{h}: borderless calendar must have zero side gutters (got {horizontal_chrome:.1}px)"
            );
            assert!(
                vertical_chrome <= 3.5,
                "{w}x{h}: borderless calendar must have zero top/bottom gutters (got {vertical_chrome:.1}px)"
            );

            // Floating close button stays inside viewport and does not overlap Door 1.
            let close_entity = world
                .query_filtered::<Entity, With<CalendarCloseButton>>()
                .single(world)
                .expect("floating close button");
            let close_rect = rect_of(world, close_entity);
            assert!(
                close_rect.min.x >= 0.0
                    && close_rect.max.x <= w + 0.5
                    && close_rect.min.y >= 0.0
                    && close_rect.max.y <= h + 0.5,
                "{w}x{h}: floating close button {close_rect:?} clipped viewport"
            );
            let door1_entity = world
                .query::<(Entity, &DoorTile)>()
                .iter(world)
                .find(|(_, tile)| tile.door == 1)
                .expect("door 1")
                .0;
            let door1_rect = rect_of(world, door1_entity);
            assert!(
                close_rect.intersect(door1_rect).is_empty(),
                "{w}x{h}: floating close button {close_rect:?} overlaps door 1 {door1_rect:?}"
            );

            // Solved (2) and Claimed (3) doors render explicit OpenedNiche doorways.
            let opened_doors: Vec<u8> = world
                .query::<&OpenedNiche>()
                .iter(world)
                .map(|n| n.door)
                .collect();
            assert_eq!(
                opened_doors.len(),
                2,
                "doors 2 and 3 must render OpenedNiche"
            );
            assert!(opened_doors.contains(&2) && opened_doors.contains(&3));

            // Every door number 1..=24 is plain "{n}" (no tofu U+2713 in text font)
            // and Solved/Claimed doors carry icon_tf glyph::CHECK.
            let texts: Vec<String> = world
                .query::<&Text>()
                .iter(world)
                .map(|t| t.0.clone())
                .collect();
            for n in 1..=24 {
                assert!(
                    texts.iter().any(|t| t == &n.to_string()),
                    "{w}x{h}: door {n} missing exact number label"
                );
            }
            assert!(
                texts.iter().all(|t| !t.contains('\u{2713}')),
                "U+2713 must not appear in text font"
            );
            let check_count = texts
                .iter()
                .filter(|t| t.as_str() == crate::hud::glyph::CHECK.to_string())
                .count();
            assert_eq!(
                check_count, 2,
                "doors 2 (Solved) and 3 (Claimed) show glyph::CHECK"
            );
        }
    }
}

#[test]
fn resizing_window_updates_calendar_mosaic_and_keeps_sheet_inside_viewport() {
    let mut book = Book::default();
    book.accept(Request::CurrentCalendar {}, Ok(sample_calendar()));
    book.screen = Screen::Calendar;
    let mut app = advent_layout_app(1920.0, 1080.0, Lang::De, book);

    let measure_mosaic = |app: &mut App| -> (Rect, Rect) {
        let world = app.world_mut();
        let surface = world
            .query_filtered::<Entity, With<SheetSurface>>()
            .single(world)
            .unwrap();
        let mosaic = world
            .query::<(Entity, &Name)>()
            .iter(world)
            .find(|(_, n)| n.as_str() == "Advent winter tavern")
            .unwrap()
            .0;
        (rect_of(world, surface), rect_of(world, mosaic))
    };

    let (_, mosaic_1080) = measure_mosaic(&mut app);
    assert!(mosaic_1080.width() > 1100.0);

    // Resize down to 1280x720: mosaic & sheet must shrink cleanly to stay inside 720p.
    {
        use bevy::camera::RenderTargetInfo;
        let world = app.world_mut();
        let mut win = world.query::<&mut Window>().single_mut(world).unwrap();
        win.resolution = WindowResolution::new(1280, 720).with_scale_factor_override(1.0);
        let mut cam = world.query::<&mut Camera>().single_mut(world).unwrap();
        cam.computed.target_info = Some(RenderTargetInfo {
            physical_size: UVec2::new(1280, 720),
            scale_factor: 1.0,
        });
    }
    for _ in 0..6 {
        app.update();
    }
    let (sheet_720, mosaic_720) = measure_mosaic(&mut app);
    assert!(
        mosaic_720.width() < mosaic_1080.width() - 250.0,
        "mosaic did not resize on window height shrink: 1080={mosaic_1080:?} 720={mosaic_720:?}"
    );
    assert!(
        sheet_720.max.y <= 720.5,
        "resized sheet overflowed 720p viewport: {sheet_720:?}"
    );
}

#[test]
fn hover_easing_and_hinged_door_opening_animation_launch_puzzle_smoothly() {
    let mut book = Book::default();
    book.accept(Request::CurrentCalendar {}, Ok(sample_calendar()));
    book.screen = Screen::Calendar;
    let mut app = advent_interactive_app(book, false);

    let door1 = app
        .world_mut()
        .query::<(Entity, &DoorTile)>()
        .iter(app.world())
        .find(|(_, t)| t.door == 1)
        .expect("door 1")
        .0;
    let plate1 = app.world().get::<DoorTile>(door1).unwrap().plate.unwrap();

    // 1. Real picking hover smoothly eases DoorTile.hover, lifts UiTransform, and elevates ZIndex.
    for _ in 0..8 {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(20));
        testing::frame(&mut app, PointerId::Mouse, Some(door1), &[]);
    }
    let hovered_tile = *app.world().get::<DoorTile>(door1).unwrap();
    let hovered_tf = *app.world().get::<UiTransform>(door1).unwrap();
    assert!(
        hovered_tile.hover > 0.75,
        "hover should ease toward 1.0, got {}",
        hovered_tile.hover
    );
    assert!(
        hovered_tf.scale.x > 1.02,
        "hovered open door should subtly scale up, got {:?}",
        hovered_tf.scale
    );
    assert_eq!(*app.world().get::<ZIndex>(door1).unwrap(), ZIndex(8));

    // 2. Clicking an Open door starts the opening animation without rebuilding the calendar DOM.
    let revision_before = app.world().resource::<Book>().revision;
    testing::click(&mut app, door1);
    assert_eq!(
        app.world().resource::<Book>().revision,
        revision_before,
        "starting door opening must not trigger full calendar DOM rebuild"
    );
    assert_eq!(
        app.world().resource::<Book>().opening.map(|o| o.door),
        Some(1)
    );

    // Mid-animation (~0.30s): open_progress is midway, plate hides past 24%, no launch yet.
    for _ in 0..10 {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(30));
        app.update();
    }
    let mid_tile = *app.world().get::<DoorTile>(door1).unwrap();
    assert!(
        mid_tile.open_progress > 0.52 && mid_tile.open_progress < 1.0,
        "expected mid-swing progress, got {}",
        mid_tile.open_progress
    );
    assert_eq!(
        *app.world().get::<Visibility>(plate1).unwrap(),
        Visibility::Hidden,
        "number plate hides cleanly early in the door swing"
    );
    assert!(
        app.world().resource::<Messages<AdventCommand>>().is_empty(),
        "must not launch before door swing completes"
    );

    // Finish animation (~0.25s more): clears opening state and emits AdventCommand::Launch.
    let mut reader = app
        .world()
        .resource::<Messages<AdventCommand>>()
        .get_cursor();
    let mut launched = false;
    for _ in 0..8 {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(35));
        app.update();
        if reader
            .read(app.world().resource::<Messages<AdventCommand>>())
            .any(|cmd| {
                matches!(
                    cmd,
                    AdventCommand::Launch {
                        year: 2026,
                        door: 1,
                        already_claimed: false
                    }
                )
            })
        {
            launched = true;
            break;
        }
    }
    assert!(app.world().resource::<Book>().opening.is_none());
    assert!(
        launched,
        "expected AdventCommand::Launch for door 1 when opening animation finishes"
    );
}

#[test]
fn reduce_motion_and_reclick_skip_opening_animation_and_opened_door_opens_detail() {
    // 1. reduce_motion = true launches immediately on first click and keeps hover stationary.
    let mut book = Book::default();
    book.accept(Request::CurrentCalendar {}, Ok(sample_calendar()));
    book.screen = Screen::Calendar;
    let mut app = advent_interactive_app(book, true);

    let door1 = app
        .world_mut()
        .query::<(Entity, &DoorTile)>()
        .iter(app.world())
        .find(|(_, t)| t.door == 1)
        .expect("door 1")
        .0;
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_millis(32));
    testing::frame(&mut app, PointerId::Mouse, Some(door1), &[]);
    assert_eq!(
        app.world().get::<UiTransform>(door1).unwrap().scale,
        Vec2::ONE,
        "reduce_motion must keep door transform stationary on hover"
    );

    testing::click(&mut app, door1);
    assert!(app.world().resource::<Book>().opening.is_none());
    let mut reader = app
        .world()
        .resource::<Messages<AdventCommand>>()
        .get_cursor();
    let cmds: Vec<_> = reader
        .read(app.world().resource::<Messages<AdventCommand>>())
        .collect();
    assert!(cmds.iter().any(|cmd| matches!(
        cmd,
        AdventCommand::Launch {
            door: 1,
            already_claimed: false,
            ..
        }
    )));

    // 2. Clicking an already-opening door mid-animation skips immediately to AdventCommand::Launch.
    let mut book_skip = Book::default();
    book_skip.accept(Request::CurrentCalendar {}, Ok(sample_calendar()));
    book_skip.screen = Screen::Calendar;
    let mut app_skip = advent_interactive_app(book_skip, false);
    let skip_door1 = app_skip
        .world_mut()
        .query::<(Entity, &DoorTile)>()
        .iter(app_skip.world())
        .find(|(_, t)| t.door == 1)
        .expect("door 1")
        .0;
    testing::click(&mut app_skip, skip_door1);
    assert_eq!(
        app_skip.world().resource::<Book>().opening.map(|o| o.door),
        Some(1)
    );
    app_skip
        .world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_millis(40));
    app_skip.update();
    testing::click(&mut app_skip, skip_door1);
    assert!(app_skip.world().resource::<Book>().opening.is_none());
    let mut skip_reader = app_skip
        .world()
        .resource::<Messages<AdventCommand>>()
        .get_cursor();
    let skip_cmds: Vec<_> = skip_reader
        .read(app_skip.world().resource::<Messages<AdventCommand>>())
        .collect();
    assert!(skip_cmds.iter().any(|cmd| matches!(
        cmd,
        AdventCommand::Launch {
            door: 1,
            already_claimed: false,
            ..
        }
    )));

    // 3. Clicking an already-opened (Claimed) door opens Screen::Door(3) directly for reward/replay.
    let mut book2 = Book::default();
    book2.accept(Request::CurrentCalendar {}, Ok(sample_calendar()));
    book2.screen = Screen::Calendar;
    let mut app2 = advent_interactive_app(book2, false);
    let door3 = app2
        .world_mut()
        .query::<(Entity, &DoorTile)>()
        .iter(app2.world())
        .find(|(_, t)| t.door == 3)
        .expect("door 3")
        .0;
    testing::click(&mut app2, door3);
    assert_eq!(app2.world().resource::<Book>().screen, Screen::Door(3));
    assert!(app2.world().resource::<Book>().opening.is_none());
}

#[test]
fn puzzle_screen_hugs_content_without_stretched_buttons_or_german_clipping() {
    for (w, h) in [(1280.0, 720.0), (1440.0, 900.0), (1920.0, 1080.0)] {
        let mut book = Book::default();
        book.accept(Request::CurrentCalendar {}, Ok(sample_calendar()));
        book.screen = Screen::Door(1);
        book.accept(
            Request::Puzzle {
                year: 2026,
                door: 1,
            },
            Ok(Response::Puzzle {
                year: 2026,
                door: 1,
                puzzle: dense_puzzle(),
            }),
        );
        book.accept(
            Request::Hint {
                year: 2026,
                door: 1,
                number: 1,
            },
            Ok(Response::Hint {
                number: 1,
                text: ApiText {
                    de:
                        "Achte auf die Lebenspunkte und nutze zuerst den Sammelruf vor dem Angriff."
                            .into(),
                    en: "Check the life totals and cast Rally before declaring attackers.".into(),
                },
            }),
        );
        let mut app = advent_layout_app(w, h, Lang::De, book);
        let world = app.world_mut();
        let surface = world
            .query_filtered::<Entity, With<SheetSurface>>()
            .single(world)
            .unwrap();
        let sheet_rect = rect_of(world, surface);

        assert!(
            world.query::<&Role>().iter(world).all(|r| *r != Role::Tab),
            "door view must not show Kalender / Meine Sammlung tab strip"
        );

        // Every visible Text node must stay inside the sheet horizontal bounds.
        for (text, cn, gt) in world
            .query::<(&Text, &ComputedNode, &UiGlobalTransform)>()
            .iter(world)
        {
            if text.0.is_empty() || cn.size().x <= 0.1 {
                continue;
            }
            let inv = cn.inverse_scale_factor();
            let rect = Rect::from_center_size(gt.translation * inv, cn.size() * inv);
            assert!(
                rect.min.x >= sheet_rect.min.x - 1.0 && rect.max.x <= sheet_rect.max.x + 1.0,
                "{w}x{h}: text {:?} ({rect:?}) overflowed sheet ({sheet_rect:?})",
                text.0
            );
        }

        // Scroll resets to 0 when navigating from Door to Gallery.
        {
            let mut scroll = world
                .query_filtered::<&mut ScrollPosition, With<Scroller>>()
                .single_mut(world)
                .unwrap();
            scroll.y = 120.0;
        }
        {
            let mut b = world.resource_mut::<Book>();
            b.screen = Screen::Gallery;
            b.touch();
        }
        for _ in 0..4 {
            app.update();
        }
        let world = app.world_mut();
        let scroll = world
            .query_filtered::<&ScrollPosition, With<Scroller>>()
            .single(world)
            .unwrap();
        assert_eq!(scroll.y, 0.0, "ScrollPosition must reset on screen switch");
    }
}

#[test]
fn solved_puzzle_hugs_content_and_keeps_claim_button_natural_width() {
    let mut book = Book::default();
    book.accept(Request::CurrentCalendar {}, Ok(sample_calendar()));
    book.screen = Screen::Door(2);
    let mut app = advent_layout_app(1920.0, 1080.0, Lang::De, book);
    let world = app.world_mut();
    let surface = world
        .query_filtered::<Entity, With<SheetSurface>>()
        .single(world)
        .unwrap();
    let sheet_rect = rect_of(world, surface);
    assert!(
        sheet_rect.height() < 420.0,
        "solved puzzle sheet should hug content, got height {}",
        sheet_rect.height()
    );
    let claim_btn = world
        .query::<(Entity, &Action)>()
        .iter(world)
        .find(|(_, a)| matches!(a, Action::Claim))
        .expect("claim action button")
        .0;
    let claim_rect = rect_of(world, claim_btn);
    assert!(
        claim_rect.width() < sheet_rect.width() * 0.5,
        "claim button stretched too wide: {} inside sheet {}",
        claim_rect.width(),
        sheet_rect.width()
    );
}

#[test]
fn claimed_door_card_shows_reward_summary_and_replay_actions_without_tab_bar() {
    let mut book = Book::default();
    book.accept(Request::CurrentCalendar {}, Ok(sample_calendar()));
    let reward = sample_item(
        3,
        "Kaminfeuer-Spielmatte",
        "Hearthfire Playmat",
        Kind::Playmat,
        Source::Advent {
            year: 2026,
            door: 3,
        },
    );
    book.accept(
        Request::Collection { after: None },
        Ok(Response::Collection {
            items: vec![reward],
            next: None,
        }),
    );
    book.screen = Screen::Door(3);
    let mut app = advent_layout_app(1440.0, 900.0, Lang::De, book);
    let world = app.world_mut();
    assert!(world.query::<&Role>().iter(world).all(|r| *r != Role::Tab));
    let texts: Vec<String> = world
        .query::<&Text>()
        .iter(world)
        .map(|t| t.0.clone())
        .collect();
    assert!(texts.iter().any(|t| t == "Kaminfeuer-Spielmatte"));
    assert!(texts.iter().any(|t| t == "Belohnung ansehen"));
    assert!(texts.iter().any(|t| t == "Nochmal spielen"));
    assert!(
        world
            .query::<&Action>()
            .iter(world)
            .any(|a| matches!(a, Action::Calendar)),
        "claimed door view should offer a back-to-calendar button"
    );
}

fn sample_gallery_items() -> Vec<Item> {
    (1..=9)
        .map(|n| {
            let kind = if n % 3 == 0 {
                Kind::Playmat
            } else {
                Kind::Sleeve
            };
            let source = if n % 2 == 0 {
                Source::Ranked {
                    league: League::Diamond,
                    division: Some(3),
                }
            } else {
                Source::Advent {
                    year: 2026,
                    door: n,
                }
            };
            sample_item(
                n,
                &format!("Winterlicht-Belohnung {n}"),
                &format!("Winterlight Reward {n}"),
                kind,
                source,
            )
        })
        .collect()
}

#[test]
fn gallery_grid_keeps_three_equal_columns_centered_pagination_and_no_duplicate_title() {
    let items = sample_gallery_items();

    for (w, h) in [(1280.0, 720.0), (1440.0, 900.0), (1920.0, 1080.0)] {
        let mut book = Book::default();
        book.accept(Request::CurrentCalendar {}, Ok(sample_calendar()));
        book.accept(
            Request::Collection { after: None },
            Ok(Response::Collection {
                items: items.clone(),
                next: None,
            }),
        );
        book.screen = Screen::Gallery;
        let mut app = advent_layout_app(w, h, Lang::De, book);

        let page0_counter_x = {
            let world = app.world_mut();
            let surface = world
                .query_filtered::<Entity, With<SheetSurface>>()
                .single(world)
                .unwrap();
            let sheet_rect = rect_of(world, surface);

            // Zero tab bar, and "Meine Sammlung" appears exactly once (sheet header).
            assert!(world.query::<&Role>().iter(world).all(|r| *r != Role::Tab));
            let gallery_labels = world
                .query::<&Text>()
                .iter(world)
                .filter(|t| t.0 == "Meine Sammlung")
                .count();
            assert_eq!(
                gallery_labels, 1,
                "Meine Sammlung should appear once (sheet header), not duplicated"
            );

            // First 3 tiles sit on one horizontal row with equal widths.
            let mut tile_rects: Vec<Rect> = world
                .query::<(Entity, &Action)>()
                .iter(world)
                .filter(|(_, a)| matches!(a, Action::Item(_)))
                .map(|(e, _)| rect_of(world, e))
                .collect();
            assert_eq!(tile_rects.len(), 6);
            tile_rects.sort_by(|a, b| {
                a.min
                    .y
                    .total_cmp(&b.min.y)
                    .then_with(|| a.min.x.total_cmp(&b.min.x))
            });
            for i in 1..3 {
                assert!(
                    (tile_rects[i].min.y - tile_rects[0].min.y).abs() < 1.0,
                    "{w}x{h}: 3-column grid wrapped unexpectedly: {tile_rects:?}"
                );
                assert!(
                    (tile_rects[i].width() - tile_rects[0].width()).abs() < 1.5,
                    "{w}x{h}: unequal tile widths: {tile_rects:?}"
                );
            }
            // Right edge of col 3 matches sheet inner right edge symmetrically with col 1 left edge.
            let left_margin = tile_rects[0].min.x - sheet_rect.min.x;
            let right_margin = sheet_rect.max.x - tile_rects[2].max.x;
            assert!(
                (left_margin - right_margin).abs() < 2.0,
                "{w}x{h}: asymmetric gallery margins left={left_margin:.1} right={right_margin:.1}"
            );

            // Locate "1 / 2" pagination counter X center.
            let (counter_e, _) = world
                .query::<(Entity, &Text)>()
                .iter(world)
                .find(|(_, t)| t.0 == "1 / 2")
                .expect("page 1 / 2 counter");
            rect_of(world, counter_e).center().x
        };

        // Switch to page 1 ("2 / 2") and verify counter stays at the exact same X center.
        {
            let mut b = app.world_mut().resource_mut::<Book>();
            b.inventory_page = 1;
            b.touch();
        }
        for _ in 0..4 {
            app.update();
        }
        let world = app.world_mut();
        let (counter_e, _) = world
            .query::<(Entity, &Text)>()
            .iter(world)
            .find(|(_, t)| t.0 == "2 / 2")
            .expect("page 2 / 2 counter");
        let page1_counter_x = rect_of(world, counter_e).center().x;
        assert!(
            (page0_counter_x - page1_counter_x).abs() < 1.5,
            "{w}x{h}: pagination counter jumped horizontally ({page0_counter_x:.1} -> {page1_counter_x:.1})"
        );
    }
}

#[test]
fn off_season_gallery_hugs_content_without_tab_bar() {
    let items = sample_gallery_items();
    let mut book = Book::default();
    book.accept(
        Request::Collection { after: None },
        Ok(Response::Collection {
            items: items[..3].to_vec(),
            next: None,
        }),
    );
    book.screen = Screen::Gallery;
    let mut app = advent_layout_app(1920.0, 1080.0, Lang::De, book);
    let world = app.world_mut();
    assert!(world.query::<&Role>().iter(world).all(|r| *r != Role::Tab));
    let surface = world
        .query_filtered::<Entity, With<SheetSurface>>()
        .single(world)
        .unwrap();
    assert!(
        rect_of(world, surface).height() < 520.0,
        "1-row gallery should hug content at 1080p, got {}",
        rect_of(world, surface).height()
    );
}

#[test]
fn reward_source_and_date_each_use_one_line_with_the_shipped_german_fonts() {
    let item = sample_item(
        8,
        "Nordlicht-Spielmatte",
        "Aurora Playmat",
        Kind::Playmat,
        Source::Advent {
            year: 2026,
            door: 8,
        },
    );
    let mut book = Book {
        screen: Screen::Item(item.id),
        ..Book::default()
    };
    book.accept(
        Request::Collection { after: None },
        Ok(Response::Collection {
            items: vec![item],
            next: None,
        }),
    );
    let mut app = advent_layout_app(1560., 918., Lang::De, book);
    let world = app.world_mut();
    let mut labels = world.query::<(&Text, &bevy::text::TextLayoutInfo, &ComputedNode)>();
    for prefix in ["2026 · Tür", "Erhalten am"] {
        let (_, layout, node) = labels
            .iter(world)
            .find(|(text, ..)| text.0.starts_with(prefix))
            .expect("reward label");
        let baseline = layout
            .run_geometry
            .first()
            .expect("loaded font")
            .bounds
            .center()
            .y;
        assert!(
            layout
                .run_geometry
                .iter()
                .all(|run| (run.bounds.center().y - baseline).abs() <= 1.),
            "wrapped {prefix}"
        );
        assert!(layout.size.x <= node.size().x + 1., "clipped {prefix}");
    }
}

fn check_reward_crest(world: &mut World, item: &Item, preview: Rect, sheet: Rect) {
    let crest = world
        .query_filtered::<Entity, With<crate::reward::crest::Crest>>()
        .single(world)
        .expect("one relief by the reward heading");
    let bounds = rect_of(world, crest);
    assert!(bounds.width() > 0. && (bounds.width() - bounds.height()).abs() <= 1.);
    assert!(bounds.max.x <= sheet.max.x + 1.);
    assert!(
        bounds.min.x >= preview.max.x || bounds.min.y >= preview.max.y,
        "crest covers the earned design: {bounds:?} vs {preview:?}"
    );
    let title = crate::lobby::advent::collection::title(item, Lang::De);
    let (label, _) = world
        .query::<(Entity, &Text)>()
        .iter(world)
        .find(|(_, text)| text.0 == title)
        .expect("localized title alongside the relief");
    assert!(
        rect_of(world, label).max.x <= bounds.min.x + 1.,
        "crest overlaps the title {title}"
    );
}

#[test]
fn item_view_preserves_playmat_ratio_and_avoids_stretched_apply_button() {
    let playmat = sample_item(
        1,
        "Nordlicht-Spielmatte",
        "Aurora Playmat",
        Kind::Playmat,
        Source::Ranked {
            league: League::Gold,
            division: Some(2),
        },
    );
    let sleeve = sample_item(
        2,
        "Wintertaverne-Hülle",
        "Winter Tavern Sleeve",
        Kind::Sleeve,
        Source::Advent {
            year: 2026,
            door: 8,
        },
    );

    for (item, width, height) in [
        (&playmat, 1920., 1080.),
        (&sleeve, 1920., 1080.),
        (&playmat, 844., 390.),
        (&sleeve, 844., 390.),
    ] {
        let mut book = Book::default();
        book.accept(Request::CurrentCalendar {}, Ok(sample_calendar()));
        book.accept(
            Request::Collection { after: None },
            Ok(Response::Collection {
                items: vec![playmat.clone(), sleeve.clone()],
                next: None,
            }),
        );
        book.screen = Screen::Item(item.id);
        let mut app = advent_layout_app(width, height, Lang::De, book);

        // Inject a dummy loaded image so CosmeticPreview renders with true aspect_ratio.
        let handle = app
            .world_mut()
            .resource_mut::<Assets<Image>>()
            .add(Image::default());
        {
            let mut b = app.world_mut().resource_mut::<Book>();
            b.media
                .insert_ready_for_test(AssetScope::Owned { item: item.id }, item.asset, handle);
            b.touch();
        }
        for _ in 0..6 {
            app.update();
        }

        let world = app.world_mut();
        let surface = world
            .query_filtered::<Entity, With<SheetSurface>>()
            .single(world)
            .unwrap();
        let sheet_rect = rect_of(world, surface);
        assert!(
            sheet_rect.height() < 600.0 && sheet_rect.height() <= height,
            "{:?} item sheet should hug content at {height}p, got {}",
            item.kind,
            sheet_rect.height()
        );

        let preview_e = world
            .query_filtered::<Entity, With<crate::event_cosmetics::CosmeticPreview>>()
            .single(world)
            .expect("cosmetic preview");
        let preview_rect = rect_of(world, preview_e);
        check_reward_crest(world, item, preview_rect, sheet_rect);
        if item.kind == Kind::Playmat {
            let frame = rect_of(world, world.get::<ChildOf>(preview_e).unwrap().parent());
            let surround = frame.size() - preview_rect.size();
            assert!(
                (surround.x - surround.y).abs() <= 2.,
                "uneven playmat frame {surround:?}"
            );
        }
        let expected_ratio = f32::from(item.asset.width) / f32::from(item.asset.height);
        let actual_ratio = preview_rect.width() / preview_rect.height();
        assert!(
            (actual_ratio - expected_ratio).abs() < 0.05,
            "{:?} preview ratio distorted: expected {expected_ratio:.2}, got {actual_ratio:.2} ({preview_rect:?})",
            item.kind
        );

        let deck_btn = world
            .query::<(Entity, &Action)>()
            .iter(world)
            .find(|(_, a)| matches!(a, Action::Deck))
            .expect("apply-to-deck button")
            .0;
        let deck_rect = rect_of(world, deck_btn);
        assert!(deck_rect.max.y <= height && deck_rect.min.y >= 0.);
        assert!(
            deck_rect.width() < sheet_rect.width() * 0.5,
            "{:?} apply button stretched too wide: {} inside {}",
            item.kind,
            deck_rect.width(),
            sheet_rect.width()
        );
    }
}

#[test]
fn reward_replay_only_appears_for_a_confirmed_door_in_the_active_calendar() {
    for (year, door, replay) in [(2026, 3, true), (2025, 3, false), (2026, 8, false)] {
        let item = sample_item(
            5,
            "Licht",
            "Light",
            Kind::Sleeve,
            Source::Advent { year, door },
        );
        let mut book = Book::default();
        book.accept(Request::CurrentCalendar {}, Ok(sample_calendar()));
        book.screen = Screen::Item(item.id);
        book.accept(
            Request::Collection { after: None },
            Ok(Response::Collection {
                items: vec![item],
                next: None,
            }),
        );
        let mut app = advent_layout_app(844., 390., Lang::De, book);
        let world = app.world_mut();
        let offered = world
            .query::<&Action>()
            .iter(world)
            .any(|a| matches!(a, Action::PlayDoor { door: n, replay: true } if *n == door));
        assert_eq!(offered, replay, "{year} / {door}");
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn all_advent_text_and_icon_rows_align_on_one_center_line_and_clip_concentric_radii() {
    use crate::lobby::advent::{
        draw::{Body, TitleCrest},
        seasonal::{
            CALENDAR_BORDER, CALENDAR_OUTER_RADIUS, DOOR_OUTER_RADIUS, DefaultBackdrop, DoorPlate,
            inner_radius,
        },
    };
    use bevy::ui::widget::NodeImageMode;

    // 1. Calendar view: concentric SheetSurface -> Body -> mosaic radii, DefaultBackdrop fallback,
    //    TitleCrest alignment, Open Door 1 & 24 plate alignment, OpenedNiche crest alignment.
    let mut book = Book::default();
    let cal_doors: Vec<Door> = (1..=24)
        .map(|door| Door {
            door,
            state: match door {
                1 | 24 => DoorState::Open,
                2 => DoorState::Solved,
                3 => DoorState::Claimed,
                _ => DoorState::Locked,
            },
            enables_at: OPEN + i64::from(door - 1) * DAY,
        })
        .collect();
    book.accept(
        Request::CurrentCalendar {},
        Ok(Response::Calendar {
            year: 2026,
            starts_at: OPEN,
            closes_at: CLOSE,
            now: OPEN + 3 * DAY,
            hero: None,
            doors: cal_doors,
        }),
    );
    book.screen = Screen::Calendar;
    let mut app = advent_layout_app(1440.0, 900.0, Lang::De, book);

    let fallback_handle = app
        .world_mut()
        .resource_mut::<Assets<Image>>()
        .add(Image::default());
    app.insert_resource(DefaultBackdrop(fallback_handle.clone()));
    {
        let mut b = app.world_mut().resource_mut::<Book>();
        b.touch();
    }
    for _ in 0..4 {
        app.update();
    }

    {
        let world = app.world_mut();
        let expected_inner = inner_radius(CALENDAR_OUTER_RADIUS, CALENDAR_BORDER);
        let sheet_node = world
            .query_filtered::<&Node, With<SheetSurface>>()
            .single(world)
            .expect("calendar SheetSurface");
        assert_eq!(
            sheet_node.border_radius,
            BorderRadius::all(crate::shellkit::px_fixed(CALENDAR_OUTER_RADIUS))
        );
        assert_eq!(sheet_node.overflow, Overflow::clip());

        let body_node = world
            .query_filtered::<&Node, With<Body>>()
            .single(world)
            .expect("calendar Body");
        assert_eq!(
            body_node.border_radius,
            BorderRadius::all(crate::shellkit::px_fixed(expected_inner))
        );
        assert_eq!(body_node.overflow, Overflow::clip());

        let (mosaic_node, mosaic_img) = world
            .query::<(&Name, &Node, Option<&ImageNode>)>()
            .iter(world)
            .find(|(n, _, _)| n.as_str() == "Advent winter tavern")
            .map(|(_, node, img)| (node.clone(), img.cloned()))
            .expect("mosaic node");
        assert_eq!(
            mosaic_node.border_radius,
            BorderRadius::all(crate::shellkit::px_fixed(expected_inner))
        );
        assert_eq!(mosaic_node.overflow, Overflow::clip());
        let img = mosaic_img.expect("DefaultBackdrop ImageNode should attach when hero is None");
        assert_eq!(img.image, fallback_handle);
        assert_eq!(img.image_mode, NodeImageMode::Stretch);

        // Every DoorTile has matching 8px rounded radius and Overflow::clip().
        let door_nodes: Vec<(u8, BorderRadius, Overflow)> = world
            .query::<(&DoorTile, &Node)>()
            .iter(world)
            .map(|(t, n)| (t.door, n.border_radius, n.overflow))
            .collect();
        assert_eq!(door_nodes.len(), 24);
        for (door, radius, overflow) in door_nodes {
            assert_eq!(
                radius,
                BorderRadius::all(crate::shellkit::px_fixed(DOOR_OUTER_RADIUS)),
                "door {door} radius mismatch"
            );
            assert_eq!(overflow, Overflow::clip(), "door {door} must clip");
        }

        // Helper asserting all Text children of a row share one exact horizontal center line.
        let assert_row_aligned = |world: &World, container: Entity, label: &str| {
            let children = world.get::<Children>(container).expect("row children");
            let rects: Vec<(String, Rect)> = children
                .iter()
                .filter_map(|child| {
                    let text = world.get::<Text>(child)?;
                    Some((text.0.clone(), rect_of(world, child)))
                })
                .collect();
            assert!(
                rects.len() >= 2,
                "{label}: expected at least 2 text/icon children, got {rects:?}"
            );
            let first_y = rects[0].1.center().y;
            let first_h = rects[0].1.height();
            for (txt, rect) in &rects[1..] {
                assert!(
                    (rect.center().y - first_y).abs() <= 1.0,
                    "{label}: child {txt:?} vertical center {:.2} drifted from {:.2} ({rects:?})",
                    rect.center().y,
                    first_y
                );
                assert!(
                    (rect.height() - first_h).abs() <= 1.5,
                    "{label}: child {txt:?} height {:.2} mismatched {:.2} ({rects:?})",
                    rect.height(),
                    first_h
                );
            }
        };

        // Top floating TitleCrest (star + title).
        let title_crest = world
            .query_filtered::<Entity, With<TitleCrest>>()
            .single(world)
            .expect("TitleCrest");
        assert_row_aligned(world, title_crest, "TitleCrest");

        // Open door plates (Door 1 and Door 24: number + star).
        let open_plates: Vec<Entity> = world
            .query::<&DoorTile>()
            .iter(world)
            .filter_map(|t| (t.state == DoorState::Open).then_some(t.plate).flatten())
            .collect();
        assert_eq!(open_plates.len(), 2);
        for plate in open_plates {
            assert!(world.get::<DoorPlate>(plate).is_some());
            assert_row_aligned(world, plate, "Open DoorPlate");
        }

        // OpenedNiche reward crests (reward glyph + check glyph).
        let niches: Vec<Entity> = world
            .query_filtered::<Entity, With<OpenedNiche>>()
            .iter(world)
            .collect();
        assert_eq!(niches.len(), 2);
        for niche in niches {
            let crest = world.get::<Children>(niche).unwrap()[0];
            assert_row_aligned(world, crest, "OpenedNiche crest");
        }
    }

    // 2. Claimed Door detail view: goal row, reward strip, and all icon+label buttons align cleanly.
    let reward = sample_item(
        3,
        "Kaminfeuer-Spielmatte",
        "Hearthfire Playmat",
        Kind::Playmat,
        Source::Advent {
            year: 2026,
            door: 3,
        },
    );
    let mut detail_book = Book::default();
    detail_book.accept(Request::CurrentCalendar {}, Ok(sample_calendar()));
    detail_book.accept(
        Request::Collection { after: None },
        Ok(Response::Collection {
            items: vec![reward],
            next: None,
        }),
    );
    detail_book.screen = Screen::Door(3);
    let mut detail_app = advent_layout_app(1440.0, 900.0, Lang::De, detail_book);
    {
        let world = detail_app.world_mut();
        let action_buttons: Vec<(Entity, Action)> = world
            .query::<(Entity, &Action)>()
            .iter(world)
            .map(|(e, a)| (e, *a))
            .filter(|(_, a)| {
                matches!(
                    a,
                    Action::Calendar | Action::Claim | Action::PlayDoor { .. }
                )
            })
            .collect();
        assert_eq!(action_buttons.len(), 3);
        for (btn, _) in action_buttons {
            let node = world.get::<Node>(btn).unwrap();
            assert_eq!(node.overflow, Overflow::clip());
            let children = world.get::<Children>(btn).unwrap();
            let rects: Vec<Rect> = children
                .iter()
                .filter(|c| world.get::<Text>(*c).is_some())
                .map(|c| rect_of(world, c))
                .collect();
            assert_eq!(
                rects.len(),
                2,
                "Advent action button should carry icon + text"
            );
            assert!(
                (rects[0].center().y - rects[1].center().y).abs() <= 1.0,
                "button icon/text vertical center mismatch: {rects:?}"
            );
            assert!(
                (rects[0].height() - rects[1].height()).abs() <= 1.5,
                "button icon/text height mismatch: {rects:?}"
            );
        }

        // Goal row (bullseye icon + goal text) aligned cleanly on one horizontal center line.
        let bullseye = crate::hud::glyph::BULLSEYE.to_string();
        let goal_icon = world
            .query::<(Entity, &Text)>()
            .iter(world)
            .find(|(_, t)| t.0 == bullseye)
            .expect("puzzle goal bullseye icon")
            .0;
        let goal_row = world.get::<ChildOf>(goal_icon).unwrap().parent();
        let goal_children: Vec<Rect> = world
            .get::<Children>(goal_row)
            .unwrap()
            .iter()
            .filter(|c| world.get::<Text>(*c).is_some())
            .map(|c| rect_of(world, c))
            .collect();
        assert_eq!(goal_children.len(), 2);
        assert!(
            (goal_children[0].center().y - goal_children[1].center().y).abs() <= 1.0,
            "goal icon/text misaligned: {goal_children:?}"
        );
    }
}
