//! Every page of the administration laid out with the fonts it ships with: at
//! each size and in the languages with the longest words, no words over others,
//! none cut that is not shortened on purpose, and nothing beside its plate.

use super::super::{draw, plot, question, seed};
use super::{ask, page, typed};
use crate::lobby::LobbyState;
use crate::lobby::manage::{Page, Right};
use crate::shellkit::InputClass;
use crate::shellkit::focus::Stop;
use crate::shellkit::header::testing::{bounds, layout_app};
use baylee_client_core::i18n::Lang;
use baylee_client_core::manage::made_up::stand;
use baylee_client_kit::elide::{ElideText, elide_cells};
use bevy::prelude::*;
use bevy::ui::CalculatedClip;
use bevy::window::WindowResolution;

const SIZES: [(u32, u32); 5] = [
    (844, 390),
    (915, 412),
    (1024, 768),
    (1440, 900),
    (1920, 1080),
];

fn bench((width, height): (u32, u32), lang: Lang) -> App {
    let (mut app, fonts) = layout_app();
    let window = UVec2::new(width, height);
    let input = if height < 500 {
        InputClass::Touch
    } else {
        InputClass::default()
    };
    let ui = baylee_client_kit::scale::shell_scale(
        window.as_vec2(),
        window.as_vec2(),
        crate::shellkit::Platform::Desktop,
        input,
    );
    let mut state = LobbyState::default();
    state.lobby.set_lang(lang);
    app.insert_resource(fonts)
        .insert_resource(state)
        .insert_resource(UiScale(ui))
        .insert_resource(input)
        .init_resource::<Right>()
        .init_resource::<super::super::writing::Writing>()
        .init_resource::<Page>();
    crate::shellkit::entry::install::<super::super::writing::Writing>(&mut app);
    crate::ui_button::install(&mut app);
    // Under a question the page is hidden: what is seen is told by this alone.
    app.add_message::<crate::shellkit::focus::Activated>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>>()
        .add_plugins(bevy::camera::visibility::VisibilityPlugin)
        .add_systems(
            Update,
            (
                typed,
                ask,
                draw::draw,
                super::super::table::window,
                super::super::code::update,
                super::super::picture::update,
                super::super::picture::position,
                question::draw,
            )
                .chain(),
        )
        .add_systems(
            PostUpdate,
            (
                (draw::show_current, plot::paint, plot::point)
                    .chain()
                    .after(bevy::ui::UiSystems::Layout)
                    .before(bevy::ui::UiSystems::PostLayout),
                elide_cells.after(bevy::ui::UiSystems::PostLayout),
            ),
        );
    let world = app.world_mut();
    world.spawn(Window {
        resolution: WindowResolution::new(width, height).with_scale_factor_override(1.),
        ..default()
    });
    world.spawn((
        bevy::ui::IsDefaultUiCamera,
        Camera {
            computed: bevy::camera::ComputedCameraValues {
                target_info: Some(bevy::camera::RenderTargetInfo {
                    physical_size: window,
                    scale_factor: 1.,
                }),
                ..default()
            },
            ..default()
        },
    ));
    app
}

/// Some words where they are seen.
struct Seen {
    text: String,
    /// Where they stand, whole.
    whole: Rect,
    /// What of it is shown.
    shown: Rect,
}

// Nothing of the page is turned, so a clip is moved and no more.
fn visible_area(clip: &CalculatedClip) -> Rect {
    let all = Rect::from_corners(Vec2::MIN, Vec2::MAX);
    clip.rects().map_or(Rect::default(), |rects| {
        rects.iter().fold(all, |all, clip| {
            let by = clip.world_to_clip_local.translation;
            all.intersect(Rect::from_corners(clip.rect.min - by, clip.rect.max - by))
        })
    })
}

