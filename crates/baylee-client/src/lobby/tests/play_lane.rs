//! The Play page's order: what stands in it from top to bottom, the same for
//! a guest and an account, and that Tab walks all of it as it is seen, the
//! tables beside the lane or over it.

#[allow(clippy::wildcard_imports)]
use super::*;
use crate::shellkit::focus::{Stop, TabTables};
use baylee_client_core::lobby::KeptGuest;

/// The page's stops as they are read: down the lane, then down the tables
/// beside it, or the tables first where they stand over the lane.
fn read(app: &mut App) -> Vec<&'static str> {
    let world = app.world_mut();
    let body = world
        .query::<(Entity, &PageBody)>()
        .iter(world)
        .find_map(|(e, page)| (*page == PageBody::Play).then_some(e))
        .expect("the page");
    let mut found = Vec::new();
    let mut open = vec![body];
    while let Some(at) = open.pop() {
        if let Some(stop) = world.get::<Stop>(at) {
            assert_eq!(stop.table, orders::PLAY.name);
            if found.last() != Some(&stop.id) {
                found.push(stop.id);
            }
        }
        if let Some(children) = world.get::<Children>(at) {
            open.extend(children.iter().rev());
        }
    }
    found
}

/// What the page holds in a window of this size, once it is certain that Tab
/// goes through it as it is read.
fn seen(app: &mut App, width: f32, height: f32) -> Vec<&'static str> {
    let mut windows = app.world_mut().query::<&mut Window>();
    for mut window in windows.iter_mut(app.world_mut()) {
        window.resolution.set(width, height);
    }
    settle(app);
    let ids = read(app);
    let tables = app.world().resource::<TabTables>();
    let order = tables.table(orders::PLAY.name).expect("Play's order").stops;
    let walked: Vec<_> = ids
        .iter()
        .map(|id| order.iter().position(|s| s == id))
        .collect();
    assert!(walked.iter().all(Option::is_some), "{ids:?}");
    assert!(
        walked.is_sorted(),
        "at {width} by {height} Tab jumps in {ids:?}"
    );
    ids
}

/// The tables beside the lane.
const BESIDE: [(f32, f32); 4] = [(1920., 1080.), (1280., 720.), (844., 390.), (667., 375.)];
/// The tables over the lane.
const OVER: [(f32, f32); 3] = [(700., 700.), (600., 520.), (390., 844.)];

fn online() -> App {
    let mut app = headless();
    sized(&mut app, 1280.0);
    stocked(&mut app);
    app
}

fn guest() -> App {
    let mut app = online();
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .apply(LobbyEvent::GuestIn(KeptGuest {
            token: "guest-tok".to_string(),
            handle: "Casper#0007".to_string(),
        }));
    app
}

/// `ids` without what only an account has.
fn shared(ids: &[&'static str]) -> Vec<&'static str> {
    let own = ["advent", "tower", "daily", "weekly", "recent"];
    ids.iter().copied().filter(|id| !own.contains(id)).collect()
}

#[test]
fn a_guest_and_an_account_find_a_table_first_then_ranked_and_the_small_ones_last() {
    let (mut guest, mut account) = (guest(), online());
    for (width, height) in BESIDE {
        let (theirs, ours) = (
            seen(&mut guest, width, height),
            seen(&mut account, width, height),
        );
        assert_eq!(ours[..2], ["create", "refresh"], "nothing stands above");
        assert!(ours.contains(&"daily"), "{ours:?}");
        let both = shared(&ours);
        assert_eq!(both, shared(&theirs), "at {width} by {height}");
        let lane: Vec<_> = both.into_iter().filter(|id| *id != "adventure").collect();
        assert_eq!(
            lane[..5],
            ["create", "refresh", "ranked", "draft", "planes"]
        );
        assert_eq!(lane[5], "search", "the tables beside it");
    }
}

#[test]
fn over_the_lane_the_tables_follow_the_row_that_finds_and_opens_one() {
    let (mut guest, mut account) = (guest(), online());
    for (width, height) in OVER {
        let ours = seen(&mut account, width, height);
        assert_eq!(ours[..3], ["search", "refresh", "create"], "{ours:?}");
        let at = |id| {
            ours.iter()
                .position(|s| *s == id)
                .unwrap_or_else(|| panic!("no {id} in {ours:?}"))
        };
        // `sort` is the tables' own head; nobody waits at one here.
        assert!(at("sort") < at("ranked") && at("ranked") < at("draft"));
        assert_eq!(
            shared(&ours),
            shared(&seen(&mut guest, width, height)),
            "at {width} by {height}"
        );
    }
    // And back: Tab follows the page across the change.
    assert_eq!(seen(&mut account, 1280., 720.)[0], "create");
}

/// One set of stops in two orders: a stop only one of them named would be
/// passed over in the other.
#[test]
fn both_orders_of_play_name_the_same_stops() {
    let sorted = |order: &crate::shellkit::focus::TabOrder| {
        let mut stops = order.stops.to_vec();
        stops.sort_unstable();
        stops
    };
    assert_eq!(orders::PLAY.name, orders::PLAY_TABLES_FIRST.name);
    assert_eq!(sorted(&orders::PLAY), sorted(&orders::PLAY_TABLES_FIRST));
}
