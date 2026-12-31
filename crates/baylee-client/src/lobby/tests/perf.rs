//! What the lobby rebuilds, and what it must not (§10 of the shell design).
//!
//! A rebuild despawns and respawns every node on the screen, so it is
//! counted (`UiRebuilds`, read live by `devctl`'s `/state.ui_rebuilds`) and
//! held to: nothing for a press that changes nothing, nothing for a caret
//! that moves, no veil over a list that is only being read again.

#[allow(clippy::wildcard_imports)]
use super::*;

fn rebuilt(app: &App) -> u64 {
    app.world().resource::<UiRebuilds>().total
}

#[test]
fn the_first_frame_runs_the_already_built_lobby_schedules() {
    let mut app = before_first_frame();
    app.finish();
    app.cleanup();
    assert!(app.get_schedule(Update).unwrap().systems().is_ok());
    assert!(app.get_schedule(PostUpdate).unwrap().systems().is_ok());
    assert_eq!(rebuilt(&app), 0);
    app.update();
    assert_eq!(rebuilt(&app), 1);
}

/// The lobby signed in with a deck, on the table screen, drawn.
fn signed_in() -> App {
    let mut app = headless();
    stocked(&mut app);
    for _ in 0..3 {
        app.update();
    }
    assert_eq!(
        app.world().resource::<LobbyState>().lobby.screen(),
        &Screen::Table
    );
    app
}

#[test]
fn gateway_entry_refreshes_visible_tables_but_ignores_duplicate_pages() {
    let mut app = signed_in();
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.hub = Hub::Gateways;
        state.lobby.apply(LobbyEvent::Games(GameListing::default()));
        assert!(state.showing_play());
    }
    app.update();
    let feed = |app: &mut App, listing| {
        app.world()
            .resource::<Mailbox>()
            .0
            .lock()
            .unwrap()
            .push(Reply::Event(LobbyEvent::Games(listing)));
        app.update();
    };
    let page = || {
        GameListing::of(vec![GameSummary {
            id: "new-room".into(),
            name: "Visible through Central".into(),
            state: "waiting".into(),
            seats: vec![GameSeat::default()],
            ..default()
        }])
    };
    feed(&mut app, page());
    assert!(labels(&mut app).contains(&"Visible through Central".to_owned()));
    // Let the first room's change to the discovery controls settle before
    // measuring an otherwise identical refresh.
    settle(&mut app);
    app.update();
    assert_eq!(
        app.world().resource::<LobbyState>().lobby.games(),
        page().games
    );
    let count = rebuilt(&app);
    feed(&mut app, page());
    assert_eq!(rebuilt(&app), count);
    feed(&mut app, GameListing::default());
    assert!(!labels(&mut app).contains(&"Visible through Central".to_owned()));
}