fn seen(app: &mut App) -> Vec<Seen> {
    let world = app.world_mut();
    let mut query = world.query_filtered::<(
        Entity,
        &Text,
        &ComputedNode,
        Option<&CalculatedClip>,
        &InheritedVisibility,
        Has<ElideText>,
    ), Without<plot::Canvas>>();
    let found: Vec<_> = query
        .iter(world)
        .filter(|(_, text, node, _, seen, _)| {
            seen.get() && !text.0.trim().is_empty() && node.size().min_element() > 0.0
        })
        .map(|(entity, text, _, clip, _, cut)| {
            let clip = clip.map(visible_area);
            (entity, text.0.clone(), clip, cut)
        })
        .collect();
    found
        .into_iter()
        .filter_map(|(entity, text, clip, cut)| {
            let whole = bounds(app.world(), entity);
            let shown = clip.map_or(whole, |clip| whole.intersect(clip));
            (!shown.is_empty()).then_some(Seen {
                text,
                whole: if cut { shown } else { whole },
                shown,
            })
        })
        .collect()
}

/// What is wrong with a page as it stands.
fn faults(app: &mut App, window: Vec2) -> Vec<String> {
    let mut wrong = Vec::new();
    targets(app.world_mut(), window, &mut wrong);
    let seen = seen(app);
    if seen.len() < 3 {
        wrong.push(format!("next to nothing is seen: {}", seen.len()));
    }
    for (at, one) in seen.iter().enumerate() {
        // A list that scrolls shows part of a line at its ends, never at its
        // sides.
        if one.whole.width() > one.shown.width() + 1.5 {
            wrong.push(format!("{:?} is cut at its side", one.text));
        }
        if one.shown.min.min_element() < -1.0
            || one.shown.max.x > window.x + 1.0
            || one.shown.max.y > window.y + 1.0
        {
            wrong.push(format!("{:?} is out of the window", one.text));
        }
        for two in &seen[at + 1..] {
            let over = one.shown.intersect(two.shown);
            if over.width() > 1.5 && over.height() > window.y / 200.0 {
                wrong.push(format!("{:?} stands over {:?}", one.text, two.text));
            }
        }
    }
    let world = app.world_mut();
    let mut cut = world.query::<(&Text, &ElideText)>();
    for (text, line) in cut.iter(world) {
        let (left, whole) = (text.0.chars().count(), line.full().chars().count());
        if text.0 != line.full() && left < whole.min(6) {
            wrong.push(format!(
                "{:?} is all that is left of {:?}",
                text.0,
                line.full()
            ));
        }
    }
    wrong
}

/// Check full targets even below the fold. A partial row at a scroll edge
/// keeps its whole hit area when brought into view.
fn targets(world: &mut World, window: Vec2, wrong: &mut Vec<String>) {
    let touch = *world.resource::<InputClass>() == InputClass::Touch;
    let mut controls = world.query::<(Entity, &Stop, &ComputedNode, &InheritedVisibility)>();
    let mut found: Vec<(Stop, Rect)> = Vec::new();
    for (entity, stop, node, shown) in controls.iter(world) {
        if !shown.get() || node.size().min_element() <= 0.0 {
            continue;
        }
        let area = bounds(world, entity);
        if touch && area.size().min_element() < 43.99 {
            wrong.push(format!("{stop:?} too small: {:?}", area.size()));
        }
        if area.min.x < -1.0 || area.max.x > window.x + 1.0 {
            wrong.push(format!("{stop:?} outside: {area:?}"));
        }
        let visible = world
            .get::<CalculatedClip>(entity)
            .map_or(area, |clip| area.intersect(visible_area(clip)));
        for (other, there) in &found {
            if other == stop {
                wrong.push(format!("two controls at {stop:?}"));
            }
            if touch && visible.intersect(*there).size().min_element() > 0.5 {
                wrong.push(format!("{stop:?} overlaps {other:?}"));
            }
        }
        found.push((*stop, visible));
    }
    if touch
        && let Some((_, node)) = world
            .query::<(&draw::Slot, &ComputedNode)>()
            .iter(world)
            .find(|(slot, _)| **slot == draw::Slot::Header)
    {
        let height = node.size().y;
        if !(44.0..=48.0).contains(&height) {
            wrong.push(format!("header height {height}"));
        }
    }
}

fn settle(app: &mut App) {
    for _ in 0..8 {
        app.update();
    }
}

