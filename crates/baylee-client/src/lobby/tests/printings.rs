//! Which piece of cardboard a row names, and what that makes it show. The picker is a dialog laid over the whole builder, so every control it draws has to be reachable — a carousel with no way to move it is a dialog a player is stuck in — and the pool row that opens it is the only door to the feature at all. The preview is the other half and is decided without an app: a deck row shows the printing it was given and falls back to the card's own id when the choice narrowed only by set, a pool row shows plainly because no finish has been chosen there, and the nil id previews nothing rather than fetching a certain 404.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;

/// The picker is a dialog over the whole builder, and every control it
/// offers has to be reachable — a carousel with no way to move it, or a
/// finish with no way to choose it, is a dialog a player is stuck in.
#[test]
fn the_printing_picker_offers_every_control_it_needs() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.build_deck();
        let asked = state.lobby.builder_mut().open_picker(0, Zone::Main);
        assert_eq!(asked, Some(LobbyRequest::LoadPrintings { card: 1 }));
        state.lobby.apply(LobbyEvent::Printings {
            card: 1,
            printings: serde_json::from_value(serde_json::json!([
                {
                    "scryfall_id": "11111111-2222-3333-4444-555555555555",
                    "oracle_id": "o", "lang": "en", "set": "m19",
                    "set_name": "Core Set 2019", "collector_number": "314",
                    "finishes": ["nonfoil", "foil"], "name": "Llanowar Elves"
                },
                {
                    "scryfall_id": "66666666-7777-8888-9999-aaaaaaaaaaaa",
                    "oracle_id": "o", "lang": "de", "set": "dom",
                    "set_name": "Dominaria", "collector_number": "168",
                    "finishes": ["nonfoil"], "name": "Elfen von Llanowar"
                }
            ]))
            .expect("printings decode"),
            from_catalog: true,
        });
    }
    app.update();
    let found = presses(&mut app);
    for wanted in [
        Press::Build(BuildPress::PickerStep(-1)),
        Press::Build(BuildPress::PickerStep(1)),
        Press::Build(BuildPress::PickerGo(1)),
        Press::Build(BuildPress::PickerLang(Some(0))),
        Press::Build(BuildPress::PickerLang(Some(1))),
        Press::Build(BuildPress::PickerFinish(Finish::Foil)),
        Press::Build(BuildPress::PickerForceFinish),
        Press::Build(BuildPress::FocusBuild(BuildField::PickerSet)),
        // The card window's primary through a picture door on a pool card:
        // Add to deck, the chosen print riding along (windows-b6 §A.3).
        Press::Build(BuildPress::WindowAdd(Zone::Main)),
        Press::Build(BuildPress::WindowStep(Zone::Main, true)),
        Press::Build(BuildPress::PickerClose),
    ] {
        assert!(found.contains(&wanted), "{wanted:?} missing from {found:?}");
    }
    assert!(!found.contains(&Press::Build(BuildPress::PickerSet(Some(1)))));
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .builder_mut()
        .focus_on(BuildField::PickerSet);
    app.update();
    assert!(presses(&mut app).contains(&Press::Build(BuildPress::PickerSet(Some(1)))));
}

