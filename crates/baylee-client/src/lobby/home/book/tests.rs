use super::{BookPress, LEAST, Pages, Part, Pen, SIZE, draw};
use crate::lobby::{HubPress, Press};
use baylee_client_core::challenges::api::Tier;
use baylee_client_core::i18n::Lang;
use baylee_client_core::lobby::home::book::{Book, Deck, Honour, Line, Record, Seal};
use baylee_client_core::lobby::home::{Fit, News};
use bevy::camera::{ComputedCameraValues, RenderTargetInfo};
use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;

/// The fullest book there is, and the one of somebody not connected.
fn books() -> [Book; 2] {
    let deck = Some(Deck {
        name: "Elves of the Glade".into(),
        format: "Commander".into(),
    });
    let seal = |of, count| Seal {
        of,
        tier: Tier::Gold,
        count,
    };
    [
        Book {
            connected: true,
            name: "Wanderer".into(),
            tag: Some("#0042".into()),
            rank: Some("Platin III \u{b7} 2104".into()),
            waits: Some(News::Game),
            deck: deck.clone(),
            news: Some("New: 0.5.0-beta.12".into()),
            seals: vec![
                seal(Honour::Daily, 365),
                seal(Honour::Weekly, 52),
                seal(Honour::Tower, 2000),
            ],
            record: Some(Record {
                games: 12_480,
                won: 6_027,
                streak: 116,
            }),
            ways: vec![Line::Profile, Line::Games, Line::Decks, Line::Customize],
        },
        Book {
            name: "Wanderer".into(),
            deck,
            ways: vec![Line::Decks, Line::Connect],
            ..Book::default()
        },
    ]
}

fn bounds(node: &ComputedNode, at: &UiGlobalTransform) -> Rect {
    Rect::from_center_size(at.translation, node.size())
}

/// Every word stands on its page in every language and window: no box runs
/// over its foot, no word over its side, and none meets the sign at a row's
/// end.
#[test]
fn every_language_fits_the_pages() {
    let mut wrong = Vec::new();
    for lang in Lang::SUPPORTED {
        let (mut app, fonts) = crate::face::testing::layout_app();
        crate::face::testing::speak(&mut app, lang);
        let camera = app.world_mut().spawn(IsDefaultUiCamera).id();
        for window in [
            (1180.0, 680.0),
            (1280.0, 720.0),
            (1600.0, 1200.0),
            (1920.0, 1080.0),
            (3840.0, 2160.0),
        ] {
            app.world_mut().entity_mut(camera).insert(Camera {
                computed: ComputedCameraValues {
                    target_info: Some(RenderTargetInfo {
                        physical_size: Vec2::from(window).as_uvec2(),
                        scale_factor: 1.0,
                    }),
                    ..default()
                },
                ..default()
            });
            let fit = Fit::of(window, window).expect("a window the home covers");
            for book in books() {
                let connected = book.connected;
                let what = format!("{lang:?} {window:?} connected {connected}");
                let pen = Pen {
                    fonts: &fonts,
                    lang,
                    u: fit.u,
                    text: fit.size(SIZE, LEAST),
                    head: fit.size(super::HEAD, super::HEAD_LEAST),
                };
                let pages = Pages {
                    fit,
                    lang,
                    book,
                    face: None,
                };
                let press = Press::Hub(HubPress::Book(BookPress::Open));
                draw(
                    &mut app.world_mut().commands(),
                    &pen,
                    pages,
                    &[Some(press); Line::ALL.len()],
                );
                app.world_mut().flush();
                for _ in 0..3 {
                    app.update();
                }
                wrong.extend(misfits(&mut app, &what));
                let root = app
                    .world_mut()
                    .query_filtered::<Entity, With<Pages>>()
                    .single(app.world())
                    .expect("one book");
                app.world_mut().entity_mut(root).despawn();
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// What of the book drawn here leaves its box.
fn misfits(app: &mut App, what: &str) -> Vec<String> {
    let mut wrong = Vec::new();
    let world = app.world_mut();
    let mut parts = world.query::<(&Part, &ComputedNode, &UiGlobalTransform, &Children)>();
    let mut nodes = world.query::<(&ComputedNode, &UiGlobalTransform, Option<&Text>)>();
    let mut trees = world.query::<&Children>();
    let mut seen = 0;
    for (part, node, at, children) in parts.iter(world) {
        let page = bounds(node, at);
        let mut open: Vec<Entity> = children.iter().collect();
        while let Some(entity) = open.pop() {
            if let Ok(more) = trees.get(world, entity) {
                open.extend(more.iter());
            }
            let Ok((node, at, text)) = nodes.get(world, entity) else {
                continue;
            };
            let lies = bounds(node, at);
            if lies.max.y > page.max.y + 0.5 {
                wrong.push(format!(
                    "{what} {part:?}: {:?} ends {:.0} under its page",
                    text.map_or("a box", |t| t.0.as_str()),
                    lies.max.y - page.max.y
                ));
            }
            let Some(text) = text else {
                continue;
            };
            seen += 1;
            // A box and what ends on its edge are rounded to pixels apart.
            if lies.max.x > page.max.x + 1.05 || lies.min.x < page.min.x - 1.05 {
                wrong.push(format!(
                    "{what} {part:?}: {:?} is {:.0} wide on a page of {:.0}, {:.1} beside it",
                    text.0,
                    lies.width(),
                    page.width(),
                    (lies.max.x - page.max.x).max(page.min.x - lies.min.x)
                ));
            }
        }
        // Words beside each other do not meet.
        for entity in children {
            let Ok(line) = trees.get(world, *entity) else {
                continue;
            };
            let words: Vec<Rect> = line
                .iter()
                .filter_map(|e| nodes.get(world, e).ok())
                .map(|(node, at, _)| bounds(node, at))
                .collect();
            for pair in words.windows(2) {
                if pair[0].max.x > pair[1].min.x + 0.5 && pair[0].max.y > pair[1].min.y + 0.5 {
                    wrong.push(format!("{what} {part:?}: two things meet in one line"));
                }
            }
        }
    }
    assert!(seen > 8, "{what}: only {seen} words were laid out");
    wrong
}
