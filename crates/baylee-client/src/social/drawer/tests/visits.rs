use super::*;
use crate::lobby::{ChatJoins, LobbyState};
use baylee_client_core::lobby::{GameListing, GameSeat, GameSummary, LobbyEvent, SeatKind};
use baylee_protocol::social::{Down, Friend, Person, Presence, Snapshot};
use bevy::ecs::system::RunSystemOnce;

const TAG: &str = "002a";

fn room(id: &str) -> Place {
    Place::Room {
        game: Some(id.into()),
        name: "Friday".into(),
        seats: 2,
        taken: 1,
        locked: false,
    }
}

fn playing() -> Place {
    Place::Playing {
        game: Some("g".into()),
        name: "Friday".into(),
        seats: 2,
        running_secs: 5,
    }
}

fn report(app: &mut App, place: Place, status: Shown) {
    let friend = Friend {
        person: Person {
            tag: TAG.into(),
            handle: "Bob#002a".into(),
            guest: false,
        },
        since: 1,
        presence: Presence {
            status,
            place: Some(place),
        },
    };
    let mut host = app.world_mut().resource_mut::<SocialHost>();
    host.machine.as_mut().unwrap().on_frame(
        Down::Snapshot(Snapshot {
            friends: vec![friend],
            ..default()
        }),
        1_100,
        &mut crate::social::OsEntropy,
    );
}

fn menu(place: Place) -> App {
    let mut app = app_with_machine();
    app.init_resource::<DrawerMenuAt>()
        .init_resource::<LobbyState>()
        .init_resource::<ChatJoins>()
        .add_systems(Update, sync_context_menu.after(presses));
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .apply(LobbyEvent::LoggedIn {
            token: "synthetic".into(),
            username: None,
        });
    // Login is busy until the first listing arrives, even on an empty page.
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .apply(LobbyEvent::Games(GameListing::of(vec![])));
    app.world_mut().resource_mut::<SocialHost>().session = Some(crate::social::Session {
        gateway: "https://example.test".into(),
        handle: "Alice#AB12".into(),
        tag: "AB12".into(),
        token: "synthetic".into(),
        guest: false,
    });
    let mut ui = app.world_mut().resource_mut::<ChatUi>();
    ui.drawer = true;
    ui.drawer_menu = Some(TAG.into());
    report(&mut app, place, Shown::Online);
    app
}

fn table() -> GameSummary {
    GameSummary {
        id: "g".into(),
        state: "waiting".into(),
        seats: vec![
            GameSeat {
                taken: true,
                ..default()
            },
            GameSeat {
                seat: 1,
                ..default()
            },
        ],
        ..default()
    }
}

fn list(app: &mut App, game: GameSummary) {
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .apply(LobbyEvent::Games(GameListing::of(vec![game])));
}

fn button(app: &mut App) -> Option<(Entity, Visit)> {
    app.update();
    let world = app.world_mut();
    let mut query = world.query::<(Entity, &DrawerPress)>();
    let mut visits = query.iter(world).filter_map(|(id, press)| match press {
        DrawerPress::Visit(visit) => Some((id, visit.clone())),
        _ => None,
    });
    let visit = visits.next();
    assert!(visits.next().is_none());
    visit
}

fn click(app: &mut App, id: Entity) {
    testing::click(app, id);
    assert_eq!(app.world().resource::<testing::Activations>().0, [id]);
    app.world_mut().run_system_once(asks).unwrap();
}

#[test]
fn a_friend_opens_the_first_free_chair_through_the_lobby() {
    let mut app = menu(room("g"));
    list(&mut app, table());
    let (id, visit) = button(&mut app).unwrap();
    assert_eq!(visit.label(), ChatPhrase::JoinFriendTable);
    click(&mut app, id);
    assert_eq!(
        app.world().resource::<ChatJoins>().0,
        [crate::lobby::ChatJoin::Table(
            "g".to_owned(),
            baylee_client_core::social::Door::Open
        )]
    );
}

