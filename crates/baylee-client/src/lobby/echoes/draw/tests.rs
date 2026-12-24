use super::*;
use baylee_core::ids::CardIndex;
use baylee_protocol::execution::{Identity, Variant};
use domain::cards::{Card, Catalog, Collection, Stack};

fn opened() -> Ui {
    let catalog = Catalog {
        cards: (0..=8)
            .map(|id| Card {
                card: CardIndex::new(id),
                price: if id == 0 { 0 } else { 2 },
                basic_land: id == 0,
                run: None,
            })
            .collect(),
    };
    let starter = Collection {
        formation: None,
        owned: Vec::new(),
        deck: vec![Stack {
            card: CardIndex::new(0),
            copies: 40,
        }],
    };
    let mut identity = Identity::native(Variant::Tower, "ui-test", "synthetic", 21);
    identity.rules = "tower-4".into();
    let cohort = api::Cohort {
        id: Uuid::now_v7(),
        contract: domain::v2::package::Cohort::for_generation(identity, &catalog, 3).unwrap(),
        catalog,
        starters: vec![starter.clone(), starter.clone(), starter],
        offered: vec![0, 1, 2],
    };
    let raw =
        domain::v2::run::Run::begin_for(&cohort.catalog, cohort.starters[0].clone(), &[7; 32], 3)
            .unwrap();
    let raw = raw
        .command(
            0,
            &Command::Buy {
                offer: raw.shop.offers[3].id,
                delivery: domain::v2::shop::Delivery::Slot(Slot::Active(0)),
            },
            &cohort.catalog,
            &[7; 32],
        )
        .unwrap();
    let run = api::Run::project(Uuid::now_v7(), cohort.id, raw);
    let mut ui = Ui::default();
    let read = ui.model.read(Uuid::now_v7(), Read::Cohorts(None)).unwrap();
    ui.model.receive(
        &read,
        Some(api::Response::Cohorts {
            consent: 1,
            cohorts: vec![cohort],
        }),
        None,
    );
    let read = ui.model.read(Uuid::now_v7(), Read::Run(run.id)).unwrap();
    ui.model
        .receive(&read, Some(api::Response::Run { run: Box::new(run) }), None);
    ui.choices.bind(ui.model.run().unwrap());
    ui
}

fn mounted(ui: &Ui) -> World {
    let mut world = World::new();
    let fonts = UiFonts::default();
    let kit = Kit {
        fonts: &fonts,
        language: baylee_client_core::Lang::En,
        m: crate::shellkit::ShellMetrics::of(
            crate::shellkit::Viewport::desktop(1280.0, 720.0),
            crate::shellkit::TextSize::default(),
        ),
    };
    let mut commands = world.commands();
    let root = commands.spawn(Node::default()).id();
    shop::draw(
        &mut commands,
        root,
        kit,
        ui,
        ui.model.run().unwrap(),
        ui.model.publication().unwrap(),
        &Scrolled::default(),
    );
    world.flush();
    world
}

#[test]
fn market_has_one_action_per_offer_destination_and_owned_instance() {
    let mut ui = opened();
    assert!(super::super::choices::act(&mut ui, Action::Offer(5)).is_none());
    let mut world = mounted(&ui);
    let actions: Vec<_> = world
        .query::<&Press>()
        .iter(&world)
        .filter_map(|press| {
            if let Press::Echoes(action) = press {
                Some(*action)
            } else {
                None
            }
        })
        .collect();
    for offer in 1..=8 {
        assert_eq!(
            actions
                .iter()
                .filter(|action| **action == Action::Offer(offer))
                .count(),
            1
        );
    }
    for slot in (0..3).map(Slot::Active).chain((0..6).map(Slot::Reserve)) {
        assert_eq!(
            actions
                .iter()
                .filter(|action| **action == Action::Place(slot))
                .count(),
            1
        );
    }
    assert_eq!(
        actions
            .iter()
            .filter(|action| **action == Action::Select(1))
            .count(),
        1
    );
}

