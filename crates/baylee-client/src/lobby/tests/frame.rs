//! What a window's width decides, and when the retained tree is rebuilt at all. `Frame::of` and `Metrics::of` answer without a window; above them a phone gives every target its 44 pixels, drops the gateway address it has no room for, folds the builder to one pane and its filter chips away, and crossing a breakpoint is a new layout rather than a resize. The other half is the tree's quiet life — merely taking `&mut LobbyState` marks it changed, so a frame in which nothing happened must leave the roots alone — and the 2D camera the lobby brings of its own. Which controls a screen offers is that screen's part; this one only asks whether the width reaches them.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;

#[test]
fn the_lobby_brings_its_own_camera() {
    let mut app = headless();
    let mut query = app
        .world_mut()
        .query_filtered::<Entity, (With<Camera>, With<LobbyScreen>)>();
    assert_eq!(query.iter(app.world()).count(), 1);
}

/// The retained tree is rebuilt from Bevy's change detection, and merely
/// taking `&mut` out of a `ResMut` marks it changed. A key handler that
/// reached for the lobby on every quiet frame therefore rebuilt the whole
/// screen sixty times a second — which is what this caught.
#[test]
fn a_quiet_frame_does_not_rebuild_the_tree() {
    let mut app = headless();
    let before = roots(&mut app);
    app.update();
    app.update();
    assert_eq!(roots(&mut app), before, "the retained tree survived");
}

#[test]
fn the_frame_follows_the_width() {
    assert_eq!(Frame::of(390.0), Frame::Compact, "a phone held upright");
    assert_eq!(Frame::of(759.0), Frame::Compact);
    assert_eq!(Frame::of(760.0), Frame::Narrow);
    assert_eq!(
        Frame::of(1024.0),
        Frame::Narrow,
        "a tablet, or a half window"
    );
    assert_eq!(Frame::of(1180.0), Frame::Wide);
    assert_eq!(Frame::of(2560.0), Frame::Wide);
}

#[test]
fn a_finger_gets_a_target_it_can_hit() {
    for width in [360.0_f32, 400.0, 700.0, 900.0, 1400.0] {
        let metrics = Metrics::of(width);
        assert!(
            metrics.tap >= 38.0,
            "{width} gave a {}px target",
            metrics.tap
        );
    }
    assert!(
        Metrics::of(390.0).tap >= 44.0,
        "a touch screen needs the full 44"
    );
    assert!(Metrics::of(390.0).stacked(), "a phone has one column");
    assert!(!Metrics::of(1400.0).stacked(), "a desktop has two");
}

#[test]
fn a_phone_drops_what_it_has_no_room_for() {
    let mut app = headless();
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.apply(LobbyEvent::LoggedIn {
            token: "tok".to_string(),
            username: None,
        });
        // A real address: `headless` empties it so the startup probe reaches
        // nothing, and an empty one would make the assertions below match any
        // empty label on the screen rather than this one.
        state.gateway = "http://gw.example:28766".to_string();
    }
    sized(&mut app, 1400.0);
    app.update();
    let wide = labels(&mut app);
    sized(&mut app, 390.0);
    app.update();
    let narrow = labels(&mut app);

    let gateway = app.world().resource::<LobbyState>().gateway.clone();
    assert!(
        !wide.contains(&gateway),
        "connection details stay in their popover"
    );
    assert!(
        !narrow.contains(&gateway),
        "a phone does not, and the address is reassurance rather than \
         information"
    );
    assert!(
        narrow
            .iter()
            .any(|l| l.eq_ignore_ascii_case(Phrase::RankedModeEntry.text(Lang::En))),
        "everything that matters is still there: {narrow:?}"
    );
    press(
        &mut app,
        Press::Header(super::super::header::HeaderPress::Gateway),
    );
    app.update();
    assert!(
        labels(&mut app).contains(&gateway),
        "a phone can still inspect its connection"
    );
}

#[test]
fn crossing_a_breakpoint_rebuilds_the_tree() {
    let mut app = headless();
    sized(&mut app, 1400.0);
    app.update();
    let wide = roots(&mut app);
    app.update();
    assert_eq!(roots(&mut app), wide, "the same frame keeps its tree");
    sized(&mut app, 390.0);
    app.update();
    assert_ne!(
        roots(&mut app),
        wide,
        "a different frame is a different layout, not a resize"
    );
}

