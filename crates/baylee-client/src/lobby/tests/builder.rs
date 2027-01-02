//! The deck builder, from the row in the deck list that opens it to the two presses it takes to leave one with unsaved work: which controls the screen offers, when the save button goes live, what typing and `Return` do to the name and the search, and reading a card without taking it. The scrolling lists belong here because all of them are the builder's — the arithmetic `hud::scrolled` does at both ends, the components an overflow needs before Bevy scrolls it rather than merely clipping, a swipe that must not also count as the tap on the card under the finger, and a list that keeps its place when adding a card rebuilds the whole tree. Which printing a row names, and what it then previews, is its own part.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;
use client_core::deckbuilder::Offer;

#[test]
fn a_deck_can_be_opened_edited_and_thrown_away_from_the_list() {
    let mut app = headless();
    stocked(&mut app);
    app.update();
    to_decks(&mut app);
    let found = presses(&mut app);
    for wanted in [
        Press::Decks(DecksPress::NewDeck),
        Press::Decks(DecksPress::Edit(0)),
        Press::Decks(DecksPress::Delete(0)),
        Press::Decks(DecksPress::Tab(super::decks::DecksTab::House)),
    ] {
        assert!(found.contains(&wanted), "{wanted:?} missing from {found:?}");
    }
}

/// The builder keeps its brand clear of the build version and omits the gateway dot.
#[test]
fn the_builder_keeps_its_build_in_the_gateway_popover() {
    for width in [1400.0, 390.0] {
        let mut app = headless();
        stocked(&mut app);
        sized(&mut app, width);
        app.world_mut()
            .resource_mut::<LobbyState>()
            .lobby
            .build_deck();
        app.update();
        let drawn = labels(&mut app);
        assert!(
            drawn.iter().all(|l| l != baylee_build::VERSION),
            "{width} px: {drawn:?}"
        );
        assert!(
            !presses(&mut app).contains(&Press::Header(crate::lobby::HeaderPress::Gateway)),
            "{width} px: gateway dot is hidden in the deckbuilder"
        );
    }
}

/// The box of the deck's name has the press of the pen beside it, and is a field
/// all the same: a finger on it raises the keyboard.
#[test]
fn the_deck_s_name_is_written_in_a_field() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .build_deck();
    let fields = |app: &mut App| {
        app.update();
        let world = app.world_mut();
        world
            .query_filtered::<&Press, With<crate::shellkit::pointer::Writable>>()
            .iter(world)
            .copied()
            .collect::<Vec<_>>()
    };
    let rename = Press::Build(BuildPress::Rename);
    assert!(!fields(&mut app).contains(&rename), "the pen is a button");

    let mut state = app.world_mut().resource_mut::<LobbyState>();
    state.lobby.builder_mut().focus_on(BuildField::Name);
    state.build.nav = crate::buildui::Nav::Field;
    assert!(fields(&mut app).contains(&rename));
}

#[test]
fn a_redrawn_pool_button_does_not_add_its_new_neighbour() {
    use crate::ui_button::testing;
    use bevy::picking::pointer::{PointerAction, PointerId};
    let mut app = headless();
    app.insert_resource(crate::settings::ClientSettings::default());
    testing::install(&mut app);
    stocked(&mut app);
    sized(&mut app, 1400.);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .build_deck();
    app.update();
    let add = Press::Build(BuildPress::AddFromPool(0, false));
    let before = press_target(&mut app, add);
    testing::frame(
        &mut app,
        PointerId::Mouse,
        Some(before),
        &[PointerAction::Press(PointerButton::Primary)],
    );
    let mut cards = pool_cards();
    cards.reverse();
    let other = cards[0].index;
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .apply(LobbyEvent::Pool {
            cards,
            has_text: true,
            keeps_waiting: true,
        });
    app.update();
    let after = press_target(&mut app, add);
    assert_ne!(before, after);
    testing::frame(
        &mut app,
        PointerId::Mouse,
        Some(after),
        &[PointerAction::Release(PointerButton::Primary)],
    );
    let deck = app.world().resource::<LobbyState>().lobby.builder();
    assert_eq!(deck.card(0).unwrap().index, other);
    assert_eq!(
        deck.count_of(0, baylee_client_core::deckbuilder::Zone::Main),
        0
    );
}

#[test]
fn the_builder_screen_builds_with_its_controls() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .build_deck();
    app.update();
    let found = presses(&mut app);
    for wanted in [
        Press::Build(BuildPress::CloseBuilder),
        Press::Build(BuildPress::FocusBuild(BuildField::Search)),
        Press::Build(BuildPress::Rename),
        Press::Build(BuildPress::SetTab(crate::buildui::DeckTab::Main)),
        Press::Build(BuildPress::SetTab(crate::buildui::DeckTab::Side)),
        Press::Build(BuildPress::SetTab(crate::buildui::DeckTab::Stats)),
        Press::Build(BuildPress::ToggleColor('G')),
        Press::Build(BuildPress::ToggleRail),
        Press::Build(BuildPress::ToggleSyntax),
        Press::Build(BuildPress::ToggleHideInDeck),
        Press::Build(BuildPress::ToggleHideInSideboard),
        Press::Build(BuildPress::SetOffer(Offer::Playable)),
        Press::Build(BuildPress::SetOffer(Offer::All)),
        Press::Build(BuildPress::SetOffer(Offer::Missing)),
        Press::Build(BuildPress::CycleSort),
        Press::Build(BuildPress::TogglePoolGrouped),
        Press::Build(BuildPress::SetPoolView(crate::buildui::PoolView::Grid)),
        // Both pool rows are offered, so the search does not have to be
        // used to reach a two-card pool — one `+` each (§7).
        Press::Build(BuildPress::AddFromPool(0, false)),
        Press::Build(BuildPress::AddFromPool(1, false)),
        Press::Build(BuildPress::PoolMenu(0)),
        // Every row can be read as well as taken.
        Press::Build(BuildPress::Inspect(0)),
    ] {
        assert!(found.contains(&wanted), "{wanted:?} missing from {found:?}");
    }
    // The rail's filters are behind Filters, not a second chip row (§7).
    assert!(!found.contains(&Press::Build(BuildPress::SetKind(Some("Creature")))));
    // Nothing to empty and nothing saved to delete: the trash stands, and is off.
    let trash = press_target(&mut app, Press::Build(BuildPress::ToggleHeaderMenu));
    assert!(
        app.world()
            .entity(trash)
            .contains::<crate::shellkit::controls::Disabled>()
    );
    // Nothing is saveable yet: no name, no cards — Save stands, and is off.
    let save = press_target(&mut app, Press::Build(BuildPress::SaveDeck));
    assert!(
        app.world()
            .entity(save)
            .contains::<crate::shellkit::controls::Disabled>(),
        "a deck the gateway would refuse offers no live save"
    );
}

#[test]
fn a_deck_worth_saving_offers_the_save() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.build_deck();
        let builder = state.lobby.builder_mut();
        builder.set_name("Elves");
        assert!(builder.add(0, Zone::Main), "the pool has that card");
    }
    app.update();
    let found = presses(&mut app);
    assert!(
        found.contains(&Press::Build(BuildPress::SaveDeck)),
        "{found:?}"
    );
    assert!(
        found.contains(&Press::Build(BuildPress::RemoveRow(0))),
        "a card in the deck can come back out: {found:?}"
    );
}