/// Empty space in the card window's printing strip must not carry an add
/// `Press`, while Enter on the strip's focus stop still activates its primary
/// action and thumbnails still select their printing.
#[test]
fn printing_strip_keeps_enter_primary_without_click_to_add() {
    use crate::buildui::cardwindow::CARD;
    use crate::shellkit::focus::Stop;

    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.build_deck();
        state.lobby.builder_mut().open_picker(0, Zone::Main);
        state.lobby.apply(LobbyEvent::Printings {
            card: 1,
            printings: serde_json::from_value(serde_json::json!([
                {
                    "scryfall_id": "11111111-2222-3333-4444-555555555555",
                    "oracle_id": "o", "lang": "en", "set": "m19",
                    "set_name": "Core Set 2019", "collector_number": "314",
                    "finishes": ["nonfoil"], "name": "Llanowar Elves"
                },
                {
                    "scryfall_id": "66666666-7777-8888-9999-aaaaaaaaaaaa",
                    "oracle_id": "o", "lang": "en", "set": "dom",
                    "set_name": "Dominaria", "collector_number": "168",
                    "finishes": ["nonfoil"], "name": "Llanowar Elves"
                }
            ]))
            .expect("printings decode"),
            from_catalog: true,
        });
    }
    app.update();

    let strip = {
        let world = app.world_mut();
        world
            .query::<(Entity, &Stop)>()
            .iter(world)
            .find(|(_, s)| s.table == CARD && s.id == "printings")
            .map(|(e, _)| e)
            .expect("the printings strip stop")
    };
    assert!(
        app.world().get::<Press>(strip).is_none(),
        "empty space in the strip container must not carry a clickable Press"
    );
    assert_eq!(
        app.world().get::<Primary>(strip).copied(),
        Some(Primary(Press::Build(BuildPress::WindowAdd(Zone::Main)))),
        "Enter on the strip still runs the window's primary action"
    );
    let children: Vec<Entity> = app
        .world()
        .get::<Children>(strip)
        .expect("thumbnail children")
        .iter()
        .collect();
    assert_eq!(children.len(), 2);
    assert_eq!(
        app.world().get::<Press>(children[0]).copied(),
        Some(Press::Build(BuildPress::PickerGo(0)))
    );
    assert_eq!(
        app.world().get::<Press>(children[1]).copied(),
        Some(Press::Build(BuildPress::PickerGo(1)))
    );
}

/// The card window's Set dropdown must be mounted outside the scroll-clipped
/// body and above the modal footer so clicking a matched set never hits Close.
#[test]
fn set_dropdown_stands_outside_clipped_body_and_above_footer() {
    use crate::buildui::print_picker::PickerSetPopup;

    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.build_deck();
        state.lobby.builder_mut().open_picker(0, Zone::Main);
        state.lobby.apply(LobbyEvent::Printings {
            card: 1,
            printings: serde_json::from_value(serde_json::json!([
                {
                    "scryfall_id": "11111111-2222-3333-4444-555555555555",
                    "oracle_id": "o", "lang": "en", "set": "m19",
                    "set_name": "Core Set 2019", "collector_number": "314",
                    "finishes": ["nonfoil"], "name": "Llanowar Elves"
                },
                {
                    "scryfall_id": "66666666-7777-8888-9999-aaaaaaaaaaaa",
                    "oracle_id": "o", "lang": "en", "set": "m10",
                    "set_name": "Magic 2010", "collector_number": "168",
                    "finishes": ["nonfoil"], "name": "Llanowar Elves"
                }
            ]))
            .expect("printings decode"),
            from_catalog: true,
        });
        state.lobby.builder_mut().focus_on(BuildField::PickerSet);
    }
    app.update();

    let (popup, z) = {
        let world = app.world_mut();
        world
            .query_filtered::<(Entity, &GlobalZIndex), With<PickerSetPopup>>()
            .iter(world)
            .next()
            .map(|(e, z)| (e, z.0))
            .expect("the open set popup")
    };
    assert!(
        z > crate::shellkit::tokens::z::SHEET,
        "set popup must sit above the modal sheet and its footer: {z}"
    );
    let parent = app
        .world()
        .get::<ChildOf>(popup)
        .map(ChildOf::parent)
        .expect("set popup has a parent");
    assert!(
        app.world()
            .get::<crate::shellkit::surfaces::ModalScrim>(parent)
            .is_some(),
        "set popup must mount directly on the full-window ModalScrim, outside the clipped sheet and footer"
    );
    let mut cur = Some(parent);
    while let Some(ancestor) = cur {
        if app.world().get::<LobbyRoot>(ancestor).is_some() {
            break;
        }
        if let Some(node) = app.world().get::<Node>(ancestor) {
            assert_eq!(
                node.overflow.x,
                OverflowAxis::Visible,
                "no modal or overlay ancestor may clip the set popup horizontally"
            );
            assert_eq!(
                node.overflow.y,
                OverflowAxis::Visible,
                "no modal or overlay ancestor may clip the set popup vertically"
            );
        }
        cur = app.world().get::<ChildOf>(ancestor).map(ChildOf::parent);
    }
}