#[test]
fn sold_offers_and_confirming_market_cannot_look_like_live_purchases() {
    let mut ui = opened();
    let mut world = mounted(&ui);
    let disabled = world
        .query::<(&Press, Option<&controls::Disabled>)>()
        .iter(&world)
        .find(|(press, _)| **press == Press::Echoes(Action::Offer(4)))
        .unwrap()
        .1;
    assert!(
        disabled.is_some(),
        "the purchased offer keeps its disabled placeholder"
    );
    assert!(super::super::choices::act(&mut ui, Action::Offer(5)).is_none());
    ui.confirmation = Some(Confirmation::Withdrawal);
    let mut world = mounted(&ui);
    for (press, disabled) in world
        .query::<(&Press, Option<&controls::Disabled>)>()
        .iter(&world)
    {
        if matches!(
            press,
            Press::Echoes(Action::Offer(_) | Action::Select(_) | Action::Place(_))
        ) {
            assert!(
                disabled.is_some(),
                "market hit targets honor the confirmation fence"
            );
        }
    }
}

#[test]
fn inspecting_stock_then_inventory_changes_only_the_single_inspector() {
    let mut ui = opened();
    let before = ui.model.run().unwrap().clone();
    assert!(super::super::choices::act(&mut ui, Action::Offer(5)).is_none());
    assert_eq!(ui.choices.offer, Some(5));
    assert_eq!(ui.choices.item, None);
    assert!(super::super::choices::act(&mut ui, Action::Select(1)).is_none());
    assert_eq!(ui.choices.offer, None);
    assert_eq!(ui.choices.item, Some(1));
    assert!(super::super::choices::act(&mut ui, Action::Offer(6)).is_none());
    assert_eq!(ui.choices.offer, Some(6));
    assert_eq!(ui.choices.item, None);
    assert_eq!(ui.model.run(), Some(&before));
    assert!(!ui.model.busy());
    assert!(ui.confirmation.is_none());
}

