//! Every page of the administration laid out with the fonts it ships with: at
//! each size and in the languages with the longest words, no words over others,
//! none cut that is not shortened on purpose, and nothing beside its plate.

use super::super::{draw, plot, question, seed};
use super::{ask, page, typed};
use crate::lobby::LobbyState;
use crate::lobby::manage::{Page, Right};
use crate::shellkit::InputClass;
use crate::shellkit::header::testing::{bounds, layout_app};
use baylee_client_core::i18n::Lang;
use baylee_client_core::manage::made_up::stand;
use baylee_client_kit::elide::{ElideText, elide_cells};
use bevy::prelude::*;
use bevy::ui::CalculatedClip;
use bevy::window::WindowResolution;

const SIZES: [(u32, u32); 4] = [(844, 390), (1280, 720), (1920, 1080), (3840, 2160)];

fn bench((width, height): (u32, u32), lang: Lang) -> App {
    let (mut app, fonts) = layout_app();
    let window = UVec2::new(width, height);
    let ui = crate::hud::scale::fit_scale(window.as_vec2(), crate::shellkit::Platform::Desktop);
    let mut state = LobbyState::default();
    state.lobby.set_lang(lang);
    app.insert_resource(fonts)
        .insert_resource(state)
        .insert_resource(UiScale(ui))
        .insert_resource(if height < 500 {
            InputClass::Touch
        } else {
            InputClass::default()
        })
        .init_resource::<Right>()
        .init_resource::<Page>();
    crate::ui_button::install(&mut app);
    // Under a question the page is hidden: what is seen is told by this alone.
    app.init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>>()
        .add_plugins(bevy::camera::visibility::VisibilityPlugin)
        .add_systems(Update, (typed, ask, draw::draw, question::draw).chain())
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
            // Nothing of the page is turned, so a clip is moved and no more.
            let clip = clip.map(|clip| {
                let all = Rect::from_corners(Vec2::MIN, Vec2::MAX);
                clip.rects().map_or(Rect::default(), |rects| {
                    rects.iter().fold(all, |all, clip| {
                        let by = clip.world_to_clip_local.translation;
                        all.intersect(Rect::from_corners(clip.rect.min - by, clip.rect.max - by))
                    })
                })
            });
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
        if one.shown.max.x > window.x + 1.0 || one.shown.max.y > window.y + 1.0 {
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
fn every_page_stands_in_english() {
    every_page(Lang::En);
}

#[test]
fn every_page_stands_in_german() {
    every_page(Lang::De);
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
            "statistics refused",
            "tables old",
            "overview older",
            "tables unwatched",
            "overview ended",
            "tables open ask",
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
            "gateways ask",
            "accounts open ask",
        ] {
            seed::page(&mut app.world_mut().resource_mut::<Page>(), 40, spec);
            settle(&mut app);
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
