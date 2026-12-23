use super::*;
use crate::buildui::ElideText;
use crate::lobby::{Scrolled, deck_picker::dialog};
use crate::rank_art::RankArt;
use crate::shellkit::{InputClass, ShellMetrics, TextSize, Viewport};
use baylee_account::ranked::{DeckPreview, Format, League, PreviewSource, Rank};
use baylee_client_kit::elide::elide_cells;
use bevy::{text::TextLayoutInfo, ui::UiGlobalTransform};

/// The window sizes of the end-to-end tests (`baylee_client_e2e::Viewport::ALL`).
const WINDOWS: [(f32, f32); 7] = [
    (844., 390.),
    (720., 900.),
    (960., 700.),
    (1280., 720.),
    (1440., 900.),
    (1920., 1080.),
    (2560., 1440.),
];
/// Close to the most Central keeps of a deck name, 64 bytes.
const NAME: &str = "Die unendliche Geschichte der fünf Farben und ihrer Freunde";
const PARTNERS: [&str; 2] = [
    "Ardenn, Intrepid Archaeologist",
    "Rograkh, Son of Rohgahh of Kher Keep",
];

fn deck(format: &str, commanders: &[&str], artist: Option<&str>) -> DeckSummary {
    DeckSummary {
        name: NAME.into(),
        format: format.into(),
        identity: "WUBRG".into(),
        commanders: commanders.iter().map(ToString::to_string).collect(),
        leaders: artist
            .into_iter()
            .map(|artist| baylee_core::deckdigest::Leader {
                scryfall_id: uuid::Uuid::now_v7().to_string(),
                artist: artist.into(),
                ..default()
            })
            .collect(),
        copies: 100,
        side_copies: 15,
        ..default()
    }
}

fn league() -> LeagueMark {
    let rating = DeckPreview {
        format: Format::Commander,
        source: PreviewSource::Recorded,
        elo: 2101,
        edit_loss: 0,
        changed_copies: 0,
        compared_copies: 100,
        placement_games: 10,
        rank: Rank {
            league: League::Grandmaster,
            division: None,
            champion_place: None,
        },
    };
    LeagueMark::from_preview(rating, Lang::De).unwrap()
}

fn area(world: &World, id: Entity) -> Rect {
    Rect::from_center_size(
        world.get::<UiGlobalTransform>(id).unwrap().translation,
        world.get::<ComputedNode>(id).unwrap().size(),
    )
}

/// Words or a medal, where they are drawn, and for a line that can be cut
/// the whole of it and its cell.
type Drawn = (String, Rect, Option<(String, Rect)>);

/// Every text and medal a tile draws, as far as its letters reach: a text
/// node may be narrower than what it draws.
fn drawn(world: &mut World, tile: Entity) -> Vec<Drawn> {
    let mut children = world.query::<&Children>();
    let nodes: Vec<_> = children.query(world).iter_descendants(tile).collect();
    nodes
        .into_iter()
        .filter_map(|id| {
            let mut rect = area(world, id);
            let Some(text) = world.get::<Text>(id) else {
                world.get::<RankArt>(id)?;
                return Some(("medal".into(), rect, None));
            };
            if text.0.is_empty() {
                return None;
            }
            let laid = world.get::<TextLayoutInfo>(id).unwrap().size;
            rect.max.x = rect.max.x.max(rect.min.x + laid.x);
            let cell = world.get::<ElideText>(id).map(|elide| {
                let cell = world.get::<ChildOf>(id).unwrap().parent();
                (elide.full().to_owned(), area(world, cell))
            });
            Some((text.0.clone(), rect, cell))
        })
        .collect()
}

/// What is wrong with a tile: nothing it says may lie over anything else it
/// says or leave the tile, and each name is cut to the cell it stands in with
/// enough of it left to be recognised.
fn faults(world: &mut World, tile: Entity, names: &[String], told: &str) -> Vec<String> {
    let mut found = Vec::new();
    let card = area(world, tile).inflate(0.5);
    let all = drawn(world, tile);
    for (i, (said, rect, cell)) in all.iter().enumerate() {
        if !(card.contains(rect.min) && card.contains(rect.max)) {
            found.push(format!("\"{said}\" {rect:?} leaves the tile {card:?}"));
        }
        for (other, at, _) in &all[..i] {
            let shared = rect.intersect(*at);
            if shared.width() > 0.5 && shared.height() > 0.5 {
                found.push(format!("\"{said}\" {rect:?} lies over \"{other}\" {at:?}"));
            }
        }
        if let Some((full, cell)) = cell.as_ref().filter(|(full, _)| names.contains(full)) {
            if rect.width() > cell.width() + 0.5 {
                found.push(format!("\"{said}\" {rect:?} is wider than its {cell:?}"));
            }
            if said != full && !(said.ends_with('…') && said.chars().count() > 4) {
                found.push(format!("{full} reads \"{said}\""));
            }
        }
    }
    for name in names {
        let shown = |(_, _, cell): &Drawn| cell.as_ref().is_some_and(|(full, _)| full == name);
        if !all.iter().any(shown) {
            found.push(format!("{name} is not drawn"));
        }
    }
    found.into_iter().map(|f| format!("{told}: {f}")).collect()
}