/// The row the pool draws is the one that opens the picker; without it
/// the whole feature is unreachable from the builder.
#[test]
fn a_pool_row_offers_a_way_to_choose_its_printing() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.build_deck();
    }
    app.update();
    let found = presses(&mut app);
    assert!(
        found.contains(&Press::Build(BuildPress::PickPrint(0))),
        "{found:?}"
    );
}

#[test]
fn touch_reads_pool_and_deck_pictures_without_changing_copies_or_prints() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.insert_resource(crate::shellkit::InputClass::Touch);
    let original = {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.build_deck();
        assert!(state.lobby.builder_mut().add(0, Zone::Main));
        state.lobby.builder().entries(Zone::Main).to_vec()
    };
    app.update();
    let controls = presses(&mut app);
    // Slot 0 is now hidden by the default "not in deck" pool filter.
    for action in [BuildPress::Inspect(1), BuildPress::InspectRow(0)] {
        assert!(
            controls
                .iter()
                .filter(|p| **p == Press::Build(action))
                .count()
                >= 2,
            "both the name and the picture should inspect {action:?} in {controls:?}"
        );
        press(&mut app, Press::Build(action));
        press(&mut app, Press::Build(BuildPress::PickerClose));
        let state = app.world().resource::<LobbyState>();
        assert!(state.lobby.builder().picker().is_none());
        assert_eq!(state.lobby.builder().entries(Zone::Main), original);
    }
}

/// A deck row previews the printing it names, not the one the registry
/// happens to point at — that is the whole point of having chosen one.
#[test]
fn a_deck_row_previews_the_printing_it_names() {
    use baylee_client_core::deckbuilder::PoolCard;
    let card = PoolCard {
        scryfall_id: "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee".to_string(),
        ..PoolCard::default()
    };
    let chosen = baylee_core::deckrow::PrintChoice {
        scryfall_id: Some("11111111-2222-3333-4444-555555555555".to_string()),
        lang: Some("de".to_string()),
        finish: Some(Finish::Foil),
        ..baylee_core::deckrow::PrintChoice::default()
    };
    let hover = hover_of_entry(&card, &chosen);
    let url = hover.url.expect("a real id has art");
    assert!(
        url.contains("11111111-2222-3333-4444-555555555555"),
        "{url}"
    );
    assert_eq!(hover.finish, FinishTreatment::Foil);

    // A row that only narrowed by set has no id of its own and falls
    // back to the card's, rather than previewing nothing at all.
    let vague = baylee_core::deckrow::PrintChoice {
        set: Some("M11".to_string()),
        ..baylee_core::deckrow::PrintChoice::default()
    };
    let fallback = hover_of_entry(&card, &vague).url.expect("falls back");
    assert!(
        fallback.contains("aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee"),
        "{fallback}"
    );
}

/// The pool's own rows preview plainly: a player has not chosen a finish
/// there, and showing one would be inventing a choice.
#[test]
fn a_pool_row_previews_plainly() {
    use baylee_client_core::deckbuilder::PoolCard;
    let card = PoolCard {
        scryfall_id: "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee".to_string(),
        ..PoolCard::default()
    };
    assert_eq!(hover_of_card(&card).finish, FinishTreatment::Plain);
    assert!(hover_of_card(&card).url.is_some());
}

/// A card with no usable printing must preview nothing rather than fetch
/// a guaranteed 404 — the nil id is what a preset carries.
#[test]
fn a_card_with_no_printing_previews_nothing() {
    use baylee_client_core::deckbuilder::PoolCard;
    let card = PoolCard {
        scryfall_id: "00000000-0000-0000-0000-000000000000".to_string(),
        ..PoolCard::default()
    };
    assert!(hover_of_card(&card).url.is_none());
}