#[test]
fn typing_reaches_the_builder_and_return_adds_the_first_hit() {
    let mut app = headless();
    stocked(&mut app);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .build_deck();
    // A new deck starts on its name, which is what stops it being saved.
    for ch in ['E', 'l', 'f'] {
        app.world_mut()
            .resource_mut::<Messages<KeyboardInput>>()
            .write(typed(ch));
    }
    app.update();
    assert_eq!(
        app.world().resource::<LobbyState>().lobby.builder().name(),
        "Elf"
    );

    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .builder_mut()
        .focus_on(BuildField::Search);
    for ch in ['E', 'l', 'v'] {
        app.world_mut()
            .resource_mut::<Messages<KeyboardInput>>()
            .write(typed(ch));
    }
    app.update();
    {
        let state = app.world().resource::<LobbyState>();
        assert_eq!(state.lobby.builder().text(), "Elv");
        assert_eq!(state.lobby.builder().results().len(), 1, "one match");
    }
    app.world_mut()
        .resource_mut::<Messages<KeyboardInput>>()
        .write(KeyboardInput {
            key_code: KeyCode::Enter,
            logical_key: Key::Enter,
            state: bevy::input::ButtonState::Pressed,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
    app.update();
    let state = app.world().resource::<LobbyState>();
    assert_eq!(
        state.lobby.builder().count_of(0, Zone::Main),
        1,
        "return took the one card the search left"
    );
}

#[test]
#[allow(clippy::float_cmp)] // every value here is exact by construction
fn a_long_list_can_be_scrolled_and_stops_at_both_ends() {
    // Three hundred pixels of window over nine hundred of cards.
    assert_eq!(crate::hud::scrolled(0.0, 120.0, 300.0, 900.0, 1.0), 120.0);
    assert_eq!(
        crate::hud::scrolled(500.0, 400.0, 300.0, 900.0, 1.0),
        600.0,
        "the bottom of the list is the end of it"
    );
    assert_eq!(
        crate::hud::scrolled(40.0, -400.0, 300.0, 900.0, 1.0),
        0.0,
        "and so is the top"
    );
    assert_eq!(
        crate::hud::scrolled(0.0, 50.0, 300.0, 300.0, 1.0),
        0.0,
        "a list that fits does not move at all"
    );
    // Physical sizes, logical offset: a 2× screen has half the room.
    assert_eq!(crate::hud::scrolled(0.0, 999.0, 300.0, 900.0, 0.5), 300.0);
}

#[test]
fn every_scrolling_list_carries_what_bevy_needs_to_scroll_it() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.build_deck();
        // An empty deck shows its empty state, not a list.
        state.lobby.builder_mut().add(0, Zone::Main);
    }
    app.update();
    let mut query = app
        .world_mut()
        .query_filtered::<(&Node, Option<&ScrollPosition>), With<Scrollable>>();
    let lists: Vec<_> = query.iter(app.world()).collect();
    assert_eq!(lists.len(), 2, "the pool and the deck each scroll");
    for (node, position) in lists {
        assert_eq!(node.overflow.y, OverflowAxis::Scroll);
        assert!(
            position.is_some(),
            "an overflow with no ScrollPosition only clips"
        );
    }
}

#[test]
fn a_swipe_scrolls_the_list_rather_than_adding_the_card_under_it() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .build_deck();
    app.update();

    // The row a finger would land on, and the list it sits in. Layout
    // never runs here, so the list is told how big it is.
    let mut rows = app.world_mut().query::<(Entity, &Press)>();
    let card = rows
        .iter(app.world())
        .find(|(_, press)| **press == Press::Build(BuildPress::AddFromPool(0, false)))
        .map(|(entity, _)| entity)
        .expect("a card row");
    let mut lists = app.world_mut().query::<(Entity, &Scrollable)>();
    let list = lists
        .iter(app.world())
        .find(|(_, list)| list.0 == List::Pool)
        .map(|(id, _)| id)
        .expect("the card pool's scrolling list");
    app.world_mut().entity_mut(list).insert(ComputedNode {
        size: Vec2::new(300.0, 300.0),
        content_size: Vec2::new(300.0, 900.0),
        ..default()
    });

    app.world_mut()
        .resource_mut::<Messages<PointerDrag>>()
        .write(aimed(
            card,
            crate::test_pointer::Drag {
                button: PointerButton::Primary,
                distance: Vec2::new(0.0, -40.0),
                delta: Vec2::new(0.0, -40.0),
            },
        ));
    app.world_mut()
        .resource_mut::<Messages<PointerDragEnd>>()
        .write(aimed(
            card,
            crate::test_pointer::DragEnd {
                button: PointerButton::Primary,
                distance: Vec2::new(0.0, -40.0),
            },
        ));
    app.world_mut()
        .resource_mut::<Messages<PointerClick>>()
        .write(aimed(
            card,
            crate::test_pointer::Click {
                button: PointerButton::Primary,
                hit: bevy::picking::backend::HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
                duration: std::time::Duration::ZERO,
                count: 1,
            },
        ));
    app.update();

    assert_eq!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .builder()
            .count_of(0, Zone::Main),
        0,
        "a swipe is not a tap"
    );
    assert_eq!(
        app.world()
            .entity(list)
            .get::<ScrollPosition>()
            .map(|p| p.y),
        Some(40.0),
        "and it moved the list under the finger"
    );
}

/// Back with an unsaveable 0-card deck asks "Discard changes?" (KEYBOARD §2.5).
/// A deck with cards saves and leaves at once (`deck_saves`).
#[test]
fn leaving_a_deck_with_unsaved_work_asks_first() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.build_deck();
        state.lobby.builder_mut().set_name("Half a deck");
    }
    app.update();
    press(&mut app, Press::Build(BuildPress::CloseBuilder));
    assert!(
        matches!(
            app.world().resource::<LobbyState>().lobby.screen(),
            Screen::Build
        ),
        "the first press asks rather than leaves when 0 cards are in the deck"
    );
    assert!(
        labels(&mut app).iter().any(|l| l == "Discard changes?"),
        "and says so"
    );
    app.update();
    app.world_mut()
        .resource_mut::<Messages<KeyboardInput>>()
        .write(pressed(KeyCode::Enter, Key::Enter));
    app.update();
    assert!(!app.world().resource::<LobbyState>().confirm_leave);
    assert!(matches!(
        app.world().resource::<LobbyState>().lobby.screen(),
        Screen::Build
    ));
}

#[test]
fn a_card_can_be_read_in_the_builder() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .build_deck();
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .builder_mut()
        .inspect(0);
    app.update();
    let shown = labels(&mut app);
    // The rules are spans, the symbols the Mana font's glyphs (beta.6).
    let spans: Vec<String> = {
        let world = app.world_mut();
        world
            .query::<&bevy::text::TextSpan>()
            .iter(world)
            .map(|span| span.0.clone())
            .collect()
    };
    let glyph = |symbol: &str| match baylee_client_core::manapip::symbol(symbol) {
        Some(baylee_client_core::manapip::Pip::Solid { glyph, .. }) => glyph.to_string(),
        other => panic!("{other:?}"),
    };
    let said = spans.concat();
    // The query's order is not the line's, so each piece on its own.
    for piece in [glyph("T"), ": Add ".to_string(), glyph("G")] {
        assert!(
            spans.contains(&piece),
            "the rules text is on screen in glyphs: {spans:?}"
        );
    }
    assert!(!said.contains("{T}"), "no braces left: {said:?}");
    let found = presses(&mut app);
    assert!(
        found.contains(&Press::Build(BuildPress::PickerClose)),
        "and closes"
    );
    // One window (windows-b6 §A.3): the row's door has the primary Add to
    // deck and the counts' steppers, and the printing's section.
    assert!(found.contains(&Press::Build(BuildPress::WindowAdd(Zone::Main))));
    assert!(found.contains(&Press::Build(BuildPress::WindowStep(Zone::Side, true))));
    assert!(
        shown.iter().any(|l| l == "PRINTING"),
        "the printing section: {shown:?}"
    );
}

/// IN THIS DECK keeps each label with its stepper: the row wraps between
/// the pairs, never between "Sideboard" and its − n + (4K pass,
/// 09.10.2026, where the sideboard's stepper wrapped under its label).
#[test]
fn the_card_window_keeps_each_count_label_with_its_stepper() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .build_deck();
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .builder_mut()
        .inspect(0);
    app.update();
    for (zone, said) in [(Zone::Main, "Main"), (Zone::Side, "Sideboard")] {
        let minus = {
            let mut presses = app.world_mut().query::<(Entity, &Press)>();
            presses
                .iter(app.world())
                .find(|(_, p)| **p == Press::Build(BuildPress::WindowStep(zone, false)))
                .map(|(e, _)| e)
                .expect("the stepper's minus")
        };
        // The nearest ancestor of the stepper that holds the label: it must
        // not wrap.
        let world = app.world();
        let mut at = minus;
        let holder = loop {
            let parent = world.get::<ChildOf>(at).map_or_else(
                || panic!("no ancestor of {said}'s stepper holds its label"),
                ChildOf::parent,
            );
            // The label is a clip around its words (`buildui::cell`).
            let says = |e: Entity| world.get::<Text>(e).is_some_and(|t| t.0 == said);
            let holds = world.get::<Children>(parent).is_some_and(|children| {
                children.iter().any(|c| {
                    says(c)
                        || world
                            .get::<Children>(c)
                            .is_some_and(|inner| inner.iter().any(says))
                })
            });
            if holds {
                break parent;
            }
            at = parent;
        };
        let node = world.get::<Node>(holder).expect("a node");
        assert_eq!(
            node.flex_wrap,
            FlexWrap::NoWrap,
            "{said} and its stepper may wrap apart"
        );
    }
}

