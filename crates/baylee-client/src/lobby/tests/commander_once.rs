//! A commander stands once wherever a deck is shown: in its own place, with
//! the other cards in the list and their number beside it (25.12.2026: "with
//! the commander it is now 101").

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;
use crate::buildui::{DeckTab, Pane};
use baylee_client_core::deckbuilder::PoolCard;
use baylee_client_core::lobby::library::{History, HouseDeck, Reply, Revision, Snapshot};

/// The leader's place in the pool: after the elves and the forest.
const LEADER: usize = 2;
const PARTNER: usize = 3;

fn leaders() -> Vec<PoolCard> {
    let mut cards = pool_cards();
    for (index, name, partner) in [(3, "Captain of Roots", 4), (4, "Keeper of Rain", 3)] {
        cards.push(PoolCard {
            index,
            name: name.to_string(),
            english_name: name.to_string(),
            commander: true,
            partners: vec![partner],
            identity: "G".to_string(),
            ..cards[0].clone()
        });
    }
    cards
}

/// The builder open on a hundred stored cards, `named` leading them.
fn led(app: &mut App, width: f32, height: f32, rows: &[&str], named: &[&str]) {
    let owned = |lines: &[&str]| lines.iter().map(|l| (*l).to_string()).collect::<Vec<_>>();
    sized(app, width);
    app.world_mut()
        .query::<&mut Window>()
        .single_mut(app.world_mut())
        .unwrap()
        .resolution
        .set(width, height);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.build = crate::buildui::BuildUi::opened();
        state.lobby.build_deck();
        let deck = state.lobby.builder_mut();
        deck.set_pool(leaders(), true);
        deck.load("d1", "Roots", &owned(rows), &[], &owned(named));
        deck.set_format("commander");
        assert_eq!(deck.commanders().len(), named.len());
    }
    for _ in 0..3 {
        app.update();
    }
}

const ONE: [&str; 3] = ["1 Captain of Roots", "31 Llanowar Elves", "68 Forest"];
const TWO: [&str; 4] = [
    "1 Captain of Roots",
    "1 Keeper of Rain",
    "31 Llanowar Elves",
    "67 Forest",
];

/// The rows the deck list draws, by the stored row each stands for.
fn deck_rows(app: &mut App) -> Vec<usize> {
    presses(app)
        .into_iter()
        .filter_map(|press| match press {
            Press::Build(BuildPress::RemoveRow(at)) => Some(at),
            _ => None,
        })
        .collect()
}

/// Every text under one node.
fn words_in(app: &App, entity: Entity) -> Vec<String> {
    let world = app.world();
    let mut said = Vec::new();
    let mut open = vec![entity];
    while let Some(at) = open.pop() {
        said.extend(world.get::<Text>(at).map(|text| text.0.clone()));
        open.extend(world.get::<Children>(at).into_iter().flatten());
    }
    said
}

fn says(app: &mut App, wanted: &str) -> bool {
    let said = labels(app);
    let there = said.iter().any(|text| text == wanted);
    if !there {
        eprintln!("not said: {wanted:?} in {said:?}");
    }
    there
}

#[test]
fn the_builder_shows_the_commander_in_its_own_place_alone() {
    let mut app = headless();
    stocked(&mut app);
    led(&mut app, 1400.0, 900.0, &ONE, &["Captain of Roots"]);
    let rows = deck_rows(&mut app);
    assert_eq!(rows, [1, 2], "the leader's row, the first, is not listed");
    assert!(presses(&mut app).contains(&Press::Build(BuildPress::InspectCommander(LEADER))));
    assert!(says(&mut app, "COMMANDER · 1"));
    assert!(says(&mut app, "99 + 1 of 100 cards"));
    assert!(!labels(&mut app).iter().any(|text| text.contains("101")));

    led(
        &mut app,
        1400.0,
        900.0,
        &TWO,
        &["Captain of Roots", "Keeper of Rain"],
    );
    assert_eq!(deck_rows(&mut app), [2, 3]);
    let there = presses(&mut app);
    for slot in [LEADER, PARTNER] {
        assert!(there.contains(&Press::Build(BuildPress::InspectCommander(slot))));
    }
    assert!(says(&mut app, "COMMANDER · 2"));
    assert!(says(&mut app, "98 + 2 of 100 cards"));

    // Without a commander nothing is left out.
    led(&mut app, 1400.0, 900.0, &ONE, &[]);
    assert_eq!(deck_rows(&mut app), [0, 1, 2]);
    assert!(says(&mut app, "100 of 100 cards"));
}