/// Regression test for Tower-Run Hover Previews:
/// Starter deck Commander cards, Starter deck detail entries, and Tower Deck
/// view entries must reuse the lobby's animated `HoverCard` -> `Hovered`
/// preview pipeline even when `library().page == Some(Page::House)` was left
/// open from visiting Vorlagen / Play deck picker / empty personal deck list.
#[test]
#[allow(clippy::too_many_lines)]
fn tower_hover_previews_work_for_starter_commander_and_deck_entries_even_after_house_tab() {
    use crate::lobby::{HoverCard, Hub, LobbyState, preview::Hovered};
    use baylee_core::color::ColorSet;
    use bevy::picking::events::PointerOver;
    use domain::cards::{Formation, RunCard};

    let mut app = crate::lobby::tests::headless();
    crate::lobby::tests::sized(&mut app, 1400.0);

    let leader = baylee_cards::decks::by_name("General Tazri").expect("General Tazri");
    let plains = baylee_cards::decks::by_name("Plains").expect("Plains");
    let island = baylee_cards::decks::by_name("Island").expect("Island");
    let swamp = baylee_cards::decks::by_name("Swamp").expect("Swamp");
    let mountain = baylee_cards::decks::by_name("Mountain").expect("Mountain");
    let forest = baylee_cards::decks::by_name("Forest").expect("Forest");
    let sol_ring = baylee_cards::decks::by_name("Sol Ring").expect("Sol Ring");
    let alt_leaders = [
        baylee_cards::decks::by_name("Isamaru, Hound of Konda").expect("Isamaru"),
        baylee_cards::decks::by_name("Talrand, Sky Summoner").expect("Talrand"),
        baylee_cards::decks::by_name("Judith, the Scourge Diva").expect("Judith"),
        baylee_cards::decks::by_name("Alela, Artful Provocateur").expect("Alela"),
    ];

    let mut catalog_cards = vec![
        (plains, baylee_core::color::Color::White),
        (island, baylee_core::color::Color::Blue),
        (swamp, baylee_core::color::Color::Black),
        (mountain, baylee_core::color::Color::Red),
        (forest, baylee_core::color::Color::Green),
    ]
    .into_iter()
    .map(|(card, color)| Card {
        card,
        price: 0,
        basic_land: true,
        run: Some(RunCard {
            presentation: None,
            identity: ColorSet::of(color),
            commander: false,
        }),
    })
    .collect::<Vec<_>>();
    for cmd in std::iter::once(leader).chain(alt_leaders) {
        catalog_cards.push(Card {
            card: cmd,
            price: 4,
            basic_land: false,
            run: Some(RunCard {
                presentation: None,
                identity: ColorSet::ALL,
                commander: true,
            }),
        });
    }
    catalog_cards.push(Card {
        card: sol_ring,
        price: 4,
        basic_land: false,
        run: Some(RunCard {
            presentation: None,
            identity: ColorSet::default(),
            commander: false,
        }),
    });
    let catalog = Catalog {
        cards: catalog_cards,
    };
    let starters: Vec<Collection> = std::iter::once(leader)
        .chain(alt_leaders)
        .map(|cmd| Collection {
            formation: Some(Formation {
                commander: cmd,
                sideboard: Vec::new(),
            }),
            owned: vec![
                Stack {
                    card: cmd,
                    copies: 1,
                },
                Stack {
                    card: sol_ring,
                    copies: 1,
                },
            ],
            deck: vec![
                Stack {
                    card: plains,
                    copies: 38,
                },
                Stack {
                    card: sol_ring,
                    copies: 1,
                },
            ],
        })
        .collect();
    let mut identity = Identity::native(Variant::Tower, "ui-hover-test", "synthetic", 22);
    identity.rules = "tower-5".into();
    let cohort_id = uuid::Uuid::now_v7();
    let cohort = api::Cohort {
        id: cohort_id,
        contract: domain::v2::package::Cohort::for_generation(
            identity,
            &catalog,
            domain::v2::generation::RUN,
        )
        .unwrap(),
        catalog,
        starters,
        offered: vec![0, 1, 2, 3, 4],
    };

    // Simulate a signed-in user who also triggered `browse_house()` earlier
    // (leaving `library().page == Some(Page::House)`), then entered Tower.
    {
        let (handle, _jobs) = crate::lobby::central::Handle::queued_for_test();
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        crate::lobby::central::restored_for_test(&mut state, Vec::new());
        state.central.as_mut().unwrap().handle = Some(handle.clone());
        state.echoes.session = Some(handle);
    }
    crate::lobby::tests::stocked(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let _ = state.lobby.browse_house();
        assert_eq!(
            state.lobby.library().page,
            Some(baylee_client_core::lobby::library::Page::House)
        );
        state.hub = Hub::Challenges;
        state.echoes.opened = true;
        state.echoes.loaded = true;
        let read = state
            .echoes
            .model
            .read(uuid::Uuid::now_v7(), Read::Cohorts(None))
            .unwrap();
        state.echoes.model.receive(
            &read,
            Some(api::Response::Cohorts {
                consent: 1,
                cohorts: vec![cohort.clone()],
            }),
            None,
        );
    }
    app.update();

    let send_over = |app: &mut App, entity: Entity| {
        app.world_mut()
            .resource_mut::<Messages<PointerOver>>()
            .write(crate::lobby::tests::aimed(
                entity,
                crate::test_pointer::Over {
                    hit: bevy::picking::backend::HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
                },
            ));
        app.update();
    };

    // 1. Starter deck Commander card on hover.
    let commander_entity = {
        let world = app.world_mut();
        let mut q = world.query::<(Entity, &HoverCard, &Pickable)>();
        q.iter(world)
            .find(|(_, hover, pick)| {
                hover.index == Some(leader.get()) && **pick != Pickable::IGNORE
            })
            .map(|(entity, _, _)| entity)
            .expect("starter deck commander card must carry a pickable HoverCard")
    };
    send_over(&mut app, commander_entity);
    assert_eq!(
        app.world()
            .resource::<Hovered>()
            .card()
            .and_then(|c| c.index),
        Some(leader.get()),
        "hovering Starter Commander card must activate lobby hover preview even when Page::House is set"
    );

    // 2. Starter deck detail view (`starter::inspect`) card entries on hover.
    app.world_mut()
        .resource_mut::<LobbyState>()
        .echoes
        .starter_preview = Some((cohort_id, 0));
    app.update();
    let sol_ring_entry = {
        let world = app.world_mut();
        let mut q = world.query::<(Entity, &HoverCard, &Pickable)>();
        q.iter(world)
            .find(|(_, hover, pick)| {
                hover.index == Some(sol_ring.get()) && **pick != Pickable::IGNORE
            })
            .map(|(entity, _, _)| entity)
            .expect("starter deck detail view must carry pickable HoverCard for Sol Ring")
    };
    send_over(&mut app, sol_ring_entry);
    assert_eq!(
        app.world()
            .resource::<Hovered>()
            .card()
            .and_then(|c| c.index),
        Some(sol_ring.get()),
        "hovering a card entry in Starter deck detail view must activate lobby hover preview"
    );

    // 3. Legacy Tower Deck page (`echoes/draw/deck.rs`) card entries on hover.
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.echoes.starter_preview = None;
        let legacy_catalog = Catalog {
            cards: vec![
                Card {
                    card: plains,
                    price: 0,
                    basic_land: true,
                    run: None,
                },
                Card {
                    card: sol_ring,
                    price: 2,
                    basic_land: false,
                    run: None,
                },
            ],
        };
        let legacy_starter = Collection {
            formation: None,
            owned: vec![Stack {
                card: sol_ring,
                copies: 1,
            }],
            deck: vec![
                Stack {
                    card: plains,
                    copies: 39,
                },
                Stack {
                    card: sol_ring,
                    copies: 1,
                },
            ],
        };
        let mut legacy_id = Identity::native(Variant::Tower, "ui-deck-test", "synthetic", 21);
        legacy_id.rules = "tower-4".into();
        let legacy_cohort_id = uuid::Uuid::now_v7();
        let legacy_cohort = api::Cohort {
            id: legacy_cohort_id,
            contract: domain::v2::package::Cohort::for_generation(legacy_id, &legacy_catalog, 3)
                .unwrap(),
            catalog: legacy_catalog,
            starters: vec![
                legacy_starter.clone(),
                legacy_starter.clone(),
                legacy_starter,
            ],
            offered: vec![0, 1, 2],
        };
        let raw = domain::v2::run::Run::begin_for(
            &legacy_cohort.catalog,
            legacy_cohort.starters[0].clone(),
            &[9; 32],
            3,
        )
        .unwrap();
        let run = api::Run::project(uuid::Uuid::now_v7(), legacy_cohort_id, raw);
        let read_c = state
            .echoes
            .model
            .read(uuid::Uuid::now_v7(), Read::Cohorts(None))
            .unwrap();
        state.echoes.model.receive(
            &read_c,
            Some(api::Response::Cohorts {
                consent: 1,
                cohorts: vec![legacy_cohort],
            }),
            None,
        );
        let read_r = state
            .echoes
            .model
            .read(uuid::Uuid::now_v7(), Read::Run(run.id))
            .unwrap();
        state.echoes.model.receive(
            &read_r,
            Some(api::Response::Run { run: Box::new(run) }),
            None,
        );
        let active_run = state.echoes.model.run().unwrap().clone();
        state.echoes.choices.bind(&active_run);
        state.echoes.page = crate::lobby::echoes::Page::Deck;
    }
    app.update();
    let deck_row = {
        let world = app.world_mut();
        let mut q = world.query::<(Entity, &HoverCard, &Pickable)>();
        q.iter(world)
            .find(|(_, hover, pick)| {
                hover.index == Some(sol_ring.get()) && **pick != Pickable::IGNORE
            })
            .map(|(entity, _, _)| entity)
            .expect("Tower Deck detail view must carry pickable HoverCard for Sol Ring")
    };
    send_over(&mut app, deck_row);
    assert_eq!(
        app.world()
            .resource::<Hovered>()
            .card()
            .and_then(|c| c.index),
        Some(sol_ring.get()),
        "hovering a card entry in Tower Deck detail view must activate lobby hover preview"
    );

    // 4. Verify House templates tab without an open preview sheet still suppresses hovers.
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.echoes.opened = false;
        state.read_book(Chapter::Decks);
        state.decks.tab = crate::lobby::decks::DecksTab::House;
        state.decks.preview = None;
    }
    app.update();
    assert!(
        app.world().resource::<Hovered>().card().is_none(),
        "House tab without preview sheet must still suppress background hovers"
    );
}