#[test]
fn scrolling_busy_rooms_retains_the_viewport_and_overlapping_table_rows() {
    use super::super::play::discovery::TableCard;
    let mut app = signed_in();
    let games = (0..60)
        .map(|index| GameSummary {
            id: index.to_string(),
            name: format!("Room {index:02}"),
            state: "waiting".into(),
            seats: vec![GameSeat::default()],
            ..default()
        })
        .collect();
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .apply(LobbyEvent::Games(GameListing::of(games)));
    app.update();
    let before = rebuilt(&app);
    let world = app.world_mut();
    let list = world
        .query::<(Entity, &Scrollable)>()
        .iter(world)
        .find(|(_, kind)| kind.0 == List::Games)
        .unwrap()
        .0;
    let rows = |world: &World| {
        world
            .get::<Children>(list)
            .expect("same viewport")
            .iter()
            .filter(|&e| world.get::<TableCard>(e).is_some())
            .collect::<Vec<_>>()
    };
    let top = rows(world);
    assert_eq!(top.len(), 24);
    let Val::Px(height) = world.get::<Node>(top[0]).unwrap().height else {
        panic!("fixed height")
    };
    let Val::Px(gap) = world.get::<Node>(list).unwrap().row_gap else {
        panic!("fixed gap")
    };
    let pitch = height + gap;
    let scroll = |app: &mut App, y: f32| {
        app.world_mut().get_mut::<ScrollPosition>(list).unwrap().y = y;
        app.world_mut()
            .resource_mut::<Scrolled>()
            .set(List::Games, y);
        app.update();
        assert_eq!(rebuilt(app), before);
        let current = rows(app.world());
        assert_eq!(current.len(), 24);
        current
    };
    // Four rows of overscan. Moving eight pitches should replace only four.
    let down = scroll(&mut app, pitch * 8.);
    assert_eq!(down[..20], top[4..]);
    let up = scroll(&mut app, pitch * 6.);
    assert_eq!(up[2..], down[..22]);
    let end = scroll(&mut app, pitch * 54.);
    assert!(end.iter().all(|row| !up.contains(row)));
    assert!(
        labels(&mut app)
            .iter()
            .any(|label| label.contains("Room 59"))
    );
    assert_eq!(scroll(&mut app, pitch * 55.), end);
    scroll(&mut app, 0.);
    assert!(
        labels(&mut app)
            .iter()
            .any(|label| label.contains("Room 00"))
    );

    // A feed marked as background must not leave the old row indices
    // attached to a changed page, even if it still has the same length.
    for (count, y, expected) in [(60, pitch, "Room 59"), (1, pitch * 8., "Room 00")] {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let mut games = state.lobby.games().to_vec();
        games.reverse();
        games.truncate(count);
        state
            .bypass_change_detection()
            .lobby
            .apply(LobbyEvent::Games(GameListing::of(games)));
        app.world_mut()
            .resource_mut::<Scrolled>()
            .set(List::Games, y);
        let old = rebuilt(&app);
        app.update();
        assert_eq!(rebuilt(&app), old + 1);
        assert!(labels(&mut app).contains(&expected.to_owned()));
    }
}

/// Taps an entity of the test's own carrying `press`, so a press can be
/// tried whether or not this screen happens to draw it.
fn tap_press(app: &mut App, press: Press) {
    let entity = app.world_mut().spawn(press).id();
    tap(app, entity);
    app.update();
    app.world_mut().entity_mut(entity).despawn();
}

/// §10 #1: every write a press makes is guarded, so a press that changes
/// nothing marks nothing — not the lobby's state, whose change rebuilds the
/// tree, and not the account's preferences, whose edit is also sent to the
/// gateway.
#[test]
fn a_press_that_changes_nothing_marks_nothing() {
    let mut app = signed_in();
    let (hub, lang) = {
        let state = app.world().resource::<LobbyState>();
        (state.hub, state.lobby.lang())
    };
    let (sky, sound, air) = {
        let prefs = app.world().resource::<crate::prefs::Prefs>().all();
        (prefs.sky, prefs.sound, prefs.atmosphere)
    };
    let quiet = [
        Press::Hub(HubPress::Tab(hub)),
        Press::Settings(SettingsPress::PickSky(sky)),
        Press::Settings(SettingsPress::PickSound(sound)),
        Press::Settings(SettingsPress::PickAtmosphere(air)),
        Press::Shared(SharedPress::PickLang(lang)),
        Press::Settings(SettingsPress::CloseSettings),
    ];
    for press in quiet {
        let state = app.world().resource_ref::<LobbyState>().last_changed();
        let prefs = app
            .world()
            .resource_ref::<crate::prefs::Prefs>()
            .last_changed();
        let before = rebuilt(&app);
        tap_press(&mut app, press);
        app.update();
        assert_eq!(
            app.world().resource_ref::<LobbyState>().last_changed(),
            state,
            "{press:?} marked the lobby changed"
        );
        assert_eq!(
            app.world()
                .resource_ref::<crate::prefs::Prefs>()
                .last_changed(),
            prefs,
            "{press:?} marked the preferences changed"
        );
        assert_eq!(rebuilt(&app), before, "{press:?} rebuilt the tree");
    }
    // And the count is not blind: a press that does change something is one
    // rebuild.
    let other = if hub == Hub::Play {
        Hub::Tables
    } else {
        Hub::Play
    };
    let before = rebuilt(&app);
    tap_press(&mut app, Press::Hub(HubPress::Tab(other)));
    assert_eq!(rebuilt(&app), before + 1, "a real change was not drawn");
}