#[test]
fn ranked_friend_watch_names_the_format_and_uses_a_named_visit_without_a_listing() {
    let place = Place::Playing {
        game: Some("g".into()),
        name: baylee_protocol::social::ranked_table("standard")
            .unwrap()
            .into(),
        seats: 2,
        running_secs: 0,
    };
    let words = place_words(Shown::Online, Some(&place), Lang::En);
    assert!(words.contains("Ranked") && words.contains("Standard"));
    let mut app = menu(place);
    let (id, visit) = button(&mut app).unwrap();
    assert_eq!(visit.label(), ChatPhrase::WatchFriendGame);
    click(&mut app, id);
    let state = app.world().resource::<LobbyState>();
    let visit = state.friend_visit.as_ref().unwrap();
    assert!(visit.player.ranked && visit.named);
    assert!(state.lobby.table().unwrap().watching());
}

#[test]
fn an_open_menu_tracks_the_start_and_spectator_permission() {
    let mut app = menu(room("g"));
    list(&mut app, table());
    assert!(button(&mut app).is_some());
    report(&mut app, playing(), Shown::Away);
    let mut game = table();
    game.state = "playing".into();
    list(&mut app, game.clone());
    assert!(button(&mut app).is_none());
    game.spectators_allowed = true;
    list(&mut app, game);
    let (id, visit) = button(&mut app).unwrap();
    assert_eq!(visit.label(), ChatPhrase::WatchFriendGame);
    // A spectator count or clock update must not reset a pending click.
    let mut later = playing();
    if let Place::Playing { running_secs, .. } = &mut later {
        *running_secs += 1;
    }
    report(&mut app, later, Shown::Away);
    assert_eq!(button(&mut app).unwrap().0, id);
    click(&mut app, id);
    let seat = app.world().resource::<LobbyState>().lobby.table().unwrap();
    assert!(seat.watching());
    assert_eq!(seat.game_id, "g");
}

#[test]
fn the_listing_can_veto_a_share_but_never_supply_one() {
    let mut app = menu(room("g"));
    // A shared game need not be on this search page.
    let (_, old) = button(&mut app).unwrap();
    for change in [
        (|g: &mut GameSummary| g.seats[1].taken = true) as fn(&mut GameSummary),
        |g| g.seats[1].kind = SeatKind::Ai,
        |g| g.seats[0].you = true,
        |g| g.locked = true,
        |g| g.rematch = true,
        |g| g.state = "over".into(),
    ] {
        let mut game = table();
        change(&mut game);
        list(&mut app, game);
        assert!(button(&mut app).is_none());
    }
    list(&mut app, table());
    let mut private = room("g");
    if let Place::Room { game, .. } = &mut private {
        *game = None;
    }
    report(&mut app, private, Shown::Online);
    assert!(button(&mut app).is_none());
    report(&mut app, room("g"), Shown::Offline);
    assert!(button(&mut app).is_none());
    report(&mut app, room("different"), Shown::Online);
    let world = app.world_mut();
    world.resource_scope(|world, mut host: Mut<SocialHost>| {
        old.press(&mut host, world.get_resource::<LobbyState>(), false);
        assert!(host.asks.is_empty());
    });
}

#[test]
fn presence_and_typing_keep_both_the_row_and_the_field() {
    let mut app = app_with_machine();
    app.world_mut().resource_mut::<ChatUi>().drawer = true;
    app.add_systems(Update, sync_drawer);
    report(&mut app, room("g"), Shown::Online);
    app.update();
    let row = |app: &mut App| {
        let w = app.world_mut();
        w.query::<(Entity, &DrawerRowTarget)>()
            .iter(w)
            .find(|(_, key)| key.0 == TAG)
            .unwrap()
            .0
    };
    let before = row(&mut app);
    let search = press_of(&mut app, &DrawerPress::Find);
    for (state, s) in [
        (Shown::Offline, "B"),
        (Shown::Online, "Bo"),
        (Shown::Away, "Bob"),
    ] {
        report(&mut app, room("g"), state);
        app.world_mut().resource_mut::<ChatUi>().find =
            baylee_client_core::textbuf::TextBuffer::new(s);
        app.update();
        assert_eq!(row(&mut app), before);
        assert_eq!(press_of(&mut app, &DrawerPress::Find), search);
    }
    app.update();
    let w = app.world_mut();
    w.clear_trackers();
    app.update();
    let w = app.world_mut();
    for e in [before, search] {
        assert!(!w.entity(e).get_ref::<Children>().unwrap().is_changed());
        assert!(!w.entity(e).get_ref::<Node>().unwrap().is_changed());
    }
}