/// A narrow window shows one pane at a time, with a tab bar to the others
/// (§7: "960: one column, bottom tab bar Pool · Deck n · Stats"); the rail's
/// filters are behind Filters.
#[test]
fn a_narrow_window_shows_one_pane_of_the_builder_at_a_time() {
    use crate::buildui::{DeckTab, Pane};
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 390.0);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .build_deck();
    app.update();
    let cards = presses(&mut app);
    assert!(
        cards.contains(&Press::Build(BuildPress::AddFromPool(0, false))),
        "the pool is showing"
    );
    assert!(
        !cards.contains(&Press::Build(BuildPress::SetTab(DeckTab::Side))),
        "and the deck is not: {cards:?}"
    );
    assert!(
        cards.contains(&Press::Build(BuildPress::SetPane(Pane::Deck))),
        "with a way over"
    );
    assert!(
        !cards.contains(&Press::Build(BuildPress::SetKind(Some("Creature")))),
        "{cards:?}"
    );
    assert!(
        cards.contains(&Press::Build(BuildPress::ToggleRail)),
        "but reachable"
    );
    app.world_mut().resource_mut::<LobbyState>().build.rail = true;
    app.update();
    assert!(
        presses(&mut app).contains(&Press::Build(BuildPress::SetKind(Some("Creature")))),
        "unfolded, every filter is there"
    );
    app.world_mut().resource_mut::<LobbyState>().build.rail = false;

    app.world_mut().resource_mut::<LobbyState>().build.pane = Pane::Deck;
    app.update();
    let list = presses(&mut app);
    assert!(
        list.contains(&Press::Build(BuildPress::SetTab(DeckTab::Side))),
        "{list:?}"
    );
    assert!(
        !list.contains(&Press::Build(BuildPress::AddFromPool(0, false))),
        "{list:?}"
    );

    // Both halves are reachable on a desktop at once.
    sized(&mut app, 1400.0);
    app.update();
    let both = presses(&mut app);
    assert!(
        both.contains(&Press::Build(BuildPress::AddFromPool(0, false)))
            && both.contains(&Press::Build(BuildPress::SetTab(DeckTab::Side)))
    );
}

#[test]
fn issue_186_the_house_tab_offers_copies_and_never_an_edit_on_every_frame() {
    use client_core::lobby::library::{HouseDeck, Reply};
    let mut app = headless();
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.apply(LobbyEvent::LoggedIn {
            token: "test".into(),
            username: None,
        });
        state.lobby.apply(LobbyEvent::Games(GameListing::default()));
        state.lobby.browse_house();
        state
            .lobby
            .apply(LobbyEvent::Library(Reply::House(vec![HouseDeck {
                id: "h1".into(),
                name: "Starter".into(),
                format: "commander".into(),
                description: String::new(),
                version: 1,
                cards: 70,
                sideboard: 0,
                commanders: vec!["Aang and Katara".into()],
                ..Default::default()
            }])));
    }
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.read_book(Chapter::Decks);
        state.decks.tab = super::decks::DecksTab::House;
    }
    for width in [390.0, 900.0, 1400.0] {
        sized(&mut app, width);
        app.update();
        let controls = presses(&mut app);
        for wanted in [
            Press::Decks(DecksPress::Tab(super::decks::DecksTab::Mine)),
            Press::Decks(DecksPress::Preview(0)),
            Press::Decks(DecksPress::Add(0)),
        ] {
            assert!(controls.contains(&wanted), "{wanted:?} missing at {width}");
        }
        assert!(!controls.iter().any(|p| matches!(
            p,
            Press::Decks(DecksPress::Edit(_) | DecksPress::Delete(_))
                | Press::Build(BuildPress::SaveDeck)
        )));
        let before = roots(&mut app);
        app.update();
        assert_eq!(
            roots(&mut app),
            before,
            "an idle shelf must retain its tree"
        );
    }
    press(
        &mut app,
        Press::Decks(DecksPress::Tab(super::decks::DecksTab::Mine)),
    );
    assert_eq!(
        app.world().resource::<LobbyState>().decks.tab,
        super::decks::DecksTab::Mine
    );
}