/// §10 #3: an arrow key moves the caret and redraws its field's runs in
/// place; the rest of the screen is not rebuilt for it.
#[test]
fn a_moving_caret_redraws_its_field_and_nothing_else() {
    let mut app = signed_in();
    press(&mut app, Press::Shared(SharedPress::Focus(Field::Search)));
    {
        let mut messages = app.world_mut().resource_mut::<Messages<KeyboardInput>>();
        for ch in "abc".chars() {
            messages.write(typed(ch));
        }
    }
    app.update();
    app.update();
    let runs = |app: &mut App| {
        let mut query = app
            .world_mut()
            .query_filtered::<&Text, With<super::super::FieldRun>>();
        query
            .iter(app.world())
            .map(|t| t.0.clone())
            .collect::<Vec<_>>()
    };
    let typed_runs = runs(&mut app);
    assert_eq!(
        typed_runs,
        vec!["abc".to_string()],
        "the field holds what was typed"
    );
    let before = rebuilt(&app);
    {
        let mut messages = app.world_mut().resource_mut::<Messages<KeyboardInput>>();
        messages.write(pressed(KeyCode::ArrowLeft, Key::ArrowLeft));
    }
    app.update();
    app.update();
    assert_eq!(rebuilt(&app), before, "the caret rebuilt the screen");
    let mut moved = runs(&mut app);
    moved.sort();
    assert_eq!(
        moved,
        vec!["ab".to_string(), "c".to_string()],
        "the runs were not redrawn around the caret"
    );
    assert_eq!(
        app.world()
            .resource::<LobbyState>()
            .lobby
            .buffer(Field::Search)
            .cursor(),
        2
    );
}

/// §10 #7: re-reading the lists on screen raises no veil; the lists keep
/// standing until the answer replaces them.
#[test]
fn a_refresh_raises_no_veil() {
    let mut app = signed_in();
    // F5 / Ctrl+R (the shell key), the refresh Play no longer draws.
    tap_press(&mut app, Press::Hub(HubPress::Refresh));
    let state = app.world().resource::<LobbyState>();
    assert!(state.lobby.busy(), "the refresh went out");
    assert!(state.lobby.refreshing(), "it is a refresh");
    assert_eq!(
        app.world().resource::<crate::loading::Loading>().what(),
        None,
        "a veil stood over a list being read again"
    );
}

/// Idle frames rebuild nothing, with every resource the live client has
/// that the settings screen's systems read (the display trial, the
/// graphics in force): one of them taking `&mut` of the lobby each frame
/// rebuilt the tree every frame, and a click or a Tab then landed on an
/// entity already gone (WP5, measured live: 3 rebuilds in 3 frames).
#[test]
fn idle_frames_rebuild_nothing() {
    let mut app = signed_in();
    app.insert_resource(crate::quality::DisplayTrial::default())
        .insert_resource(crate::quality::InUse(
            baylee_client_core::graphics::Graphics::default(),
        ));
    for _ in 0..3 {
        app.update();
    }
    let before = rebuilt(&app);
    for _ in 0..5 {
        app.update();
    }
    assert_eq!(rebuilt(&app), before, "an idle frame rebuilt the tree");
}

