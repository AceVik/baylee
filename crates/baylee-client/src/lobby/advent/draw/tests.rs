use super::{Action, Book, NavStrip, Root, Screen, Scroller, SheetSurface, render};
use crate::{
    lobby::LobbyState,
    shellkit::surfaces::{ModalKey, ModalScrim},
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
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowResolution};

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

    let (mut app, fonts) = crate::face::tests::layout_app();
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

fn rect_of(world: &World, entity: Entity) -> Rect {
    let cn = world.get::<ComputedNode>(entity).expect("laid out");
    let gt = world
        .get::<UiGlobalTransform>(entity)
        .expect("UI transform");
    let inv = cn.inverse_scale_factor();
    Rect::from_center_size(gt.translation * inv, cn.size() * inv)
}

#[test]
fn calendar_sheet_fits_without_scroll_or_dead_void_across_desktop_resolutions() {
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

            // Scroller must not overflow vertically (no clipped bottom door row at 720p).
            let scroller = world
                .query_filtered::<&ComputedNode, With<Scroller>>()
                .single(world)
                .expect("scroller");
            let inv = scroller.inverse_scale_factor();
            let view_h = scroller.size().y * inv;
            let content_h = scroller.content_size().y * inv;
            assert!(
                content_h <= view_h + 1.5,
                "{w}x{h} {lang:?}: calendar overflows vertically (content {content_h:.1} > view {view_h:.1})"
            );

            // Mosaic preserves 3:2 aspect ratio, fills body width without side void,
            // and sheet height hugs mosaic without excessive bottom dead void.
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
            let side_slack = (sheet_rect.width() - mosaic_rect.width() - 42.0).abs();
            assert!(
                side_slack < 6.0,
                "{w}x{h}: wasted horizontal slack {side_slack:.1}px (sheet {}, mosaic {})",
                sheet_rect.width(),
                mosaic_rect.width()
            );
            let vertical_chrome = sheet_rect.height() - mosaic_rect.height();
            assert!(
                vertical_chrome < 175.0,
                "{w}x{h}: excessive dead vertical void inside calendar sheet ({vertical_chrome:.1}px chrome)"
            );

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
    assert!(mosaic_1080.width() > 950.0);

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
        mosaic_720.width() < mosaic_1080.width() - 200.0,
        "mosaic did not resize on window height shrink: 1080={mosaic_1080:?} 720={mosaic_720:?}"
    );
    assert!(
        sheet_720.max.y <= 720.5,
        "resized sheet overflowed 720p viewport: {sheet_720:?}"
    );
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

            // Duplicate "Meine Sammlung" heading removed: appears only once (in NavStrip tab).
            let gallery_labels = world
                .query::<&Text>()
                .iter(world)
                .filter(|t| t.0 == "Meine Sammlung")
                .count();
            assert_eq!(
                gallery_labels, 1,
                "Meine Sammlung should appear once (tab), not duplicated inside body"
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
fn off_season_gallery_hides_redundant_nav_and_hugs_content() {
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
    let nav = world
        .query_filtered::<&Node, With<NavStrip>>()
        .single(world)
        .unwrap();
    assert_eq!(nav.display, Display::None);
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

    for item in [playmat.clone(), sleeve.clone()] {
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
        let mut app = advent_layout_app(1920.0, 1080.0, Lang::De, book);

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
            sheet_rect.height() < 600.0,
            "{:?} item sheet should hug content at 1080p, got {}",
            item.kind,
            sheet_rect.height()
        );

        let preview_e = world
            .query_filtered::<Entity, With<crate::event_cosmetics::CosmeticPreview>>()
            .single(world)
            .expect("cosmetic preview");
        let preview_rect = rect_of(world, preview_e);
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
        assert!(
            deck_rect.width() < sheet_rect.width() * 0.5,
            "{:?} apply button stretched too wide: {} inside {}",
            item.kind,
            deck_rect.width(),
            sheet_rect.width()
        );
    }
}