fn every_page(lang: Lang) {
    let mut wrong = Vec::new();
    for size in SIZES {
        let mut app = bench(size, lang);
        let window = UVec2::from(size).as_vec2();
        for (name, desk) in stand::pages(seed::CLOCK) {
            seed::stand(&mut app.world_mut().resource_mut::<Page>(), desk);
            settle(&mut app);
            assert!(page(&app).is_open());
            for fault in faults(&mut app, window) {
                wrong.push(format!("{name} at {}x{}: {fault}", size.0, size.1));
            }
        }
    }
    let count = wrong.len();
    wrong.truncate(60);
    assert!(wrong.is_empty(), "{count} faults:\n{}", wrong.join("\n"));
}

#[test]
fn an_open_page_can_switch_between_phone_and_desktop() {
    let mut app = bench((844, 390), Lang::De);
    seed::page(&mut app.world_mut().resource_mut::<Page>(), 40, "tables");
    settle(&mut app);
    for (width, height) in [(1024, 768), (915, 412), (1440, 900)] {
        let world = app.world_mut();
        let window = UVec2::new(width, height);
        let input = if height < 500 {
            InputClass::Touch
        } else {
            InputClass::default()
        };
        world.insert_resource(input);
        world.insert_resource(UiScale(baylee_client_kit::scale::shell_scale(
            window.as_vec2(),
            window.as_vec2(),
            crate::shellkit::Platform::Desktop,
            input,
        )));
        world
            .query::<&mut Window>()
            .single_mut(world)
            .expect("window")
            .resolution
            .set_physical_resolution(width, height);
        world
            .query::<&mut Camera>()
            .single_mut(world)
            .expect("camera")
            .computed
            .target_info
            .as_mut()
            .expect("viewport")
            .physical_size = window;
        settle(&mut app);
        let faults = faults(&mut app, window.as_vec2());
        assert!(faults.is_empty(), "{window}: {faults:?}");
    }
}

#[test]
fn every_page_stands_in_english() {
    every_page(Lang::En);
}

#[test]
fn every_page_stands_in_german() {
    every_page(Lang::De);
}

#[test]
fn every_page_stands_in_russian() {
    every_page(Lang::Ru);
}

#[test]
fn each_section_can_explain_why_it_has_no_readings() {
    use baylee_client_core::manage::desk::section::Section;
    for size in SIZES {
        let mut app = bench(size, Lang::Ru);
        for section in Section::ALL {
            for state in ["empty", "loading", "refused", "unsupported"] {
                let spec = format!("{} {state}", section.key());
                seed::page(&mut app.world_mut().resource_mut::<Page>(), 40, &spec);
                settle(&mut app);
                let sheet = page(&app).sheet().expect("a page");
                assert_eq!(sheet.section, section, "{spec}");
                let faults = faults(&mut app, UVec2::from(size).as_vec2());
                assert!(faults.is_empty(), "{size:?} {spec}: {faults:?}");
            }
        }
    }
}