/// Draw seven on the Stats tab must render each drawn card with the printing
/// chosen for it in the deck rather than the pool card's default printing.
#[test]
fn draw_seven_uses_the_chosen_printing_from_the_deck() {
    use crate::buildui::DeckTab;
    use crate::buildui::sample_hand::SampleHand;

    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    let chosen = baylee_core::deckrow::PrintChoice {
        scryfall_id: Some("11111111-2222-3333-4444-555555555555".to_string()),
        finish: Some(Finish::Foil),
        ..baylee_core::deckrow::PrintChoice::default()
    };
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.build_deck();
        assert!(state.lobby.builder_mut().add_print(0, Zone::Main, chosen));
        state.build.tab = DeckTab::Stats;
    }
    app.update();
    press(&mut app, Press::Build(BuildPress::DrawSeven));
    let hand = {
        let world = app.world_mut();
        world
            .query_filtered::<Entity, With<SampleHand>>()
            .iter(world)
            .next()
            .expect("the sample hand row")
    };
    let children: Vec<Entity> = app
        .world()
        .get::<Children>(hand)
        .expect("drawn thumbnails")
        .iter()
        .collect();
    assert_eq!(children.len(), 1);
    let hover = app
        .world()
        .get::<HoverCard>(children[0])
        .expect("thumbnail hover");
    assert!(
        hover
            .url
            .as_deref()
            .is_some_and(|u| u.contains("11111111-2222-3333-4444-555555555555")),
        "expected chosen printing url, got {:?}",
        hover.url
    );
    assert_eq!(hover.finish, FinishTreatment::Foil);
}

fn sample_printings() -> Vec<baylee_client_core::deckbuilder::Printing> {
    serde_json::from_value(serde_json::json!([
        {
            "scryfall_id": "11111111-2222-3333-4444-555555555555",
            "oracle_id": "00000000-0000-4000-8000-000000000001",
            "lang": "en",
            "set": "m19",
            "set_name": "Core Set 2019",
            "collector_number": "314",
            "finishes": ["nonfoil", "foil"],
            "name": "Llanowar Elves"
        },
        {
            "scryfall_id": "66666666-7777-8888-9999-aaaaaaaaaaaa",
            "oracle_id": "00000000-0000-4000-8000-000000000001",
            "lang": "en",
            "set": "dom",
            "set_name": "Dominaria",
            "collector_number": "168",
            "finishes": ["nonfoil", "foil"],
            "name": "Llanowar Elves"
        }
    ]))
    .expect("printings decode")
}

/// Finds the header `×` close button, footer `Close`/`Schließen` button, and
/// backdrop `ModalScrim` of an open card window so tests exercise each control
/// individually rather than accidentally hitting the scrim.
fn card_window_close_targets(app: &mut App) -> (Entity, Entity, Entity, Entity) {
    use crate::buildui::cardwindow::CARD;
    use crate::shellkit::focus::Stop;
    use crate::shellkit::surfaces::ModalScrim;

    let world = app.world_mut();
    let mut scrim = None;
    let mut surface = None;
    let mut header_x = None;
    let mut footer_close = None;

    let mut q = world.query::<(Entity, &Press, Option<&ModalScrim>, Option<&Stop>)>();
    for (entity, press, is_scrim, stop) in q.iter(world) {
        if *press == Press::Shared(SharedPress::PickerNothing) {
            surface = Some(entity);
        }
        if *press == Press::Build(BuildPress::PickerClose) {
            if is_scrim.is_some() {
                scrim = Some(entity);
            } else if stop.is_some_and(|s| s.table == CARD && s.id == "close") {
                footer_close = Some(entity);
            } else {
                header_x = Some(entity);
            }
        }
    }
    (
        header_x.expect("card window header X close button"),
        footer_close.expect("card window footer Close/Schließen button"),
        scrim.expect("card window ModalScrim backdrop"),
        surface.expect("card window dialog surface"),
    )
}