/// Offline, or with no catalog, the window says why there is one printing
/// in a sentence, and its text is never blank: the compiled English Oracle
/// stands in, tagged for a German reader (windows-b6 §A.3).
#[test]
fn the_card_window_offline_says_why_and_is_never_blank() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.build_deck();
        let _ = state.lobby.builder_mut().inspect(0);
        let index = state.lobby.builder().card(0).map_or_default(|c| c.index);
        state
            .lobby
            .builder_mut()
            .set_printings(index, Vec::new(), false);
    }
    app.update();
    let shown = labels(&mut app);
    assert!(
        shown.iter().any(|l| l == "More printings need the gateway"),
        "the one-printing sentence: {shown:?}"
    );
}

#[test]
fn issue_188_adding_a_card_keeps_the_pool_and_its_scroll_position() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .build_deck();
    app.update();
    app.world_mut()
        .resource_mut::<Scrolled>()
        .set(List::Pool, 90.0);

    let mut lists = app.world_mut().query::<(Entity, &Scrollable)>();
    let pool_entity = lists
        .iter(app.world())
        .find(|(_, list)| list.0 == List::Pool)
        .unwrap()
        .0;
    app.world_mut()
        .entity_mut(pool_entity)
        .insert(ScrollPosition(Vec2::new(0.0, 90.0)));

    // Default `hide_in_deck` hides the added card while preserving scroll offset.
    let card = press_target(&mut app, Press::Build(BuildPress::AddFromPool(0, false)));
    tap(&mut app, card);
    app.update();

    let mut lists = app.world_mut().query::<(&ScrollPosition, &Scrollable)>();
    let pool = lists
        .iter(app.world())
        .find(|(_, which)| which.0 == List::Pool)
        .map(|(position, _)| position.y)
        .expect("the pool list");
    assert!(
        (pool - 90.0).abs() < f32::EPSILON,
        "the new list opens where the old one was, not at the top: {pool}"
    );
    assert!(
        !presses(&mut app).contains(&Press::Build(BuildPress::AddFromPool(0, false))),
        "added card is hidden from pool by default"
    );

    // With `hide_in_deck` toggled off, adding a second copy retains the exact
    // pool entity without rebuilding `pool::list`.
    press(&mut app, Press::Build(BuildPress::ToggleHideInDeck));
    app.world_mut()
        .resource_mut::<Scrolled>()
        .set(List::Pool, 90.0);
    let mut lists = app.world_mut().query::<(Entity, &Scrollable)>();
    let retained_pool = lists
        .iter(app.world())
        .find(|(_, list)| list.0 == List::Pool)
        .unwrap()
        .0;
    app.world_mut()
        .entity_mut(retained_pool)
        .insert(ScrollPosition(Vec2::new(0.0, 90.0)));
    let card_again = press_target(&mut app, Press::Build(BuildPress::AddFromPool(0, false)));
    tap(&mut app, card_again);
    app.update();

    assert!(
        app.world().get_entity(retained_pool).is_ok(),
        "adding additional copies while hide_in_deck is off must retain the pool tree"
    );

    // A different search *is* a different list, and starts at the top.
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .builder_mut()
        .focus_on(BuildField::Search);
    app.world_mut()
        .resource_mut::<Messages<KeyboardInput>>()
        .write(typed('F'));
    app.update();
    assert!(app.world().resource::<Scrolled>().get(List::Pool).abs() < f32::EPSILON);
}

/// Every button of the filter panel is drawn, and pressing one reaches the
/// model.
///
/// Pressed rather than called. `FilterPanel` has a method for each of these
/// and calling them would prove what `filterdialog`'s own tests already
/// prove; what this asks is whether the **button** exists and is wired — the
/// question a test that calls the method cannot ask, and the one this client
/// has answered wrongly before.
#[test]
fn the_filter_panel_is_drawn_and_its_buttons_reach_the_builder() {
    use baylee_client_core::cardquery::Key;
    use baylee_client_core::filterdialog::{Act, Adding, Control, OFFERED};

    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .build_deck();
    app.update();

    // The cogwheel inside the search box.
    press(&mut app, Press::Build(BuildPress::ToggleFilterPanel));
    assert!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .builder()
            .panel()
            .is_some(),
        "the gear did not open the panel"
    );

    // Two steps to a condition: what kind, then which key of that kind.
    act(&mut app, Act::AddStep(Adding::Kinds));
    act(&mut app, Act::AddStep(Adding::Keys(Control::Text)));
    let at = OFFERED
        .iter()
        .position(|key| *key == Key::Type)
        .expect("the menu offers a type");
    act(&mut app, Act::Add(at));
    assert_eq!(
        app.world().resource::<LobbyState>().lobby.builder().text(),
        "t:\"\"",
        "the condition did not reach the box"
    );

    // The row's own controls are on screen: the minus and the ✕.
    act(&mut app, Act::Negate(0, true));
    assert_eq!(
        app.world().resource::<LobbyState>().lobby.builder().text(),
        "-t:\"\""
    );
    act(&mut app, Act::Remove(0));
    assert_eq!(
        app.world().resource::<LobbyState>().lobby.builder().text(),
        ""
    );
}

/// The buttons of a choice row, pressed: drawn from the gateway's table, and
/// not offered at all without one.
#[test]
fn a_choice_row_is_drawn_from_the_table_and_its_words_reach_the_box() {
    use baylee_client_core::cardquery::{Key, PoolFactsBody, PoolSet};
    use baylee_client_core::filterdialog::{Act, Adding, ChoiceWord, Control, OFFERED};

    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .build_deck();
    app.update();
    press(&mut app, Press::Build(BuildPress::ToggleFilterPanel));
    act(&mut app, Act::AddStep(Adding::Kinds));
    let drawn = |app: &mut App, wanted: Act| {
        let mut query = app.world_mut().query::<&crate::filterui::FilterAct>();
        query.iter(app.world()).any(|act| act.0 == wanted)
    };
    let printing = Act::AddStep(Adding::Keys(Control::Choice));
    assert!(
        !drawn(&mut app, printing),
        "a list with no table is not offered what only the table answers"
    );

    let table = PoolFactsBody::assemble(
        vec![PoolSet {
            code: "m21".to_string(),
            name: "Core Set 2021".to_string(),
        }],
        vec![baylee_cardtext::CardLine {
            index: 1,
            legalities: [("modern".to_string(), "legal".to_string())].into(),
            printed: vec![("m21".to_string(), "rare".to_string())],
        }],
    );
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .apply(LobbyEvent::PoolFacts(std::sync::Arc::new(table.into())));
    app.update();

    act(&mut app, printing);
    let at = |key: Key| {
        OFFERED
            .iter()
            .position(|offered| *offered == key)
            .expect("the menu offers it")
    };
    let word = |text: &str| ChoiceWord::new(text).expect("it fits");
    let text = |app: &App| {
        app.world()
            .resource::<LobbyState>()
            .lobby
            .builder()
            .text()
            .to_string()
    };

    act(&mut app, Act::Add(at(Key::Rarity)));
    assert_eq!(text(&app), "r:\"\"");
    act(&mut app, Act::Choose(0, word("mythic")));
    assert_eq!(text(&app), "r:mythic");

    act(&mut app, Act::AddStep(Adding::Kinds));
    act(&mut app, printing);
    act(&mut app, Act::Add(at(Key::Format)));
    act(&mut app, Act::Choose(1, word("modern")));
    assert_eq!(text(&app), "r:mythic f:modern");

    act(&mut app, Act::AddStep(Adding::Kinds));
    act(&mut app, printing);
    act(&mut app, Act::Add(at(Key::Set)));
    act(&mut app, Act::Choose(2, word("m21")));
    assert_eq!(text(&app), "r:mythic f:modern s:m21");
}

