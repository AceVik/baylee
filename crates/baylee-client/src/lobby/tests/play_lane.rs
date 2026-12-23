//! The lane beside the tables: what stands in it from top to bottom, the
//! same in every window, and that Tab walks it as it is seen.

#[allow(clippy::wildcard_imports)]
use super::*;
use crate::shellkit::focus::Stop;
use baylee_client_core::lobby::KeptGuest;

/// The lane's stops from top to bottom, and what each stands on.
fn lane(app: &mut App) -> Vec<(&'static str, Entity)> {
    let world = app.world_mut();
    let top = world
        .query::<(Entity, &Scrollable)>()
        .iter(world)
        .find_map(|(e, list)| (list.0 == List::Discovery).then_some(e))
        .expect("the lane");
    let mut found = Vec::new();
    let mut open = vec![top];
    while let Some(at) = open.pop() {
        if let Some(stop) = world.get::<Stop>(at) {
            assert_eq!(stop.table, orders::PLAY.name);
            found.push((stop.id, at));
        }
        if let Some(children) = world.get::<Children>(at) {
            open.extend(children.iter().rev());
        }
    }
    found
}

/// What the lane holds in a window of this size, once it is certain that Tab
/// goes through it from top to bottom.
fn seen(app: &mut App, width: f32, height: f32) -> Vec<&'static str> {
    let mut windows = app.world_mut().query::<&mut Window>();
    for mut window in windows.iter_mut(app.world_mut()) {
        window.resolution.set(width, height);
    }
    settle(app);
    let ids: Vec<_> = lane(app).into_iter().map(|(id, _)| id).collect();
    let walked: Vec<_> = ids
        .iter()
        .map(|id| orders::PLAY.stops.iter().position(|s| s == id))
        .collect();
    assert!(walked.iter().all(Option::is_some), "{ids:?}");
    assert!(walked.is_sorted(), "Tab jumps in {ids:?}");
    ids
}

const WINDOWS: [(f32, f32); 5] = [
    (1920., 1080.),
    (1280., 720.),
    (900., 700.),
    (844., 390.),
    (390., 844.),
];

fn online() -> App {
    let mut app = headless();
    sized(&mut app, 1280.0);
    stocked(&mut app);
    app
}

#[test]
fn a_table_comes_first_then_ranked_then_draft_and_planes() {
    let mut app = online();
    let guest = KeptGuest {
        token: "guest-tok".to_string(),
        handle: "Casper#0007".to_string(),
    };
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .apply(LobbyEvent::GuestIn(guest));
    for (width, height) in WINDOWS {
        let ids = seen(&mut app, width, height);
        let at = |id| ids.iter().position(|s| *s == id);
        let from = at("create").expect("a table can be opened");
        assert_eq!(
            ids[from..from + 5],
            [
                "create",
                "refresh",
                "ranked-below",
                "draft-below",
                "planes-below"
            ],
            "at {width} by {height}"
        );
    }
}

#[test]
fn an_accounts_modes_lead_and_draft_and_planes_stand_below_them() {
    let mut app = online();
    for (width, height) in WINDOWS {
        let ids = seen(&mut app, width, height);
        assert!(ids.contains(&"ranked"), "{ids:?}");
        assert_eq!(ids[ids.len() - 2..], ["draft", "planes"], "{ids:?}");
    }
}

#[test]
fn draft_and_planes_are_two_equal_entries_of_one_row() {
    let mut app = online();
    settle(&mut app);
    let lane = lane(&mut app);
    let of = |id| lane.iter().find(|(s, _)| *s == id).unwrap().1;
    let (draft, planes) = (of("draft"), of("planes"));
    let world = app.world();
    let row = |e| world.get::<ChildOf>(e).unwrap().parent();
    assert_eq!(row(draft), row(planes));
    let share = |e| {
        let node = world.get::<Node>(e).unwrap();
        (node.flex_grow, node.flex_basis, node.width, node.height)
    };
    assert_eq!(share(draft), share(planes));
    assert!(share(draft).0 > 0.0, "they share the row between them");
}