/// A second copy of the commander is a mistake the player has to see, and
/// taking it out leaves the commander where it is.
#[test]
fn a_surplus_commander_is_a_row_that_can_be_taken_out() {
    let mut app = headless();
    stocked(&mut app);
    let rows = ["3 Captain of Roots", "31 Llanowar Elves", "68 Forest"];
    led(&mut app, 1400.0, 900.0, &rows, &["Captain of Roots"]);
    assert_eq!(deck_rows(&mut app), [0, 1, 2]);
    assert!(says(&mut app, "101 + 1 of 100 cards"));
    let row = press_target(&mut app, Press::Build(BuildPress::InspectRow(0)));
    let said = words_in(&app, row);
    assert!(said.contains(&"2".to_string()), "two too many: {said:?}");
    assert!(!said.contains(&"3".to_string()), "{said:?}");

    press(&mut app, Press::Build(BuildPress::DeckMenu(0)));
    press(&mut app, Press::Build(BuildPress::RemoveAll(0)));
    let deck = app.world().resource::<LobbyState>().lobby.builder();
    assert_eq!(deck.commanders(), [LEADER]);
    assert_eq!(deck.count_of(LEADER, Zone::Main), 1, "its own copy stays");
    app.update();
    assert_eq!(deck_rows(&mut app), [1, 2]);
    assert!(says(&mut app, "99 + 1 of 100 cards"));
}

/// The commander's line does what a deck row does, at every shape that has
/// one: a press opens its card, on the printing the deck holds.
#[test]
fn a_press_on_the_commanders_line_opens_its_card() {
    use crate::buildui::BUILDER;
    use crate::shellkit::focus::Stop;
    for (width, height) in [(1400.0, 900.0), (844.0, 390.0)] {
        let mut app = headless();
        stocked(&mut app);
        led(&mut app, width, height, &ONE, &["Captain of Roots"]);
        // The keyboard has no list row to reach it by, so it stops here.
        let line = press_target(&mut app, Press::Build(BuildPress::InspectCommander(LEADER)));
        assert_eq!(
            app.world().get::<Stop>(line),
            Some(&Stop::item(BUILDER, "leader", 0))
        );
        press(&mut app, Press::Build(BuildPress::InspectCommander(LEADER)));
        assert_eq!(opened(&app), Some(LEADER), "{width}x{height}");
    }
}

/// The card whose window is open.
fn opened(app: &App) -> Option<usize> {
    let deck = app.world().resource::<LobbyState>().lobby.builder();
    deck.picker()
        .map(baylee_client_core::deckbuilder::Picker::slot)
}

/// `Enter` on the commander's line, with the keyboard on it, opens its card.
#[test]
fn enter_on_the_commanders_line_opens_its_card() {
    use bevy::input_focus::{FocusCause, InputFocus};
    let mut app = headless();
    stocked(&mut app);
    led(&mut app, 1400.0, 900.0, &ONE, &["Captain of Roots"]);
    app.world_mut().resource_mut::<LobbyState>().build.nav = crate::buildui::Nav::Idle;
    app.update();
    let line = press_target(&mut app, Press::Build(BuildPress::InspectCommander(LEADER)));
    app.world_mut()
        .resource_mut::<InputFocus>()
        .set(line, FocusCause::Navigated);
    app.update();
    app.world_mut()
        .resource_mut::<Messages<KeyboardInput>>()
        .write(pressed(KeyCode::Enter, Key::Enter));
    for _ in 0..3 {
        app.update();
    }
    assert_eq!(opened(&app), Some(LEADER));
}

/// The shapes without the wide foot say the same two numbers.
#[test]
fn the_narrow_bar_and_the_phones_rail_count_the_commander_beside_the_rest() {
    let mut app = headless();
    stocked(&mut app);
    led(&mut app, 960.0, 700.0, &ONE, &["Captain of Roots"]);
    app.world_mut().resource_mut::<LobbyState>().build.pane = Pane::Deck;
    app.update();
    assert!(says(&mut app, "Deck · 99 + 1"));

    let mut app = headless();
    stocked(&mut app);
    led(&mut app, 844.0, 390.0, &ONE, &["Captain of Roots"]);
    assert!(says(&mut app, "COMMANDER · 1"));
    let said = labels(&mut app);
    assert!(said.iter().any(|text| text == "99"), "{said:?}");
    assert!(!said.iter().any(|text| text == "100"), "{said:?}");
}