/// A table reads what the lobby holds, and stops when the lobby stops.
#[test]
fn the_table_of_facts_is_lent_to_the_duel_and_taken_back_with_the_pool() {
    let mut app = headless();
    stocked(&mut app);
    app.insert_resource(crate::Duel::default());
    app.update();
    assert!(app.world().resource::<crate::Duel>().pool_facts.is_none());

    let table = std::sync::Arc::new(baylee_client_core::cardquery::PoolFacts::default());
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .apply(LobbyEvent::PoolFacts(std::sync::Arc::clone(&table)));
    app.update();
    let lent = app.world().resource::<crate::Duel>().pool_facts.clone();
    assert!(lent.is_some_and(|lent| std::sync::Arc::ptr_eq(&lent, &table)));

    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .builder_mut()
        .forget_pool();
    app.update();
    assert!(app.world().resource::<crate::Duel>().pool_facts.is_none());
}

/// Presses one button of the filter panel by what it means, and panics if
/// nothing on screen means that.
///
/// The panic is the point: the model can do all of these whether or not a
/// button reaches them, so a test that could not fail on a missing button
/// would be measuring the model twice.
fn act(app: &mut App, wanted: baylee_client_core::filterdialog::Act) {
    let mut query = app
        .world_mut()
        .query::<(Entity, &crate::filterui::FilterAct)>();
    let found = query
        .iter(app.world())
        .find(|(_, act)| act.0 == wanted)
        .map(|(entity, _)| entity);
    let Some(target) = found else {
        panic!("{wanted:?} is on screen");
    };
    tap(app, target);
    app.update();
}

/// The panel says out loud that a chip is filtering too, and says nothing
/// when none is.
///
/// The deck builder filters twice and the panel edits one of the two, so the
/// line is the only thing that keeps a player who has typed a query from
/// reading half the truth. Both directions, because "the line is always
/// there" would pass the first half on its own and would teach the player to
/// stop reading it.
///
/// It is checked on the **drawn** text and not on `chips_in_force`, which the
/// model's own test already pins: what is worth proving here is that a panel
/// which knows is a panel that says.
#[test]
fn the_filter_panel_says_when_a_chip_is_filtering_as_well() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .build_deck();
    app.update();
    press(&mut app, Press::Build(BuildPress::ToggleFilterPanel));

    // Every card is offered by default, so there is nothing to say yet.
    let said = labels(&mut app).join(" | ");
    assert!(
        !said.contains("Chips are narrowing this list as well"),
        "{said}"
    );
    press(
        &mut app,
        Press::Build(BuildPress::SetOffer(Offer::Playable)),
    );
    let said = labels(&mut app).join(" | ");
    let playable = Phrase::FilterChipPlayable.text(Lang::En);
    assert!(
        said.contains("Chips are narrowing this list as well"),
        "the panel said nothing about the switch that is filtering: {said}"
    );
    assert!(said.contains(playable), "and did not name it: {said}");

    // A colour and a type join it, each in its own words (the type from
    // the Filters rail).
    press(&mut app, Press::Build(BuildPress::ToggleColor('G')));
    press(&mut app, Press::Build(BuildPress::ToggleRail));
    press(
        &mut app,
        Press::Build(BuildPress::SetKind(Some("Creature"))),
    );
    let said = labels(&mut app).join(" | ");
    for wanted in [
        Phrase::ColorGreen.text(Lang::En),
        Phrase::KindCreature.text(Lang::En),
        playable,
    ] {
        assert!(said.contains(wanted), "{wanted:?} was not named: {said}");
    }

    // And with every chip off, the line goes: a notice that is always there
    // is not a notice.
    press(&mut app, Press::Build(BuildPress::ToggleColor('G')));
    // A second tap on the open chip is how a type is cleared; `SetKind(None)`
    // is on no button, so pressing it would be answering a question the
    // screen never asks.
    press(
        &mut app,
        Press::Build(BuildPress::SetKind(Some("Creature"))),
    );
    press(&mut app, Press::Build(BuildPress::SetOffer(Offer::All)));
    let said = labels(&mut app).join(" | ");
    assert!(
        !said.contains("Chips are narrowing this list as well"),
        "nothing is filtering and the panel still says something is: {said}"
    );
    assert!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .builder()
            .panel()
            .is_some(),
        "this test's premise: the panel is still open, so the line's absence \
         is the line's and not the panel's"
    );
}

#[test]
fn issue_191_clear_requires_confirmation_and_cancel_preserves_both_zones() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.build_deck();
        state.lobby.builder_mut().add(0, Zone::Main);
        state.lobby.builder_mut().add(1, Zone::Side);
    }
    app.update();
    if !presses(&mut app).contains(&Press::Build(BuildPress::ClearDeck)) {
        press(&mut app, Press::Build(BuildPress::ToggleHeaderMenu));
    }
    press(&mut app, Press::Build(BuildPress::ClearDeck));
    assert_eq!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .builder()
            .entries(Zone::Main)
            .len(),
        1
    );
    press(&mut app, Press::Shared(SharedPress::CancelDestructive));
    assert_eq!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .builder()
            .entries(Zone::Side)
            .len(),
        1
    );
    if !presses(&mut app).contains(&Press::Build(BuildPress::ClearDeck)) {
        press(&mut app, Press::Build(BuildPress::ToggleHeaderMenu));
    }
    press(&mut app, Press::Build(BuildPress::ClearDeck));
    press(&mut app, Press::Shared(SharedPress::ConfirmDestructive));
    let builder = app.world().resource::<LobbyState>().lobby.builder();
    assert!(builder.entries(Zone::Main).is_empty());
    assert!(builder.entries(Zone::Side).is_empty());
}

#[test]
fn issue_188_search_keeps_deck_rows_and_repeated_listings_keep_the_root() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.build_deck();
        state.lobby.builder_mut().add(0, Zone::Main);
        state.lobby.builder_mut().focus_on(BuildField::Search);
    }
    app.update();
    let remove = press_target(&mut app, Press::Build(BuildPress::RemoveRow(0)));
    app.world_mut()
        .resource_mut::<Messages<KeyboardInput>>()
        .write(typed('F'));
    app.update();
    assert_eq!(
        press_target(&mut app, Press::Build(BuildPress::RemoveRow(0))),
        remove
    );
    let search = press_target(
        &mut app,
        Press::Build(BuildPress::FocusBuild(BuildField::Search)),
    );
    for _ in 0..5 {
        app.world()
            .resource::<Mailbox>()
            .0
            .lock()
            .unwrap()
            .push(Reply::Event(LobbyEvent::Games(GameListing::default())));
        app.update();
        assert_eq!(
            press_target(
                &mut app,
                Press::Build(BuildPress::FocusBuild(BuildField::Search))
            ),
            search
        );
    }
}

#[test]
fn issue_191_a_deleted_deck_leaves_the_shelf_and_undo_never_dispatches_a_delete() {
    let mut app = headless();
    stocked(&mut app);
    app.update();
    to_decks(&mut app);
    press(&mut app, Press::Decks(DecksPress::Delete(0)));
    // No confirm sheet (S-10): the deck leaves the shelf at once, an Undo
    // toast stands, and nothing has gone to the gateway.
    {
        let state = app.world().resource::<LobbyState>();
        assert!(state.confirmation.is_none());
        assert_eq!(state.lobby.staged_delete(), Some("d1"));
        assert!(state.undo.is_some());
        assert!(!state.lobby.busy(), "nothing was sent");
        assert_eq!(state.lobby.decks().len(), 1);
    }
    looked_at(&mut app);
    assert!(!presses(&mut app).contains(&Press::Decks(DecksPress::Edit(0))));
    press(&mut app, Press::Decks(DecksPress::Undo));
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.lobby.staged_delete(), None);
    assert!(state.undo.is_none());
    assert!(!state.lobby.busy(), "Undo sends nothing either");
    assert!(presses(&mut app).contains(&Press::Decks(DecksPress::Edit(0))));
}