fn press_escape(app: &mut App) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Escape);
    app.world_mut()
        .resource_mut::<Messages<KeyboardInput>>()
        .write(pressed(KeyCode::Escape, Key::Escape));
    app.update();
    {
        let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        input.clear_just_pressed(KeyCode::Escape);
        input.release(KeyCode::Escape);
    }
    app.update();
}

/// Every print/foil interaction and every close path (`X`, `Schließen`,
/// backdrop click, `Esc`, and `Set`-dropdown-first `Esc`) must work cleanly in
/// the regular Deck Builder, while clicking inside the dialog surface keeps it
/// open.
#[test]
#[allow(clippy::too_many_lines)]
fn regular_builder_print_dialog_interactions_and_every_close_path_work() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.build_deck();
        assert!(state.lobby.builder_mut().add(0, Zone::Main));
    }
    app.update();

    // Open on deck row picture -> pick second print -> toggle Foil -> Apply.
    press(&mut app, Press::Build(BuildPress::PickRowPrint(0)));
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .apply(LobbyEvent::Printings {
            card: 1,
            printings: sample_printings(),
            from_catalog: true,
        });
    app.update();
    assert!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .builder()
            .picker()
            .is_some()
    );
    press(&mut app, Press::Build(BuildPress::PickerStep(1)));
    press(
        &mut app,
        Press::Build(BuildPress::PickerFinish(Finish::Foil)),
    );
    {
        let state = app.world().resource::<LobbyState>();
        let picker = state.lobby.builder().picker().expect("picker open");
        assert_eq!(picker.at(), 1);
        assert_eq!(picker.finish(), Finish::Foil);
    }
    press(&mut app, Press::Build(BuildPress::PickerConfirm));
    {
        let state = app.world().resource::<LobbyState>();
        assert!(
            state.lobby.builder().picker().is_none(),
            "Apply closes the dialog"
        );
        let entry = &state.lobby.builder().entries(Zone::Main)[0];
        assert_eq!(
            entry.print.scryfall_id.as_deref(),
            Some("66666666-7777-8888-9999-aaaaaaaaaaaa")
        );
        assert_eq!(entry.print.finish, Some(Finish::Foil));
    }

    // Reopen and verify clicking the surface does NOT close, then close via X.
    press(&mut app, Press::Build(BuildPress::PickRowPrint(0)));
    let (header_x, _footer_close, _scrim, surface) = card_window_close_targets(&mut app);
    tap(&mut app, surface);
    app.update();
    assert!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .builder()
            .picker()
            .is_some(),
        "clicking inside dialog surface must not close it"
    );
    tap(&mut app, header_x);
    app.update();
    assert!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .builder()
            .picker()
            .is_none(),
        "header X must close regular builder print dialog"
    );

    // Reopen and close via footer Close / Schließen button.
    press(&mut app, Press::Build(BuildPress::PickRowPrint(0)));
    let (_header_x, footer_close, _scrim, _surface) = card_window_close_targets(&mut app);
    tap(&mut app, footer_close);
    app.update();
    assert!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .builder()
            .picker()
            .is_none(),
        "footer Close/Schließen must close regular builder print dialog"
    );

    // Reopen and close via backdrop scrim click.
    press(&mut app, Press::Build(BuildPress::PickRowPrint(0)));
    let (_header_x, _footer_close, scrim, _surface) = card_window_close_targets(&mut app);
    tap(&mut app, scrim);
    app.update();
    assert!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .builder()
            .picker()
            .is_none(),
        "backdrop click must close regular builder print dialog"
    );

    // Reopen, open Set dropdown: first Esc closes Set dropdown, second Esc closes dialog.
    press(&mut app, Press::Build(BuildPress::PickRowPrint(0)));
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .builder_mut()
        .focus_on(BuildField::PickerSet);
    app.update();
    assert!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .builder()
            .picker()
            .is_some_and(baylee_client_core::deckbuilder::Picker::set_open)
    );
    press_escape(&mut app);
    {
        let state = app.world().resource::<LobbyState>();
        let picker = state
            .lobby
            .builder()
            .picker()
            .expect("first Esc closes only Set dropdown");
        assert!(!picker.set_open());
    }
    press_escape(&mut app);
    assert!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .builder()
            .picker()
            .is_none(),
        "second Esc must close regular builder print dialog"
    );
}