/// Small desktop windows retain the supported layout and scale its UI,
/// rather than hiding controls behind the old phone-only pane switches.
#[test]
fn the_desktop_canvas_floor_preserves_the_tree_and_its_controls() {
    let mut app = headless();
    app.init_resource::<UiScale>()
        .add_systems(PreUpdate, crate::hud::scale::follow_the_window);
    sized(&mut app, 1280.0);
    {
        let mut query = app.world_mut().query::<&mut Window>();
        query
            .single_mut(app.world_mut())
            .unwrap()
            .resolution
            .set(1280.0, 720.0);
    }
    app.update();
    app.update();
    let full_roots = roots(&mut app);
    let full_controls = presses(&mut app);
    for (width, height, factor) in [
        (960.0, 540.0, 0.75),
        (640.0, 360.0, 0.5),
        (1280.0, 720.0, 1.0),
    ] {
        {
            let mut query = app.world_mut().query::<&mut Window>();
            query
                .single_mut(app.world_mut())
                .unwrap()
                .resolution
                .set(width, height);
        }
        app.update();
        app.update();
        assert!((app.world().resource::<UiScale>().0 - factor).abs() < 1e-6);
        assert_eq!(
            roots(&mut app),
            full_roots,
            "same layout, no tree churn at {width}"
        );
        assert_eq!(
            presses(&mut app),
            full_controls,
            "all controls remain at {width}"
        );
    }
}

/// Filtered or searched-empty views on both My decks and House decks render a
/// centered `shellkit::states::empty` block with a Reset filters action and
/// never leave the redundant "+ New deck" grid tile behind.
#[test]
fn decks_filtered_empty_shows_centered_empty_state_without_new_deck_tile() {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    to_decks(&mut app);

    let new_before = presses(&mut app)
        .into_iter()
        .filter(|p| *p == Press::Decks(DecksPress::NewDeck))
        .count();
    assert_eq!(
        new_before, 2,
        "unfiltered My decks has both toolbar button and grid tile"
    );

    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .set_field(Field::DeckSearch, "zzzznomatch");
    app.update();
    app.update();

    let found = presses(&mut app);
    let new_after = found
        .iter()
        .filter(|p| **p == Press::Decks(DecksPress::NewDeck))
        .count();
    assert_eq!(
        new_after, 1,
        "filtered-empty My decks hides the redundant grid tile and keeps only the toolbar button"
    );
    assert!(found.contains(&Press::Decks(DecksPress::ClearFilters)));
    let centered_empty = {
        let world = app.world_mut();
        world
            .query::<(&Text, &TextLayout)>()
            .iter(world)
            .any(|(t, l)| t.0.contains("zzzznomatch") && l.justify == Justify::Center)
    };
    assert!(centered_empty, "My decks empty state is centered");

    // House decks filtered-empty shows the same centered empty state.
    {
        use client_core::lobby::library::{HouseDeck, Reply};
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.decks.tab = super::decks::DecksTab::House;
        state.lobby.browse_house();
        state
            .lobby
            .apply(LobbyEvent::Library(Reply::House(vec![HouseDeck {
                id: "h1".into(),
                name: "Starter".into(),
                format: "commander".into(),
                description: String::new(),
                version: 1,
                cards: 70,
                sideboard: 0,
                commanders: vec!["Aang and Katara".into()],
                ..Default::default()
            }])));
    }
    app.update();
    app.update();
    let centered_house = {
        let world = app.world_mut();
        world
            .query::<(&Text, &TextLayout)>()
            .iter(world)
            .any(|(t, l)| t.0.contains("zzzznomatch") && l.justify == Justify::Center)
    };
    assert!(centered_house, "House decks empty state is centered");
    assert!(presses(&mut app).contains(&Press::Decks(DecksPress::ClearFilters)));

    // Resetting clears both the search field and the empty state.
    press(&mut app, Press::Decks(DecksPress::ClearFilters));
    assert!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .field(Field::DeckSearch)
            .is_empty()
    );
}
