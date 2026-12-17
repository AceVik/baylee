use super::{Action, ORDER, OpenEditor};
use crate::{
    hud::UiFonts,
    shellkit::{
        controls::{self, Kit, Live, Weight},
        focus::Stop,
    },
    ui_button::{Clicks, testing},
};
use baylee_account::advent::Kind;
use bevy::prelude::*;
use uuid::Uuid;

#[test]
fn switching_slots_retains_previews_including_a_cleared_slot_without_equipping_them() {
    let id = Uuid::now_v7();
    let look = baylee_account::advent::Equipment {
        sleeve: Some([1; 16]),
        playmat: Some([2; 16]),
    };
    let mut page = super::Page {
        origin: Some(super::Origin::Shelf(id)),
        kind: Some(Kind::Sleeve),
        selected: None,
        gallery_index: Some(7),
        deck: Some(super::Deck {
            id,
            name: "Sol".into(),
            look,
        }),
        ..default()
    };
    page.switch(Kind::Playmat);
    assert_eq!(page.selected, look.playmat);
    assert_eq!(page.gallery_index, None);
    page.selected = Some([3; 16]);
    page.switch(Kind::Sleeve);
    assert_eq!(page.selected, None);
    page.switch(Kind::Playmat);
    assert_eq!(page.selected, Some([3; 16]));
    assert_eq!(page.deck.as_ref().unwrap().look, look);
}

fn reward_page() -> super::Page {
    let reward = [2; 16];
    super::Page {
        origin: Some(super::Origin::Reward(reward, Kind::Sleeve)),
        kind: Some(Kind::Sleeve),
        selected: Some(reward),
        decks: (0..8)
            .map(|n| baylee_client_core::lobby::DeckSummary {
                id: Uuid::now_v7().to_string(),
                name: format!("Orion {n}"),
                format: if n == 7 { "commander" } else { "standard" }.into(),
                ..default()
            })
            .collect(),
        ..default()
    }
}

#[test]
fn reward_picker_rejects_stale_clicks_and_restores_filters_after_returning() {
    let mut page = reward_page();
    let standard = Uuid::parse_str(&page.decks[0].id).unwrap();
    let commander = Uuid::parse_str(&page.decks[7].id).unwrap();
    page.navigate(Action::Page(1));
    assert_eq!(page.list_index, 1);
    page.navigate(Action::Page(usize::MAX));
    page.navigate(Action::Deck(standard));
    assert_eq!(page.list_index, 1);
    assert!(page.reading.is_none());
    page.navigate(Action::Sort);
    assert_eq!(page.list_index, 0);
    page.navigate(Action::Format);
    assert_eq!(page.format.as_deref(), Some("commander"));
    page.navigate(Action::Deck(standard));
    assert!(page.reading.is_none());
    page.navigate(Action::Deck(commander));
    assert_eq!(page.reading, Some(commander));
    page.navigate(Action::Deck(standard));
    page.navigate(Action::Format);
    assert_eq!(page.reading, Some(commander));
    page.navigate(Action::Back);
    assert!(page.reading.is_none());
    assert_eq!(page.last_viewed, Some(commander));
    assert_eq!(
        page.picker.sort,
        baylee_client_core::lobby::shelf::Sort::Name
    );
    assert_eq!(page.format.as_deref(), Some("commander"));
    page.navigate(Action::Format);
    assert_eq!(page.format.as_deref(), Some("standard"));
    page.navigate(Action::Page(1));
    page.navigate(Action::Deck(Uuid::parse_str(&page.decks[6].id).unwrap()));
    assert!(page.reading.is_some());
    page.navigate(Action::Back);
    assert_eq!(page.list_index, 1);
    assert_eq!(page.selected, Some([2; 16]));
    page.navigate(Action::Format);
    assert!(page.format.is_none());
}

fn reward_actions(page: &super::Page) -> Vec<Action> {
    use crate::lobby::advent::collection::tests::{collection, kit};
    let mut world = World::new();
    let mut c = world.commands();
    let body = c.spawn(Node::default()).id();
    let foot = c.spawn(Node::default()).id();
    super::draw::contents(
        &mut c,
        body,
        foot,
        kit(&UiFonts::default(), true),
        page,
        &collection(),
    );
    world.flush();
    world.query::<&Action>().iter(&world).copied().collect()
}