/// Regression test for the Tower Deck Editor "No Way Out" bug:
/// `Lobby::room_close_print` previously closed `self.builder` instead of
/// `self.scoped_builder`, making `X`, `Schließen`, backdrop click, and `Esc`
/// all dead inside the Tower Deck Editor.
#[test]
#[allow(clippy::too_many_lines)]
fn tower_deck_editor_card_dialog_closes_via_x_schliessen_backdrop_and_escape() {
    use baylee_client_core::deckbuilder::limited::{Commander, Holding};
    use std::collections::BTreeMap;

    let mut app = headless();
    sized(&mut app, 1400.0);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let mut editor = baylee_client_core::deckbuilder::DeckBuilder::new();
        editor.set_pool(pool_cards(), false);
        let stock = BTreeMap::from([(
            1_u32,
            Holding {
                copies: 1,
                print: baylee_core::deckrow::PrintChoice::default(),
            },
        )]);
        editor.limit_to(Commander {
            total: 40,
            side: 5,
            stock,
        });
        state.lobby.open_scoped_builder(editor);
    }
    app.update();

    // 1. Header X closes the dialog in Tower Deck Editor.
    press(&mut app, Press::Build(BuildPress::Inspect(0)));
    assert!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .builder()
            .picker()
            .is_some()
    );
    let (header_x, _footer_close, _scrim, surface) = card_window_close_targets(&mut app);
    tap(&mut app, surface);
    app.update();
    assert!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .builder()
            .picker()
            .is_some(),
        "surface tap stays inside Tower card dialog"
    );
    tap(&mut app, header_x);
    app.update();
    assert!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .builder()
            .picker()
            .is_none(),
        "header X must close Tower Deck Editor card dialog"
    );

    // 2. Footer Schließen closes the dialog in Tower Deck Editor.
    press(&mut app, Press::Build(BuildPress::PickPrint(0)));
    let (_header_x, footer_close, _scrim, _surface) = card_window_close_targets(&mut app);
    tap(&mut app, footer_close);
    app.update();
    assert!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .builder()
            .picker()
            .is_none(),
        "footer Schließen must close Tower Deck Editor card dialog"
    );

    // 3. Backdrop scrim click closes the dialog in Tower Deck Editor.
    press(&mut app, Press::Build(BuildPress::Inspect(0)));
    let (_header_x, _footer_close, scrim, _surface) = card_window_close_targets(&mut app);
    tap(&mut app, scrim);
    app.update();
    assert!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .builder()
            .picker()
            .is_none(),
        "backdrop click must close Tower Deck Editor card dialog"
    );

    // 4. Esc closes confirm_sell first if open over card dialog, then closes card dialog.
    press(&mut app, Press::Build(BuildPress::Inspect(0)));
    app.world_mut()
        .resource_mut::<LobbyState>()
        .build
        .confirm_sell = Some(0);
    app.update();
    press_escape(&mut app);
    {
        let state = app.world().resource::<LobbyState>();
        assert!(
            state.build.confirm_sell.is_none(),
            "first Esc closes sell confirmation"
        );
        assert!(
            state.lobby.builder().picker().is_some(),
            "card dialog underneath stays open after dismissing sell confirmation"
        );
    }
    press_escape(&mut app);
    assert!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .builder()
            .picker()
            .is_none(),
        "Esc must close Tower Deck Editor card dialog"
    );
}