/// The Stats page counts the cards the list shows, and says that it does.
#[test]
fn the_stats_say_that_the_commander_is_not_counted() {
    let mut app = headless();
    stocked(&mut app);
    led(&mut app, 1400.0, 900.0, &ONE, &["Captain of Roots"]);
    press(&mut app, Press::Build(BuildPress::SetTab(DeckTab::Stats)));
    app.update();
    let said = labels(&mut app);
    let makeup = said
        .iter()
        .find(|text| text.ends_with("without commander"))
        .unwrap_or_else(|| panic!("{said:?}"));
    assert!(makeup.contains("68") && makeup.contains("31"), "{makeup}");
    led(&mut app, 1400.0, 900.0, &ONE, &[]);
    press(&mut app, Press::Build(BuildPress::SetTab(DeckTab::Stats)));
    app.update();
    let said = labels(&mut app);
    assert!(!said.iter().any(|text| text.ends_with("without commander")));
}

/// A house deck's preview: the commander's section, then the others, whose
/// headings count without it.
#[test]
fn the_preview_lists_the_commander_in_its_own_section_alone() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    let name = "General Tazri";
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        assert!(state.lobby.browse_house().is_some());
        state
            .lobby
            .apply(LobbyEvent::Library(Reply::House(vec![HouseDeck {
                id: "h1".into(),
                name: "Allies".into(),
                format: "commander".into(),
                version: 1,
                cards: 3,
                copies: 100,
                commanders: vec![name.into()],
                ..Default::default()
            }])));
        let _ = state.lobby.preview_version("h1", 1);
        state.lobby.apply(LobbyEvent::Library(Reply::Version(
            "h1".into(),
            Snapshot {
                version: 1,
                cards: vec![
                    "1 General Tazri (OGW) 19".into(),
                    "31 Llanowar Elves".into(),
                    "68 Forest".into(),
                ],
                sideboard: vec![],
                commanders: vec![name.into()],
            },
        )));
        state.read_book(Chapter::Decks);
        state.decks.tab = super::decks::DecksTab::House;
        state.decks.preview = Some(0);
    }
    app.update();
    app.update();
    let said = labels(&mut app);
    assert!(said.iter().any(|t| t == "99 + 1 commander"), "{said:?}");
    let sections: Vec<&String> = said.iter().filter(|t| t.ends_with(')')).collect();
    assert!(sections.iter().any(|t| t.contains("(31)")), "{sections:?}");
    assert!(!sections.iter().any(|t| t.contains("(32)")), "{sections:?}");
}

/// The history's full lists: the commander over the main deck, not in it.
#[test]
fn the_history_lists_the_commander_beside_the_main_deck() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.update();
    to_decks(&mut app);
    press(&mut app, Press::Decks(DecksPress::Edit(0)));
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.apply(LobbyEvent::DeckLoaded {
            id: "d1".to_string(),
            name: "Allies".to_string(),
            cards: vec!["1 General Tazri".into(), "99 Forest".into()],
            sideboard: Vec::new(),
            commanders: vec!["General Tazri".into()],
            format: "commander".to_string(),
        });
        assert!(state.lobby.browse_history().is_some());
        state.lobby.apply(LobbyEvent::Library(Reply::History(
            "d1".into(),
            History {
                version: 2,
                updated_at: 200,
                past: vec![Revision {
                    version: 1,
                    summary: None,
                    superseded_at: 100,
                    cards: 2,
                    sideboard: 0,
                    delta: None,
                    card_count: None,
                }],
                delta: None,
                card_count: None,
            },
        )));
        for (version, leader) in [(2, "General Tazri"), (1, "Tymna the Weaver")] {
            state.lobby.apply(LobbyEvent::Library(Reply::Version(
                "d1".into(),
                Snapshot {
                    version,
                    cards: vec![format!("1 {leader}"), "99 Forest".into()],
                    sideboard: vec![],
                    commanders: vec![leader.into()],
                },
            )));
        }
        state.decks.show_all = true;
    }
    app.update();
    let said = labels(&mut app);
    assert!(
        said.iter()
            .any(|t| t.starts_with("99 + 1 commander \u{2192} 99 + 1 commander")),
        "{said:?}"
    );
    // One card out and one in, not two of each.
    let rows = app
        .world_mut()
        .query::<&super::history::HistoryChange>()
        .iter(app.world())
        .count();
    assert_eq!(rows, 2, "{said:?}");
    assert!(said.iter().any(|t| t == "99 Forest"), "{said:?}");
    assert!(said.iter().any(|t| t == "1 General Tazri"), "{said:?}");
}