fn settled(mut app: App) -> App {
    app.add_systems(
        PostUpdate,
        elide_cells.after(bevy::ui::UiSystems::PostLayout),
    );
    app.world_mut().flush();
    for _ in 0..12 {
        app.update();
    }
    app
}

#[test]
fn long_names_never_run_over_the_mana_the_tick_or_the_league_in_the_picker() {
    let mut found = Vec::new();
    for (width, height) in WINDOWS {
        for step in TextSize::ALL {
            let (mut app, fonts) = crate::face::testing::layout_app();
            let phone = height < 500.;
            let viewport = Viewport {
                input: if phone {
                    InputClass::Touch
                } else {
                    InputClass::Pointer
                },
                ..Viewport::desktop(width, height)
            };
            let kit = Kit {
                fonts: &fonts,
                m: ShellMetrics::of(viewport, step),
                language: Lang::De,
            };
            let mut commands = app.world_mut().commands();
            let decks = [
                (
                    deck("commander", &PARTNERS, Some("Magali Villeneuve")),
                    true,
                ),
                (deck("commander", &PARTNERS, None), true),
                (
                    deck("commander", &PARTNERS[..1], Some("Rebecca Guay")),
                    false,
                ),
                (deck("highlander", &[], None), true),
                (deck("standard", &[], Some("Rob Alexander")), false),
            ];
            let tiles: Vec<_> = decks
                .iter()
                .enumerate()
                .map(|(i, (deck, ranked))| {
                    let mark = ranked.then(league);
                    choice_card(&mut commands, kit, deck, mark, i == 0, ())
                })
                .collect();
            let root = commands
                .spawn(Node {
                    width: px(width),
                    height: px(height),
                    ..default()
                })
                .id();
            dialog::dialog(
                &mut commands,
                root,
                &LobbyState::default(),
                kit,
                &Scrolled::default(),
                dialog::Dialog {
                    title: "P1",
                    lead: &[],
                    filter: None,
                    format: None,
                    close: Press::Shared(SharedPress::PickerNothing),
                    tiles: &tiles,
                    extra: &[],
                    matches: tiles.len(),
                    footer: &[],
                },
            );
            let mut app = settled(app);
            for (tile, (deck, ranked)) in tiles.iter().zip(&decks) {
                let mut names = vec![NAME.to_owned()];
                if !deck.commanders.is_empty() {
                    names.push(deck.commanders.join(" · "));
                }
                let told = format!(
                    "{width}x{height} {step:?}, {} with {} commanders, ranked {ranked}",
                    deck.format,
                    deck.commanders.len()
                );
                found.extend(faults(app.world_mut(), *tile, &names, &told));
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn long_names_stay_in_their_cells_on_the_ranked_desk() {
    let mut found = Vec::new();
    for (width, height) in WINDOWS {
        for step in TextSize::ALL {
            let (mut app, fonts) = crate::face::testing::layout_app();
            let kit = Kit {
                fonts: &fonts,
                m: ShellMetrics::of(Viewport::desktop(width, height), step),
                language: Lang::De,
            };
            let mut commands = app.world_mut().commands();
            let deck = deck("commander", &PARTNERS, Some("Magali Villeneuve"));
            let tiles = [
                trigger_card(
                    &mut commands,
                    kit,
                    &deck,
                    Press::Shared(SharedPress::PickerNothing),
                ),
                locked_card(&mut commands, kit, &deck),
            ];
            commands
                .spawn(Node {
                    width: px(kit.m.scaled(340.).min(width - 24.)),
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .add_children(&tiles);
            let mut app = settled(app);
            let names = [NAME.to_owned(), PARTNERS.join(" · ")];
            for (tile, kind) in tiles.into_iter().zip(["trigger", "locked"]) {
                let told = format!("{width}x{height} {step:?}, {kind}");
                found.extend(faults(app.world_mut(), tile, &names, &told));
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}