/// When a `PointerPress` bubbles from a dialog button up through the dialog
/// surface (`PickerNothing`) and scrim (`PickerClose`), `Pressing::eaten` must
/// retain the deepest pressed button rather than being overwritten by an
/// ancestor if a rebuild replaces the tree before release.
#[test]
fn bubbled_pointer_press_on_modal_button_preserves_deepest_press_across_rebuild() {
    use bevy::picking::backend::HitData;
    use bevy::picking::hover::HoverMap;
    use bevy::picking::pointer::{Location, PointerAction, PointerId, PointerInput};

    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.build_deck();
        state.lobby.builder_mut().open_picker(0, Zone::Main);
        state.lobby.apply(LobbyEvent::Printings {
            card: 1,
            printings: sample_printings(),
            from_catalog: true,
        });
    }
    app.update();

    let foil_btn = press_target(
        &mut app,
        Press::Build(BuildPress::PickerFinish(Finish::Foil)),
    );
    let (_header_x, _footer_close, scrim, surface) = card_window_close_targets(&mut app);
    let hit = HitData::new(Entity::PLACEHOLDER, 0.0, None, None);

    // Emit bubbled PointerPress events: child button -> surface -> scrim.
    for target in [foil_btn, surface, scrim] {
        app.world_mut()
            .resource_mut::<Messages<bevy::picking::events::PointerPress>>()
            .write(aimed(
                target,
                crate::test_pointer::Press {
                    button: PointerButton::Primary,
                    hit: hit.clone(),
                    count: 1,
                },
            ));
    }
    app.update();

    // Force a rebuild of the card window between mouse down and mouse up
    // (simulating async catalog refresh arriving mid-click).
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .builder_mut()
        .picker_step(1);
    app.update();
    let new_foil_btn = press_target(
        &mut app,
        Press::Build(BuildPress::PickerFinish(Finish::Foil)),
    );
    assert_ne!(new_foil_btn, foil_btn, "button was rebuilt");

    // Populate HoverMap over the rebuilt Foil button and release primary button.
    let mut map = HoverMap::default();
    let mut hits = bevy::platform::collections::HashMap::default();
    hits.insert(new_foil_btn, hit);
    map.insert(PointerId::Mouse, hits.into());
    app.insert_resource(map);
    app.world_mut().write_message(PointerInput::new(
        PointerId::Mouse,
        Location {
            target: bevy::camera::NormalizedRenderTarget::Window(
                bevy::window::WindowRef::Primary
                    .normalize(Some(Entity::PLACEHOLDER))
                    .expect("window ref"),
            ),
            position: Vec2::ZERO,
        },
        PointerAction::Release(PointerButton::Primary),
    ));
    app.update();

    let state = app.world().resource::<LobbyState>();
    let picker = state
        .lobby
        .builder()
        .picker()
        .expect("dialog must stay open (scrim PickerClose did not overwrite Foil press)");
    assert_eq!(
        picker.finish(),
        Finish::Foil,
        "deepest pressed Foil button must be recovered across rebuild"
    );
}

#[test]
fn touch_reads_a_starting_card_without_editing_a_seat_or_the_deck() {
    let mut app = headless();
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::ZERO,
    ));
    app.world_mut().resource_mut::<LobbyState>().offline =
        Some(super::offline::Offline::without_a_file());
    tap_control(&mut app, "play offline", |p| {
        *p == Press::Front(FrontPress::PlayOffline)
    });
    open_a_table(&mut app);
    press(
        &mut app,
        Press::Shared(SharedPress::OpenMenu(ShellMenu::Seat(0))),
    );
    app.update();
    tap_control(&mut app, "starting position", |p| {
        *p == Press::Room(RoomPress::RoomSetup(0))
    });
    sized(&mut app, 1400.);
    app.insert_resource(crate::shellkit::InputClass::Touch);
    let before = {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.builder_mut().set_pool(pool_cards(), false);
        state.lobby.focus_on(Field::RoomBoard(0));
        state.lobby.set_field(Field::RoomBoard(0), "Llanowar");
        state.lobby.room_draft().expect("host draft").clone()
    };
    app.update();
    press(&mut app, Press::Build(BuildPress::Inspect(0)));
    let add = Press::Room(RoomPress::RoomCardAdd(0, 0, false));
    {
        let state = app.world().resource::<LobbyState>();
        assert_eq!(crate::buildui::reader::room_slot(state), Some(0));
    }
    // A second finger can still release the now covered button.
    press(&mut app, add);
    press(&mut app, Press::Build(BuildPress::PickerClose));
    {
        let state = app.world().resource::<LobbyState>();
        assert_eq!(state.lobby.room_draft(), Some(&before));
        assert_eq!(state.lobby.field(Field::RoomBoard(0)), "Llanowar");
        assert_eq!(state.lobby.builder().counts().main, 0);
    }
    press(&mut app, add);
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.lobby.room_card(0, 0).unwrap().name, "Llanowar Elves");
    assert_eq!(state.lobby.builder().counts().main, 0);
}