/// An idle lobby writes no UI node per frame: no `Node`, no text, no image
/// (the header's logo takes its cut once, `sharpen_brand`); what moves at
/// rest is the world's material uniforms (Baylee's fireflies), never the
/// tree.
#[test]
fn an_idle_lobby_writes_no_ui_node() {
    #[derive(Resource, Default)]
    struct Wrote(usize);
    #[allow(clippy::type_complexity)]
    fn watch(
        nodes: Query<
            (),
            Or<(
                Changed<Node>,
                Changed<Text>,
                Changed<ImageNode>,
                Changed<BackgroundColor>,
            )>,
        >,
        mut wrote: ResMut<Wrote>,
    ) {
        wrote.0 += nodes.iter().count();
    }
    let mut app = signed_in();
    let cut = |n: u128| {
        Handle::<Image>::Uuid(
            bevy::asset::uuid::Uuid::from_u128(n),
            std::marker::PhantomData,
        )
    };
    app.insert_resource(crate::shellkit::header::BrandArt([cut(1), cut(2), cut(3)]))
        .insert_resource(crate::quality::DisplayTrial::default())
        .insert_resource(crate::quality::InUse(
            baylee_client_core::graphics::Graphics::default(),
        ))
        .init_resource::<Wrote>()
        .add_systems(Last, watch);
    for _ in 0..4 {
        app.update();
    }
    let marks = app
        .world_mut()
        .query_filtered::<&ImageNode, With<crate::shellkit::header::BrandMark>>()
        .iter(app.world())
        .filter(|image| image.color == Color::WHITE)
        .count();
    assert_eq!(marks, 1, "the logo took its cut");
    // The watcher sees writes: the frames that drew the tree made some.
    assert!(
        app.world().resource::<Wrote>().0 > 0,
        "the watcher saw nothing"
    );
    app.world_mut().resource_mut::<Wrote>().0 = 0;
    for _ in 0..5 {
        app.update();
    }
    assert_eq!(
        app.world().resource::<Wrote>().0,
        0,
        "an idle frame wrote a node"
    );
}

#[test]
fn menu_and_search_updates_preserve_the_header_subtree() {
    use super::super::header::{HeaderPress, RetainedHeader};
    let mut app = signed_in();
    let header = |app: &mut App| {
        let mut query = app
            .world_mut()
            .query::<(Entity, &RetainedHeader, &Children)>();
        let all: Vec<_> = query
            .iter(app.world())
            .map(|(entity, _, children)| (entity, children.to_vec()))
            .collect();
        assert_eq!(all.len(), 1, "exactly one attached header");
        all.into_iter().next().unwrap()
    };
    let before = header(&mut app);
    for press in [
        Press::Header(HeaderPress::Account),
        Press::Header(HeaderPress::CloseMenu),
        Press::Shared(SharedPress::Focus(Field::Search)),
    ] {
        tap_press(&mut app, press);
        assert_eq!(
            header(&mut app),
            before,
            "{press:?} replaced header or its children"
        );
    }
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .set_field(Field::Search, "table");
    app.update();
    assert_eq!(header(&mut app), before);
    tap_press(&mut app, Press::Shared(SharedPress::PickLang(Lang::De)));
    assert_ne!(
        header(&mut app).0,
        before.0,
        "translated navigation must be redrawn"
    );
    assert!(labels(&mut app).contains(&Phrase::ShellPlay.text(Lang::De).to_owned()));
}

#[test]
fn reconnecting_does_not_insert_a_strip_above_table_discovery() {
    let mut app = signed_in();
    app.world_mut().resource_mut::<LobbyState>().feed_down = true;
    app.update();
    let mut query = app
        .world_mut()
        .query_filtered::<(), With<crate::shellkit::header::SeatStrip>>();
    assert_eq!(query.iter(app.world()).count(), 0);
    assert!(
        app.world_mut()
            .query_filtered::<(), With<super::super::play::discovery::ListLoading>>()
            .iter(app.world())
            .count()
            > 0,
        "loading belongs to the list"
    );
}