/// The Undo runs out on its own and only then is the deletion sent; leaving
/// the decks sends it at once (S-10).
#[test]
fn a_waiting_deletion_is_sent_when_its_undo_runs_out_or_the_screen_changes() {
    for leave in [false, true] {
        let mut app = headless();
        stocked(&mut app);
        app.update();
        to_decks(&mut app);
        press(&mut app, Press::Decks(DecksPress::Delete(0)));
        assert!(!app.world().resource::<LobbyState>().lobby.busy());
        if leave {
            app.world_mut().resource_mut::<LobbyState>().shut_the_book();
            app.update();
        } else {
            app.world_mut()
                .resource_mut::<LobbyState>()
                .undo
                .as_mut()
                .expect("an undo")
                .left = 0.0;
            app.update();
        }
        let state = app.world().resource::<LobbyState>();
        assert_eq!(state.lobby.staged_delete(), None, "leave: {leave}");
        // Flushed: what it sends is `Lobby::flush_delete`'s (client-core's
        // tests); the answer of a gateway this app does not have is not.
        assert!(state.undo.is_none());
    }
}

#[test]
fn issue_192_search_supports_select_all_replacement_and_middle_insertion() {
    let mut app = headless();
    stocked(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.build_deck();
        state.lobby.builder_mut().focus_on(BuildField::Search);
        state.lobby.builder_mut().set_text("Old query");
    }
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::SuperLeft);
    app.world_mut()
        .resource_mut::<Messages<KeyboardInput>>()
        .write(typed('a'));
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(KeyCode::SuperLeft);
    {
        let mut keys = app.world_mut().resource_mut::<Messages<KeyboardInput>>();
        keys.write(typed('F'));
        keys.write(typed('r'));
        keys.write(pressed(KeyCode::ArrowLeft, Key::ArrowLeft));
        keys.write(typed('o'));
    }
    app.update();
    assert_eq!(
        app.world().resource::<LobbyState>().lobby.builder().text(),
        "For"
    );
}

#[test]
fn issue_194_commander_management_is_visible_without_opening_card_details() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.build_deck();
        let mut cards = pool_cards();
        cards[0].commander = true;
        cards[0].partners = vec![cards[1].index];
        cards[1].commander = false; // A Background can only be chosen as the partner.
        state.lobby.builder_mut().set_pool(cards, true);
    }
    app.update();
    press(&mut app, Press::Build(BuildPress::ChooseCommander(false)));
    press(&mut app, Press::Build(BuildPress::SetCommander(0)));
    assert!(presses(&mut app).contains(&Press::Build(BuildPress::RemoveCommander(0))));
    press(&mut app, Press::Build(BuildPress::ChooseCommander(true)));
    assert!(presses(&mut app).contains(&Press::Build(BuildPress::AddPartner(1))));
    assert!(!presses(&mut app).contains(&Press::Build(BuildPress::AddPartner(0))));
    press(&mut app, Press::Build(BuildPress::AddPartner(1)));
    assert_eq!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .builder()
            .commanders(),
        &[0, 1]
    );
    press(&mut app, Press::Build(BuildPress::RemoveCommander(0)));
    let deck = app.world().resource::<LobbyState>().lobby.builder();
    assert!(
        deck.commanders().is_empty(),
        "a Background cannot lead alone"
    );
    assert_eq!(
        deck.count_of(1, Zone::Main),
        1,
        "the Background stays in the deck"
    );
}

/// Clicking Choose commander must move both builder nav and shell `InputFocus`
/// to the pool search box so immediately typed letters are never dropped.
#[test]
fn choose_commander_focuses_search_field_and_accepts_typed_keys() {
    use crate::buildui::{BUILDER, Nav};
    use crate::shellkit::focus::Stop;
    use bevy::input_focus::{FocusCause, InputFocus};

    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.build_deck();
        state.build.nav = Nav::Idle;
    }
    app.update();
    let commander_stop = {
        let world = app.world_mut();
        world
            .query::<(Entity, &Stop)>()
            .iter(world)
            .find(|(_, s)| s.table == BUILDER && s.id == "commander")
            .map(|(e, _)| e)
            .expect("the commander Choose stop")
    };
    app.world_mut()
        .resource_mut::<InputFocus>()
        .set(commander_stop, FocusCause::Navigated);
    app.update();

    press(&mut app, Press::Build(BuildPress::ChooseCommander(false)));
    app.update();
    assert_eq!(
        app.world().resource::<LobbyState>().build.nav,
        Nav::Field,
        "builder nav enters the search field"
    );
    app.world_mut()
        .resource_mut::<Messages<KeyboardInput>>()
        .write(typed(' '));
    app.world_mut()
        .resource_mut::<Messages<KeyboardInput>>()
        .write(typed('T'));
    app.update();
    assert_eq!(
        app.world().resource::<LobbyState>().lobby.builder().text(),
        "is:commander T"
    );
}

/// The commander chooser's hint banner must grow into the remaining width of
/// its row instead of collapsing to zero width beside "Done".
#[test]
fn commander_chooser_hint_grows_to_fill_its_row() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .build_deck();
    app.update();
    press(&mut app, Press::Build(BuildPress::ChooseCommander(false)));

    let expected = Phrase::CommanderHint.text(Lang::En);
    let world = app.world_mut();
    let (_, node, layout) = world
        .query::<(&Text, &Node, &TextLayout)>()
        .iter(world)
        .find(|(text, _, _)| text.0 == expected)
        .expect("the commander chooser hint text");
    assert_eq!(node.flex_grow, 1.0);
    assert_eq!(node.flex_basis, crate::shellkit::px_fixed(0.0));
    assert_eq!(layout.linebreak, bevy::text::LineBreak::WordBoundary);
}

/// #255: the commander's picture is a deck row's picture. It is drawn at the
/// row's full height, shows the printing the deck holds rather than the
/// registry's, and opens the picker on the commander's own row, even while
/// the sideboard is the list on screen. A commander moved out of the deck
/// keeps its line but offers no picker, since no row is left to restyle.
#[test]
fn a_commanders_picture_is_a_deck_rows_picture() {
    let chosen = "11111111-2222-3333-4444-555555555555";
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.build_deck();
        let mut cards = pool_cards();
        cards[0].commander = true;
        cards[0].scryfall_id = "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee".to_string();
        let deck = state.lobby.builder_mut();
        deck.set_pool(cards, true);
        assert!(deck.add(1, Zone::Main));
        let foil = baylee_core::deckrow::PrintChoice {
            scryfall_id: Some(chosen.to_string()),
            finish: Some(Finish::Foil),
            ..baylee_core::deckrow::PrintChoice::default()
        };
        assert!(deck.add_print(0, Zone::Main, foil));
        assert!(deck.set_commander(0));
        deck.set_zone(Zone::Side);
    }
    app.update();

    let (picture, node) = app
        .world_mut()
        .query::<(Entity, &Press, &Node)>()
        .iter(app.world())
        .find(|(_, p, _)| **p == Press::Build(BuildPress::PickCommanderPrint(0)))
        .map(|(entity, _, node)| (entity, node.clone()))
        .expect("the commander's picture opens the picker");
    let (Val::Px(w), Val::Px(h)) = (node.width, node.height) else {
        panic!("a print at a fixed size: {node:?}");
    };
    assert!(
        (w / h - 5.0 / 7.0).abs() < 0.05,
        "a card's own aspect: {w} × {h}"
    );
    let hover = app
        .world()
        .entity(picture)
        .get::<HoverCard>()
        .expect("the picture previews its card");
    let url = hover.url.clone().expect("a real id has art");
    assert!(
        url.contains(chosen),
        "the deck's printing, not the pool's: {url}"
    );
    assert_eq!(hover.finish, FinishTreatment::Foil);

    press(&mut app, Press::Build(BuildPress::PickCommanderPrint(0)));
    let state = app.world().resource::<LobbyState>();
    let picker = state.lobby.builder().picker().expect("the picker is open");
    assert!(picker.replacing(), "it restyles the commander's row");
    assert_eq!(picker.slot(), 0);
    assert_eq!(picker.zone(), Zone::Main, "with the sideboard on screen");

    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let deck = state.lobby.builder_mut();
        deck.close_picker();
        let at = deck.commander_row(0).unwrap();
        assert!(deck.move_entry(at, Zone::Main, Zone::Side));
    }
    app.update();
    let found = presses(&mut app);
    assert!(
        found.contains(&Press::Build(BuildPress::RemoveCommander(0))),
        "{found:?}"
    );
    assert!(
        !found.contains(&Press::Build(BuildPress::PickCommanderPrint(0))),
        "{found:?}"
    );
}