/// The Room `printing_picker` overlay (`Screen::Table`) must support refresh,
/// print selection, foil toggle, apply, and every close path (`X`, `Schließen`,
/// backdrop, and `Esc`).
#[test]
fn room_printing_picker_refresh_foil_and_every_close_path_work() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);

    // Open picker directly while on Screen::Table (renders `buildui::print_picker::printing_picker`).
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.builder_mut().open_picker(0, Zone::Main);
        state.lobby.apply(LobbyEvent::Printings {
            card: 1,
            printings: sample_printings(),
            from_catalog: true,
        });
    }
    app.update();

    // Refresh, step print, and toggle Foil.
    press(&mut app, Press::Build(BuildPress::PickerRefresh));
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .apply(LobbyEvent::Printings {
            card: 1,
            printings: sample_printings(),
            from_catalog: true,
        });
    app.update();
    press(&mut app, Press::Build(BuildPress::PickerStep(1)));
    press(
        &mut app,
        Press::Build(BuildPress::PickerFinish(Finish::Foil)),
    );
    {
        let state = app.world().resource::<LobbyState>();
        let picker = state.lobby.builder().picker().expect("room picker open");
        assert_eq!(picker.at(), 1);
        assert_eq!(picker.finish(), Finish::Foil);
    }

    // Collect every `PickerClose` target on `printing_picker`: shade (backdrop), header X, footer Schließen.
    let close_targets = |app: &mut App| -> Vec<Entity> {
        let world = app.world_mut();
        let mut q = world.query::<(Entity, &Press)>();
        q.iter(world)
            .filter(|(_, press)| **press == Press::Build(BuildPress::PickerClose))
            .map(|(entity, _)| entity)
            .collect()
    };
    let targets = close_targets(&mut app);
    assert_eq!(
        targets.len(),
        3,
        "printing_picker must expose shade, header X, and footer Schließen"
    );

    // Test every one of the 3 clickable close targets individually.
    for idx in 0..3 {
        let targets = close_targets(&mut app);
        tap(&mut app, targets[idx]);
        app.update();
        assert!(
            app.world()
                .resource::<LobbyState>()
                .lobby
                .builder()
                .picker()
                .is_none(),
            "printing_picker close target #{idx} must close dialog"
        );
        // Reopen for next close check.
        {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            state.lobby.builder_mut().open_picker(0, Zone::Main);
            state.lobby.apply(LobbyEvent::Printings {
                card: 1,
                printings: sample_printings(),
                from_catalog: true,
            });
        }
        app.update();
    }

    // Escape closes `printing_picker` on `Screen::Table` even if a lower sheet flag is set.
    app.world_mut().resource_mut::<LobbyState>().lists_sheet = true;
    press_escape(&mut app);
    {
        let state = app.world().resource::<LobbyState>();
        assert!(
            state.lobby.builder().picker().is_none(),
            "Esc must close room printing_picker before lower sheets"
        );
        assert!(
            state.lists_sheet,
            "lower sheet stays open while Esc closes topmost printing_picker"
        );
    }
}