#[test]
fn reward_picker_tiles_only_preview_and_applying_is_explicit_and_idempotent() {
    let mut page = reward_page();
    let actions = reward_actions(&page);
    assert!(actions.contains(&Action::Sort));
    assert!(actions.contains(&Action::Format));
    assert!(actions.contains(&Action::Page(1)));
    assert_eq!(
        actions
            .iter()
            .filter(|a| matches!(a, Action::Deck(_)))
            .count(),
        6
    );
    assert!(!actions.contains(&Action::Apply));

    let id = Uuid::parse_str(&page.decks[0].id).unwrap();
    page.navigate(Action::Deck(id));
    page.deck = Some(super::Deck {
        id,
        name: "Orion 0".into(),
        look: default(),
    });
    let actions = reward_actions(&page);
    assert!(actions.contains(&Action::Apply));
    assert!(actions.contains(&Action::Back));
    assert!(!actions.iter().any(|a| matches!(a, Action::Deck(_))));

    page.deck.as_mut().unwrap().look.sleeve = page.selected;
    page.saved = true;
    let actions = reward_actions(&page);
    assert!(actions.contains(&Action::Back));
    assert!(!actions.contains(&Action::Apply));
    page.navigate(Action::Back);
    assert!(page.deck.is_none());
    assert!(!page.saved);
}

#[test]
fn collection_deck_picker_labels_ranked_designs_and_keeps_unknown_items_selectable() {
    use super::{Deck, Origin, Page, draw};
    use crate::lobby::advent::{
        Book,
        collection::tests::{collection, kit, words},
    };
    use bevy::ecs::system::RunSystemOnce;

    let id = Uuid::now_v7();
    for (german, kind) in [(true, Kind::Sleeve), (false, Kind::Playmat)] {
        let mut app = App::new();
        app.insert_resource(collection());
        let selected = if kind == Kind::Sleeve {
            [2; 16]
        } else {
            [3; 16]
        };
        app.world_mut()
            .run_system_once(move |mut cmd: Commands, book: Res<Book>| {
                let fonts = UiFonts::default();
                let page = Page {
                    origin: Some(Origin::Editor(id)),
                    kind: Some(kind),
                    selected: Some(selected),
                    deck: Some(Deck {
                        id,
                        name: "Mistral".into(),
                        look: baylee_account::advent::Equipment::default(),
                    }),
                    ..Page::default()
                };
                let body = cmd.spawn(Node::default()).id();
                let foot = cmd.spawn(Node::default()).id();
                draw::contents(&mut cmd, body, foot, kit(&fonts, german), &page, &book);
            })
            .unwrap();
        let text = words(app.world_mut());
        let (name, source) = if german {
            ("Sol", "Rangbelohnung · Gold II")
        } else {
            ("Luna", "Rank reward · Diamond III")
        };
        assert!(text.iter().any(|s| s == source), "{text:?}");
        assert_eq!(
            text.iter().filter(|s| s.as_str() == name).count(),
            2,
            "tile and preview"
        );
        if kind == Kind::Sleeve {
            assert!(text.iter().any(|s| s == "Nova"));
            assert!(
                app.world_mut()
                    .query::<&Action>()
                    .iter(app.world())
                    .any(|a| *a == Action::Select(Some([4; 16])))
            );
        }
    }
}

#[derive(Resource, Default)]
struct Clicked {
    editor: usize,
    actions: Vec<Action>,
}

#[test]
fn advent_appearance_opener_and_actions_accept_real_pointer_clicks_on_the_focus_target() {
    let mut app = testing::app();
    app.init_resource::<Clicked>().add_systems(
        Update,
        |mut openers: Clicks<OpenEditor>,
         mut actions: Clicks<Action>,
         mut received: ResMut<Clicked>| {
            received.editor += openers.read().len();
            received.actions.extend(actions.read());
        },
    );
    let fonts = UiFonts::default();
    let kit = Kit {
        fonts: &fonts,
        language: baylee_client_core::Lang::En,
        m: crate::lobby::header::kit_metrics(
            1100.,
            740.,
            crate::shellkit::TextSize::default(),
            crate::shellkit::InputClass::default(),
        ),
    };
    let mut commands = app.world_mut().commands();
    // The builder toolbar wraps its artwork with this same hit/focus target.
    let face = commands.spawn(Node::default()).id();
    let opener = controls::hit(
        &mut commands,
        kit,
        face,
        (OpenEditor, Stop::new(crate::buildui::BUILDER, "appearance")),
    );
    let deck = Uuid::now_v7();
    let actions = [
        Action::Deck(deck),
        Action::Slot(Kind::Playmat),
        Action::Select(Some([1; 16])),
        Action::Select(None),
        Action::Apply,
        Action::Retry,
        Action::RetryImage,
        Action::Page(1),
        Action::Close,
    ];
    let buttons = actions.map(|action| {
        controls::button(
            &mut commands,
            kit,
            "",
            Weight::Secondary,
            Live::Yes,
            None,
            (action, Stop::new(ORDER.name, "item")),
        )
    });
    app.world_mut().flush();
    testing::click(&mut app, opener);
    assert_eq!(app.world().resource::<Clicked>().editor, 1);
    for (at, button) in buttons.into_iter().enumerate() {
        testing::click(&mut app, button);
        assert_eq!(app.world().resource::<Clicked>().actions, actions[..=at]);
    }
}