#[test]
fn a_photo_fits_the_page_and_grows_over_it() {
    use super::super::{Action, look::Preview, picture::Stage};
    for (width, height) in [(844, 390), (1440, 900)] {
        let mut app = bench((width, height), Lang::En);
        seed::page(
            &mut app.world_mut().resource_mut::<Page>(),
            40,
            "reports picture",
        );
        let mut loaded = None;
        for _ in 0..500 {
            app.update();
            let world = app.world_mut();
            loaded = world
                .query::<(&Action, &ComputedNode)>()
                .iter(world)
                .find_map(|(a, n)| {
                    if let Action::Look(preview @ Preview::Picture(..)) = a {
                        Some((preview.clone(), n.size().y * n.inverse_scale_factor()))
                    } else {
                        None
                    }
                });
            if loaded.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        let (preview, thumb) = loaded.expect("the bundled picture");
        assert!(thumb > 0.0 && thumb <= 321.0, "{thumb}");
        app.world_mut().resource_mut::<Page>().preview = Some(preview);
        settle(&mut app);
        let world = app.world_mut();
        let stage = world
            .query_filtered::<&ComputedNode, With<Stage>>()
            .single(world)
            .unwrap();
        assert!(stage.size().y > UVec2::new(width, height).as_vec2().y * 0.55);
        let mut buttons = 0;
        for (action, node, _) in world.query::<(&Action, &ComputedNode, &Stop)>().iter(world) {
            if matches!(action, Action::Zoom(_) | Action::Dismiss) {
                buttons += 1;
                if height < 500 {
                    assert!(node.size().min_element() >= 43.99);
                }
            }
        }
        assert_eq!(buttons, 3);
    }
}

/// What a page says while nothing came, when it is refused, and what it asks.
#[test]
fn the_states_and_the_questions_stand_at_every_size() {
    let mut wrong = Vec::new();
    for size in SIZES {
        let mut app = bench(size, Lang::De);
        let window = UVec2::from(size).as_vec2();
        for spec in [
            "overview loading",
            "log code",
            "reports prose",
            "reports picture",
            "reports broken-picture",
            "notices open",
            "log part1 open",
            "statistics refused",
            "tables old",
            "overview older",
            "tables unwatched",
            "overview ended",
            "tables open ask",
            "tables open ask3",
            "players open ask",
            "players open ask3",
            "players open ask4",
            "players ask",
            "notices ask",
            "ai-players ask",
            "services ask",
            "services goesback",
            "services systemd",
            "services nobody",
            "database ask",
            "database systemd",
            "settings ask",
            "settings ask2",
            "settings unplanned ask3",
            "gateways ask",
            "accounts open ask",
            "accounts open history",
            "accounts open portrait",
            "gateways open",
            "gateways part1 receipt",
            "gateways part2 receipt",
            "reports open",
            "seasons open ask",
            "seasons gap ask",
            "accounts open ask3",
            "accounts open ask6",
            "ai-players part2 ask",
            "ai-players part4 ask",
            "service part1 ask",
            "service part1 ask2",
            "service part2 ask",
            "broadcasts ask",
            "gateways part1 ask",
            "today",
        ] {
            seed::page(&mut app.world_mut().resource_mut::<Page>(), 40, spec);
            settle(&mut app);
            if spec == "tables open ask" {
                assert!(page(&app).asks_something());
            }
            for fault in faults(&mut app, window) {
                wrong.push(format!("{spec} at {}x{}: {fault}", size.0, size.1));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The side list is longer than a phone is high.
#[test]
fn the_section_one_comes_to_stands_in_view_in_the_side_list() {
    let mut app = bench(SIZES[0], Lang::De);
    for spec in ["audit", "overview", "accounts"] {
        seed::page(&mut app.world_mut().resource_mut::<Page>(), 40, spec);
        settle(&mut app);
        let world = app.world_mut();
        let (entry, parent) = world
            .query_filtered::<(Entity, &ChildOf), With<draw::Current>>()
            .single(world)
            .map(|(entity, parent)| (entity, parent.parent()))
            .expect("one is at it");
        let (entry, list) = (bounds(world, entry), bounds(world, parent));
        assert!(
            entry.min.y >= list.min.y - 1.0 && entry.max.y <= list.max.y + 1.0,
            "{spec}: {entry:?} in {list:?}"
        );
    }
}

/// Where a window is as low as a phone the names of the list would take a fifth
/// of its width: there its icons stand alone, and the page says which it is.
#[test]
fn the_list_folds_to_its_icons_in_a_low_window_and_the_page_says_its_name() {
    let says = |size: (u32, u32), touch: bool| -> Vec<String> {
        let mut app = bench(size, Lang::En);
        if !touch {
            app.insert_resource(InputClass::default());
            app.insert_resource(UiScale(crate::hud::scale::fit_scale(
                UVec2::from(size).as_vec2(),
                crate::shellkit::Platform::Desktop,
            )));
        }
        seed::page(&mut app.world_mut().resource_mut::<Page>(), 40, "services");
        settle(&mut app);
        seen(&mut app).into_iter().map(|seen| seen.text).collect()
    };
    for touch in [true, false] {
        let low = says((844, 390), touch);
        assert!(!low.iter().any(|text| text == "Card use"), "{low:?}");
        let named = low.iter().filter(|text| *text == "Services and updates");
        assert_eq!(named.count(), 1, "{low:?}");
    }
    let high = says((1920, 1080), false);
    for text in ["Card use", "Play", "People"] {
        assert!(high.iter().any(|seen| seen == text), "{text}: {high:?}");
    }
}

/// A paragraph is a row of runs, which no reading of the plain texts sees: it runs
/// across its plate instead of falling down it a letter at a time.
#[test]
fn a_reports_prose_runs_across_its_plate() {
    for size in SIZES {
        let mut app = bench(size, Lang::En);
        seed::page(
            &mut app.world_mut().resource_mut::<Page>(),
            30,
            "reports prose",
        );
        settle(&mut app);
        let world = app.world_mut();
        let mut runs =
            world.query_filtered::<(&Text, &Children, &ComputedNode), With<TextLayout>>();
        let mut paragraphs = 0;
        for (text, children, node) in runs.iter(world) {
            if !text.is_empty() || children.is_empty() {
                continue;
            }
            paragraphs += 1;
            // One sign after a link is narrow too, on its one line.
            let (wide, high) = (node.size().x, node.size().y);
            let falls = high > 90.0 && high > wide * 2.0;
            assert!(!falls, "{size:?}: {:?} is a column", node.size());
        }
        assert!(paragraphs > 5, "{paragraphs}");
    }
}

// A phone can fit most of the six sample rows at once. Leave several
// screens of rows beyond the scroll target, even with the footer in view.
fn long_inbox(mut page: ResMut<Page>) {
    use baylee_client_core::manage::desk::sheet::Block;
    let Some((_, sheet)) = &mut page.sheet else {
        return;
    };
    if let Some(at) = sheet.blocks.iter().position(|block| {
        matches!(block, Block::Table(t) if t.id == "reports" && (1..24).contains(&t.rows.len()))
    }) && let Block::Table(t) = &mut std::sync::Arc::make_mut(sheet).blocks[at]
    {
        while t.rows.len() < 24 {
            t.rows.extend_from_within(..);
        }
    }
}

#[test]
fn scrolling_the_inbox_keeps_the_head_and_mounts_the_visible_rows() {
    use super::super::table::{Pinned, Viewport, WindowRow};
    for size in [SIZES[0], SIZES[1]] {
        let mut app = bench(size, Lang::En);
        app.add_systems(Update, long_inbox.after(ask).before(draw::draw));
        seed::page(&mut app.world_mut().resource_mut::<Page>(), 40, "reports");
        settle(&mut app);
        let world = app.world_mut();
        let view = world
            .query_filtered::<Entity, With<Viewport>>()
            .single(world)
            .unwrap();
        let head = world
            .query_filtered::<Entity, With<Pinned>>()
            .single(world)
            .unwrap();
        let mut rows: Vec<_> = world
            .query_filtered::<Entity, With<WindowRow>>()
            .iter(world)
            .collect();
        rows.sort_by(|a, b| bounds(world, *a).min.y.total_cmp(&bounds(world, *b).min.y));
        assert!(rows.len() >= 24);
        let heights: Vec<_> = rows.iter().map(|e| bounds(world, *e).height()).collect();
        let top = bounds(world, view).min.y;
        let inv = world
            .get::<ComputedNode>(view)
            .unwrap()
            .inverse_scale_factor();
        let start = (bounds(world, head).min.y - top) * inv;
        let offset = (bounds(world, rows[8]).min.y - top) * inv;
        world.get_mut::<ScrollPosition>(view).unwrap().y = offset;
        settle(&mut app);
        let world = app.world_mut();
        assert!(
            (bounds(world, head).min.y - top).abs() <= 1.5,
            "{size:?} header at {:?}, top {top}",
            bounds(world, head)
        );
        assert!(world.get::<Children>(rows[0]).is_none());
        assert!(world.get::<Children>(rows[9]).is_some());
        for (row, height) in rows.iter().zip(heights) {
            assert!((bounds(world, *row).height() - height).abs() <= 1.5);
        }
        world.get_mut::<ScrollPosition>(view).unwrap().y = start;
        settle(&mut app);
        let world = app.world_mut();
        assert!(world.get::<Children>(*rows.last().unwrap()).is_none());
        assert!(world.get::<Children>(rows[0]).is_some());
        world.get_mut::<ScrollPosition>(view).unwrap().y = 0.;
        settle(&mut app);
        let world = app.world_mut();
        assert!(bounds(world, head).min.y > top);
    }
}