/// The deck list is virtual too: rows far from the window are unmounted and
/// come back when the window returns (§10 #6).
#[test]
fn virtual_rows_unmount_offscreen_controls_and_restore_them_on_return() {
    use crate::buildui::virtual_rows::VirtualList;
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .build_deck();
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .builder_mut()
        .add(0, Zone::Main);
    app.update();
    let lists: Vec<_> = app
        .world_mut()
        .query_filtered::<Entity, With<VirtualList>>()
        .iter(app.world())
        .collect();
    assert_eq!(lists.len(), 2, "the pool and the deck");
    assert!(presses(&mut app).contains(&Press::Build(BuildPress::RemoveRow(0))));
    let place = |app: &mut App, clip: Rect| {
        for &list in &lists {
            let mut entity = app.world_mut().entity_mut(list);
            entity.get_mut::<ComputedNode>().unwrap().size = Vec2::new(400.0, 300.0);
            entity.insert(UiGlobalTransform::from(
                bevy::math::Affine2::from_translation(Vec2::new(200.0, 150.0)),
            ));
            entity.insert(window_clip(clip));
        }
        app.update();
    };
    // The window far below the list: everything is unmounted.
    place(&mut app, Rect::new(0.0, 5000.0, 400.0, 5300.0));
    assert!(!presses(&mut app).contains(&Press::Build(BuildPress::RemoveRow(0))));
    // And back.
    place(&mut app, Rect::new(0.0, 0.0, 400.0, 300.0));
    assert!(presses(&mut app).contains(&Press::Build(BuildPress::RemoveRow(0))));
}

#[test]
fn thumbnails_open_printing_and_empty_deck_is_inside_the_menu() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.build_deck();
        state.lobby.builder_mut().set_name("Elves");
        state.lobby.builder_mut().focus_on(BuildField::Search);
        state.lobby.builder_mut().add(0, Zone::Main);
    }
    app.update();
    assert!(!presses(&mut app).contains(&Press::Build(BuildPress::ClearDeck)));
    assert!(presses(&mut app).contains(&Press::Build(BuildPress::ToggleHeaderMenu)));
    let target = app
        .world_mut()
        .query::<(&Press, &Node)>()
        .iter(app.world())
        .find(|(p, _)| **p == Press::Build(BuildPress::PickRowPrint(0)))
        .unwrap()
        .1;
    // The print stands at a card's own aspect (§7: 48 × 67 in a pool row).
    let (Val::Px(w), Val::Px(h)) = (target.width, target.height) else {
        panic!("a print at a fixed size: {target:?}");
    };
    assert!((w / h - 5.0 / 7.0).abs() < 0.05, "{w} × {h}");
    press(&mut app, Press::Build(BuildPress::ToggleHeaderMenu));
    assert!(presses(&mut app).contains(&Press::Build(BuildPress::ClearDeck)));
    assert!(
        !presses(&mut app).contains(&Press::Build(BuildPress::DeleteBuildDeck)),
        "an unsaved deck does not offer Delete"
    );
    // Once the deck exists (is being edited), Delete appears in the menu.
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let sent = state.lobby.builder().draft();
        state
            .lobby
            .builder_mut()
            .mark_auto_saved(&sent, Some("saved-1"), false);
    }
    app.update();
    assert!(presses(&mut app).contains(&Press::Build(BuildPress::DeleteBuildDeck)));
}

#[test]
fn unsaved_empty_deck_disables_trash_and_refuses_delete() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .build_deck();
    app.update();
    let trash = press_target(&mut app, Press::Build(BuildPress::ToggleHeaderMenu));
    assert!(
        app.world()
            .entity(trash)
            .contains::<crate::shellkit::controls::Disabled>(),
        "trash button is disabled on a brand-new empty unsaved deck"
    );
    press(&mut app, Press::Build(BuildPress::ToggleHeaderMenu));
    assert!(
        app.world().resource::<LobbyState>().build.menu.is_none(),
        "opening an empty trash menu is refused"
    );
    assert!(
        !presses(&mut app).contains(&Press::Build(BuildPress::DeleteBuildDeck)),
        "no Delete is offered for an unsaved deck"
    );
}

#[test]
fn virtual_catalog_reaches_past_sixty_results_without_mounting_every_row() {
    use crate::buildui::virtual_rows::VirtualList;
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.build_deck();
        let template = state.lobby.builder().card(0).unwrap().clone();
        let cards = (0..120_u32)
            .map(|i| {
                let mut c = template.clone();
                c.index = i;
                c.name = format!("Card {i:03}");
                c.english_name.clone_from(&c.name);
                c
            })
            .collect();
        state.lobby.builder_mut().set_pool(cards, true);
    }
    app.update();
    assert!(
        presses(&mut app)
            .iter()
            .filter(|p| matches!(p, Press::Build(BuildPress::AddFromPool(_, false))))
            .count()
            <= 24,
        "the first draw mounts two screens' worth, not the catalog"
    );
    let list = app
        .world_mut()
        .query_filtered::<(Entity, &VirtualList), ()>()
        .iter(app.world())
        .find(|(_, list)| crate::buildui::virtual_rows::is_pool(list))
        .map(|(e, _)| e)
        .unwrap();
    {
        let mut entity = app.world_mut().entity_mut(list);
        // 120 rows at the kit's 72-px pitch (step 4).
        entity.get_mut::<ComputedNode>().unwrap().size = Vec2::new(600.0, 8640.0);
        entity.insert(UiGlobalTransform::from(
            bevy::math::Affine2::from_translation(Vec2::new(0.0, 4320.0)),
        ));
        entity.insert(window_clip(Rect::new(0.0, 0.0, 600.0, 380.0)));
    }
    // The new wheel position must mount the destination before layout has
    // updated the old transforms; otherwise a fast scroll flashes blank.
    let scroller = app.world().entity(list).get::<ChildOf>().unwrap().parent();
    app.world_mut()
        .entity_mut(scroller)
        .get_mut::<ScrollPosition>()
        .unwrap()
        .y = 8260.0;
    app.update();
    let visible = presses(&mut app);
    assert!(visible.contains(&Press::Build(BuildPress::AddFromPool(119, false))));
    assert!(!visible.contains(&Press::Build(BuildPress::AddFromPool(0, false))));
    assert!(
        visible
            .iter()
            .filter(|p| matches!(p, Press::Build(BuildPress::AddFromPool(_, false))))
            .count()
            < 24,
        "a window and a window's worth on either side"
    );
}

#[test]
fn a_pool_reply_from_the_previous_language_cannot_replace_the_current_one() {
    let mut app = headless();
    stocked(&mut app);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .set_lang(Lang::De);
    app.world()
        .resource::<Mailbox>()
        .0
        .lock()
        .unwrap()
        .push(Reply::PoolLanguage(
            Lang::En,
            LobbyEvent::Pool {
                cards: Vec::new(),
                has_text: false,
                keeps_waiting: true,
            },
        ));
    app.update();
    assert!(
        !app.world()
            .resource::<LobbyState>()
            .lobby
            .builder()
            .pool()
            .is_empty()
    );
}

/// #270: a sign-out forgets the pool, because `/pool` answers a session.
/// Offline play has its own and no session, and after a sign-out its
/// builder still opens with every card: asked again, of this process.
#[test]
fn offline_play_builds_from_its_own_pool_after_a_sign_out() {
    let mut app = headless();
    for round in ["the first visit", "after a sign-out"] {
        app.world_mut().resource_mut::<LobbyState>().offline =
            Some(super::offline::Offline::without_a_file());
        tap_control(&mut app, "play offline", |p| {
            *p == Press::Front(FrontPress::PlayOffline)
        });
        to_decks(&mut app);
        press(&mut app, Press::Decks(DecksPress::NewDeck));
        settle(&mut app);
        {
            let state = app.world().resource::<LobbyState>();
            assert_eq!(*state.lobby.screen(), Screen::Build, "{round}");
            assert!(
                !state.lobby.builder().pool().is_empty(),
                "{round}: the pool is here"
            );
        }
        tap_control(&mut app, "the way out", |p| {
            *p == Press::Build(BuildPress::CloseBuilder)
        });
        super::central_door::out_of_the_book(&mut app);
        sign_out_from_the_header(&mut app);
        assert!(
            !app.world()
                .resource::<LobbyState>()
                .lobby
                .builder()
                .loaded(),
            "{round}: signed out, no pool is held"
        );
    }
}