/// On the phone the leaders, the tabs, the cards added last and the button to
/// the numbers stand in the rail: each leader's line is one a finger hits,
/// and the list shows the whole rows there is room for and cuts none.
#[test]
fn the_commanders_fit_the_phones_rail() {
    use crate::buildui::{Env, Layout};
    use crate::shellkit::controls::Kit;
    use crate::shellkit::header::testing::{bounds, layout_app};
    use crate::shellkit::{ShellMetrics, TextSize, Viewport};

    // The lowest phone's canvas, and the usual one with one and with two.
    let phones = [(450.0, 1, true), (480.0, 1, true), (480.0, 2, false)];
    let german = phones.map(|phone| (Lang::De, phone));
    let english = phones.map(|phone| (Lang::En, phone));
    for (lang, (height, led, room)) in english.into_iter().chain(german) {
        let at = format!("{lang:?} {height} {led}");
        let (mut app, fonts) = layout_app();
        let mut state = LobbyState::new();
        state.lobby.set_lang(lang);
        state.build = crate::buildui::BuildUi::opened();
        state.lobby.build_deck();
        let deck = state.lobby.builder_mut();
        let mut pool = leaders();
        pool.push(PoolCard {
            index: 5,
            name: "Old Oak".to_string(),
            english_name: "Old Oak".to_string(),
            ..pool[0].clone()
        });
        deck.set_pool(pool, true);
        for slot in [LEADER, PARTNER, 0, 1, 4] {
            assert!(deck.add(slot, Zone::Main));
        }
        assert!(deck.set_commander(LEADER));
        assert!(led == 1 || deck.add_partner(PARTNER));
        assert_eq!(deck.last_added(), [4, 1, 0]);
        let viewport = Viewport {
            input: crate::shellkit::InputClass::Touch,
            ..Viewport::desktop(1039.0, height)
        };
        let m = ShellMetrics::of(viewport, TextSize::M);
        let prefs = baylee_client_core::prefs::Preferences::default();
        let scrolled = Scrolled::default();
        let env = Env {
            kit: Kit {
                fonts: &fonts,
                m,
                language: lang,
            },
            state: &state,
            prefs: &prefs,
            scrolled: &scrolled,
            layout: Layout::of(m.frame, 844.0),
            save_keys: None,
        };
        assert_eq!(env.layout, Layout::Rail);
        let mut commands = app.world_mut().commands();
        let root = commands
            .spawn(Node {
                width: Val::Px(844.0),
                height: Val::Px(height),
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .id();
        let _retained = crate::buildui::builder(&mut commands, root, &env, None, None);
        app.world_mut().flush();
        app.update();
        app.update();
        let every = |app: &mut App, wanted: Press| -> Vec<Rect> {
            let found: Vec<Entity> = app
                .world_mut()
                .query::<(Entity, &Press)>()
                .iter(app.world())
                .filter(|(_, press)| **press == wanted)
                .map(|(entity, _)| entity)
                .collect();
            found
                .into_iter()
                .map(|entity| bounds(app.world(), entity))
                .collect()
        };
        let find = |app: &mut App, wanted: Press| {
            *every(app, wanted)
                .first()
                .unwrap_or_else(|| panic!("{wanted:?} is not in the rail"))
        };
        let stats = find(&mut app, Press::Build(BuildPress::OpenStatsSheet));
        assert!(stats.max.y <= height, "{at}: {stats:?}");
        for slot in [LEADER, PARTNER].into_iter().take(led) {
            let line = find(&mut app, Press::Build(BuildPress::InspectCommander(slot)));
            assert!(line.height() >= m.hit - 0.5, "{at}: {line:?}");
            assert!(line.max.y <= stats.min.y, "{at}: {line:?}");
        }
        let added: Vec<Rect> = [4, 1, 0]
            .into_iter()
            .flat_map(|slot| every(&mut app, Press::Build(BuildPress::Inspect(slot))))
            .filter(|row| row.min.x >= stats.min.x - 0.5 && row.max.x <= 1039.0)
            .collect();
        assert_eq!(!added.is_empty(), room, "{at}: {added:?} {stats:?}");
        for row in added {
            assert!(row.max.y <= stats.min.y, "{at}: {row:?} {stats:?}");
        }
    }
}