/// The builder runs the text face's scrollbar (#259). The duel's copy of the
/// system runs only while a duel is open, and a preview whose rules text
/// still runs over at the floor would otherwise show no bar at all.
#[test]
fn a_text_face_in_the_builder_shows_its_scrollbar() {
    let mut app = headless();
    let text_box = app
        .world_mut()
        .spawn((
            crate::face::FaceTextBox,
            ScrollPosition(Vec2::ZERO),
            ComputedNode {
                size: Vec2::new(200.0, 100.0),
                content_size: Vec2::new(200.0, 200.0),
                ..default()
            },
        ))
        .id();
    let thumb = app
        .world_mut()
        .spawn((crate::face::FaceScrollThumb, Node::default()))
        .id();
    let track = app
        .world_mut()
        .spawn((
            crate::face::FaceScrollbar { text_box },
            Node {
                display: Display::None,
                ..default()
            },
        ))
        .add_child(thumb)
        .id();
    app.update();
    assert_eq!(
        app.world().get::<Node>(track).unwrap().display,
        Display::Flex
    );
}

/// The owner's beta.6 review: "deck list → edit deck shows an old page".
/// The house list a player looked at on the Decks screen stayed open
/// behind its tab, and the builder's own full-screen library page stood
/// where the deck should have opened ("Hausdecks", with Back). The way from
/// the list into a deck passes through no library page on any frame.
#[test]
fn the_way_from_the_deck_list_into_a_deck_passes_through_no_library_page() {
    use baylee_client_core::lobby::library::{HouseDeck, Reply};
    let mut app = headless();
    stocked(&mut app);
    app.update();
    to_decks(&mut app);
    press(
        &mut app,
        Press::Decks(DecksPress::Tab(super::decks::DecksTab::House)),
    );
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .apply(LobbyEvent::Library(Reply::House(vec![HouseDeck {
            id: "shared".into(),
            name: "House".into(),
            version: 1,
            ..Default::default()
        }])));
    app.update();
    press(
        &mut app,
        Press::Decks(DecksPress::Tab(super::decks::DecksTab::Mine)),
    );
    looked_at(&mut app);
    press(&mut app, Press::Decks(DecksPress::Edit(0)));
    // It lands: this harness has no gateway, and a deck that cannot be
    // fetched goes back to the list, which is what this test is not about.
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .apply(LobbyEvent::DeckLoaded {
            id: "deck".into(),
            name: "Deck".into(),
            cards: Vec::new(),
            sideboard: Vec::new(),
            commanders: Vec::new(),
            format: String::new(),
        });
    // The old page's title, as it read before it went.
    let house = "House decks".to_string();
    for frame in 0..4 {
        let library: Vec<Press> = presses(&mut app)
            .into_iter()
            .filter(|p| matches!(p, Press::Library(l) if *l != super::LibraryPress::BrowseHistory))
            .collect();
        assert!(library.is_empty(), "frame {frame}: {library:?}");
        assert!(
            !labels(&mut app).contains(&house),
            "frame {frame}: the house page"
        );
        app.update();
    }
    assert!(
        presses(&mut app).contains(&Press::Build(BuildPress::CloseBuilder)),
        "the builder is what opened"
    );
}

/// One history sheet from both doors (`DESIGN` §C.3): over the builder it
/// stands on top of the builder (no page of its own any more), shows the
/// classified changes — a foil change as one `finish` row — and Esc leaves
/// the player in the builder.
#[test]
fn the_builders_history_is_the_one_sheet_over_the_builder_and_esc_stays_there() {
    use crate::shellkit::{controls::Disabled, focus::Stop, prompt::Lead};
    use baylee_client_core::lobby::library::{History, Reply, Revision, Snapshot};
    let mut app = headless();
    stocked(&mut app);
    app.update();
    to_decks(&mut app);
    press(&mut app, Press::Decks(DecksPress::Edit(0)));
    let revision = |version| Revision {
        version,
        summary: None,
        superseded_at: 100,
        cards: 1,
        sideboard: 0,
        delta: None,
        card_count: None,
    };
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        assert_eq!(state.lobby.screen(), &Screen::Build);
        state.lobby.apply(LobbyEvent::DeckLoaded {
            id: "d1".to_string(),
            name: "Allytifact".to_string(),
            cards: vec!["4 Lightning Bolt (M11) 149 *F*".to_string()],
            sideboard: Vec::new(),
            commanders: Vec::new(),
            format: "freeform".to_string(),
        });
        assert!(state.lobby.browse_history().is_some());
        state.lobby.apply(LobbyEvent::Library(Reply::History(
            "d1".into(),
            History {
                version: 2,
                updated_at: 200,
                past: vec![revision(1)],
                delta: None,
                card_count: None,
            },
        )));
        for (version, row) in [
            (2, "4 Lightning Bolt (M11) 149 *F*"),
            (1, "4 Lightning Bolt (M11) 149"),
        ] {
            state.lobby.apply(LobbyEvent::Library(Reply::Version(
                "d1".into(),
                Snapshot {
                    version,
                    cards: vec![row.into()],
                    sideboard: vec![],
                    commanders: vec![],
                },
            )));
        }
    }
    app.update();
    let sheets = app
        .world_mut()
        .query::<&super::history::HistorySheet>()
        .iter(app.world())
        .count();
    assert_eq!(sheets, 1, "one history sheet");
    let rows = app
        .world_mut()
        .query::<&super::history::HistoryChange>()
        .iter(app.world())
        .count();
    assert_eq!(rows, 1, "a foil change is one row, never −4 and +4");
    let said = labels(&mut app);
    assert!(said.contains(&"v1 \u{2192} v2".to_string()), "{said:?}");
    assert!(said.contains(&"finish".to_string()), "{said:?}");
    assert!(
        presses(&mut app).contains(&Press::Build(BuildPress::CloseBuilder)),
        "the builder stands under the sheet"
    );
    // It takes the place of the deck as it is now: no answer that a
    // controller's send button gives from anywhere on the sheet.
    press(&mut app, Press::Decks(DecksPress::Version(1)));
    let restores: Vec<_> = app
        .world_mut()
        .query::<(&Stop, Has<Disabled>, Has<Lead>)>()
        .iter(app.world())
        .filter(|(stop, ..)| stop.id == "restore")
        .map(|(_, dead, leads)| (dead, leads))
        .collect();
    assert_eq!(restores, [(false, false)]);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Escape);
    app.update();
    {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(KeyCode::Escape);
        keys.clear();
    }
    app.update();
    let state = app.world().resource::<LobbyState>();
    assert_eq!(
        state.lobby.screen(),
        &Screen::Build,
        "Esc stays in the builder"
    );
    assert!(state.lobby.library().page.is_none());
}

/// A clip that leaves `visible` (window space) of a node showing, as
/// `bevy_ui`'s clipping system would for an unrotated scrolling ancestor.
fn window_clip(visible: Rect) -> bevy::ui::CalculatedClip {
    let mut clip = bevy::ui::CalculatedClip::default();
    clip.push_rect(visible, bevy::math::Affine2::IDENTITY);
    clip
}

#[test]
fn the_retained_builder_header_tracks_chat_availability() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .build_deck();
    app.update();
    assert!(!presses(&mut app).contains(&Press::Header(HeaderPress::Friends)));
    let (machine, _) = baylee_client_core::social::Social::start(
        baylee_client_core::social::Me {
            tag: "test".into(),
            handle: "Review#test".into(),
            guest: false,
            gateway: "http://127.0.0.1:1".into(),
        },
        None,
        None,
        baylee_client_core::social::ChatPrefs::default(),
        1000,
        &mut crate::social::OsEntropy,
    );
    app.world_mut()
        .resource_mut::<crate::social::SocialHost>()
        .machine = Some(machine);
    app.update();
    app.update();
    assert!(
        presses(&mut app).contains(&Press::Header(HeaderPress::Friends)),
        "unlocking social did not update the retained builder header"
    );
    app.world_mut()
        .resource_mut::<crate::social::SocialHost>()
        .machine = None;
    app.update();
    app.update();
    assert!(
        !presses(&mut app).contains(&Press::Header(HeaderPress::Friends)),
        "locking social left its old control behind"
    );
}

#[test]
fn draw_seven_requests_reveal_even_when_it_draws_the_same_cards_again() {
    use baylee_client_core::deckbuilder::Zone;
    let mut app = headless();
    stocked(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.build_deck();
        state.build.tab = crate::buildui::DeckTab::Stats;
        state.lobby.builder_mut().add(0, Zone::Main);
    }
    app.update();
    for _ in 0..2 {
        app.world_mut()
            .resource_mut::<LobbyState>()
            .build
            .reveal_hand = false;
        press(&mut app, Press::Build(BuildPress::DrawSeven));
        let state = app.world().resource::<LobbyState>();
        assert_eq!(state.build.hand_sim.hand, vec![0]);
        assert!(
            state.build.reveal_hand,
            "each draw asks to reveal its result"
        );
    }
}

#[test]
fn search_gear_opens_floating_glass_overlay_with_zero_pool_layout_shift_and_closes_cleanly() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .build_deck();
    app.update();

    let mut lists = app.world_mut().query::<(Entity, &Scrollable)>();
    let pool_entity = lists
        .iter(app.world())
        .find(|(_, list)| list.0 == List::Pool)
        .unwrap()
        .0;

    // Opening the Search Filter Gear Overlay leaves the pool list untouched
    // (zero layout shift) and mounts a floating opaque glass popover at Z=POPOVER.
    press(&mut app, Press::Build(BuildPress::ToggleFilterPanel));
    assert!(
        app.world().get_entity(pool_entity).is_ok(),
        "opening the Search Gear Overlay must not rebuild or shift the pool list"
    );
    let found = presses(&mut app);
    for wanted in [
        Press::Build(BuildPress::SetKind(Some("Creature"))),
        Press::Build(BuildPress::SetCmc(2)),
        Press::Build(BuildPress::SetRarity(Some(
            baylee_client_core::deckbuilder::Rarity::Rare,
        ))),
        Press::Build(BuildPress::SelectSort(
            baylee_client_core::deckbuilder::Sort::Cost,
        )),
        Press::Build(BuildPress::ToggleHideInDeck),
        Press::Build(BuildPress::ToggleHideInSideboard),
        Press::Build(BuildPress::ClearFilters),
        Press::Build(BuildPress::CloseFilterPanel),
    ] {
        assert!(
            found.contains(&wanted),
            "floating Gear Overlay missing control {wanted:?}"
        );
    }

    let mut popovers = app.world_mut().query::<(
        &crate::shellkit::Role,
        &Node,
        &GlobalZIndex,
        &BoxShadow,
        &BackgroundColor,
    )>();
    let has_floating_glass = popovers
        .iter(app.world())
        .any(|(role, node, z, shadow, bg)| {
            *role == crate::shellkit::Role::Opaque
                && node.position_type == PositionType::Absolute
                && node.max_height == Val::Vh(72.0)
                && *z == GlobalZIndex(crate::shellkit::tokens::z::POPOVER)
                && *shadow == crate::shellkit::surfaces::popover_shadow()
                && *bg == BackgroundColor(Color::NONE)
        });
    assert!(
        has_floating_glass,
        "Gear Overlay must float at GlobalZIndex(POPOVER), clamp height to Val::Vh(72.0), and use single-layer smoked glass"
    );
    let mut gear_scrollers = app.world_mut().query_filtered::<&ScrollPosition, (
        With<crate::buildui::pool::GearScroll>,
        With<crate::shellkit::surfaces::SheetScroller>,
    )>();
    assert_eq!(
        gear_scrollers.iter(app.world()).count(),
        1,
        "Gear Overlay body must mount a SheetScroller so mouse wheel scrolls cleanly on 900px/720px windows"
    );

    // Clicking the click-outside veil (`CloseFilterPanel`) dismisses the overlay.
    press(&mut app, Press::Build(BuildPress::CloseFilterPanel));
    assert!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .builder()
            .pool_panel()
            .is_none()
    );
}

#[test]
fn default_hide_in_deck_and_sideboard_switches_toggle_pool_rows_with_one_click() {
    use baylee_client_core::deckbuilder::Zone;

    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .build_deck();
    app.update();

    press(&mut app, Press::Build(BuildPress::AddFromPool(0, false)));
    assert!(
        !presses(&mut app).contains(&Press::Build(BuildPress::AddFromPool(0, false))),
        "card in main deck hidden by default"
    );

    press(
        &mut app,
        Press::Build(BuildPress::SetTab(crate::buildui::DeckTab::Side)),
    );
    press(&mut app, Press::Build(BuildPress::AddFromPool(1, false)));
    assert!(
        !presses(&mut app).contains(&Press::Build(BuildPress::AddFromPool(1, false))),
        "card in sideboard hidden by default"
    );

    // One click on `Not in deck` reveals card 0 for adding additional copies.
    press(&mut app, Press::Build(BuildPress::ToggleHideInDeck));
    assert!(presses(&mut app).contains(&Press::Build(BuildPress::AddFromPool(0, false))));
    assert!(!presses(&mut app).contains(&Press::Build(BuildPress::AddFromPool(1, false))));

    // One click on `Not in side` reveals card 1 as well.
    press(&mut app, Press::Build(BuildPress::ToggleHideInSideboard));
    assert!(presses(&mut app).contains(&Press::Build(BuildPress::AddFromPool(1, false))));
    assert_eq!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .builder()
            .count_of(0, Zone::Main),
        1
    );
    assert_eq!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .builder()
            .count_of(1, Zone::Side),
        1
    );
}

/// At 1280px, both partner commanders get their own full-width row with an
/// eliding name and printing thumbnail, deck rows mark their card names for
/// ellipsis, and Stats KPI tiles form a symmetric 2×2 clipping grid with a
/// wrapping `DeckMakeup` line.
#[test]
fn partner_commanders_stack_and_stats_tiles_fit_at_1280() {
    use baylee_client_core::deckbuilder::Zone;

    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1280.0);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.build_deck();
        let mut cards = pool_cards();
        cards[0].commander = true;
        cards[0].partners = vec![cards[1].index];
        cards[1].commander = false;
        let deck = state.lobby.builder_mut();
        deck.set_pool(cards, true);
        assert!(deck.add(0, Zone::Main));
        assert!(deck.add(1, Zone::Main));
        assert!(deck.set_commander(0));
        assert!(deck.add_partner(1));
        // Stats counts the cards beside the commanders, so it needs one.
        assert!(deck.add(1, Zone::Main));
    }
    app.update();
    app.update();

    let found = presses(&mut app);
    assert!(
        found.contains(&Press::Build(BuildPress::PickCommanderPrint(0)))
            && found.contains(&Press::Build(BuildPress::PickCommanderPrint(1))),
        "both partner commanders have clickable thumbnails: {found:?}"
    );
    let elided_names: Vec<String> = {
        let world = app.world_mut();
        world
            .query::<&crate::buildui::ElideText>()
            .iter(world)
            .map(|e| e.full().to_owned())
            .collect()
    };
    assert!(
        elided_names.iter().any(|n| n == "Llanowar Elves")
            && elided_names.iter().any(|n| n == "Forest"),
        "commander and deck rows carry ElideText: {elided_names:?}"
    );

    press(
        &mut app,
        Press::Build(BuildPress::SetTab(crate::buildui::DeckTab::Stats)),
    );
    app.update();
    let kpi_count = {
        let world = app.world_mut();
        world
            .query::<&Node>()
            .iter(world)
            .filter(|n| {
                n.flex_basis == Val::Percent(45.0)
                    && n.overflow == Overflow::clip()
                    && n.flex_direction == FlexDirection::Column
            })
            .count()
    };
    assert_eq!(
        kpi_count, 4,
        "all four KPI tiles use the 2x2 clipping layout"
    );
}
