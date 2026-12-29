use bevy::ecs::system::RunSystemOnce;

use super::*;
use crate::shellkit::focus::TabOrder;

fn at(x: f32, y: f32) -> Rect {
    Rect::from_center_size(Vec2::new(x, y), Vec2::new(40.0, 20.0))
}

/// Straight ahead comes before what is nearer but aside, and nothing lies
/// behind or on the same spot.
#[test]
fn a_step_goes_straight_ahead_and_then_to_the_nearest() {
    let spots = [
        ("below", at(100.0, 160.0)),
        ("aside", at(140.0, 125.0)),
        ("row", at(300.0, 100.0)),
        ("far", at(500.0, 100.0)),
        ("same", at(100.0, 100.0)),
    ];
    let from = at(100.0, 100.0);
    assert_eq!(nearest(from, Way::Down, &spots), Some("below"));
    assert_eq!(nearest(from, Way::Right, &spots), Some("row"));
    assert_eq!(nearest(from, Way::Up, &spots), None);
    assert_eq!(nearest(from, Way::Left, &spots), None);
    let aside = [("up and left", at(20.0, 20.0)), ("left", at(-300.0, 20.0))];
    assert_eq!(nearest(from, Way::Up, &aside), Some("up and left"));
    // A wide control above two small ones is reached from both, and leads on
    // to the one below its middle.
    let wide = Rect::from_center_size(Vec2::new(200.0, 40.0), Vec2::new(300.0, 20.0));
    for x in [80.0, 320.0] {
        assert_eq!(nearest(at(x, 100.0), Way::Up, &[((), wide)]), Some(()));
    }
}

/// The eye at the end of a password's field: right into it, left out again,
/// and neither up nor down.
#[test]
fn a_control_in_a_control_is_on_its_side() {
    let field = Rect::from_center_size(Vec2::new(200.0, 40.0), Vec2::new(300.0, 40.0));
    let eye = Rect::from_center_size(Vec2::new(330.0, 40.0), Vec2::new(30.0, 30.0));
    assert_eq!(nearest(field, Way::Right, &[((), eye)]), Some(()));
    assert_eq!(nearest(eye, Way::Left, &[((), field)]), Some(()));
    for way in [Way::Up, Way::Down] {
        assert_eq!(nearest(field, way, &[((), eye)]), None);
        assert_eq!(nearest(eye, way, &[((), field)]), None);
    }
}

const PAGE: TabOrder = TabOrder {
    name: "steer-page",
    stops: &["row", "foot", "side", "walks", "slider"],
    modal: false,
};
const SHEET: TabOrder = TabOrder {
    name: "steer-sheet",
    stops: &["yes", "no"],
    modal: true,
};

struct Bench {
    app: App,
    list: Entity,
}

impl Bench {
    /// A list of twelve rows that shows five, a footer under it, a control
    /// beside it and one that walks itself.
    fn new() -> Self {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .init_state::<crate::DuelPhase>()
            .add_message::<bevy::input::keyboard::KeyboardInput>();
        super::super::install(&mut app);
        super::super::register(&mut app, &[&PAGE, &SHEET]);
        let keeps = |ids, keeps| Walked {
            table: PAGE.name,
            ids,
            along: Along::Down,
            keeps,
        };
        walked(
            &mut app,
            &[
                keeps(&["walks"], Keeps::Focus),
                keeps(&["rows"], Keeps::Cursor),
                keeps(&["crop"], Keeps::Value),
            ],
        );
        let list = app
            .world_mut()
            .spawn((
                Node {
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                ScrollPosition::default(),
                boxed(100.0, 100.0, 80.0, 100.0),
            ))
            .id();
        let mut bench = Self { app, list };
        for row in 0..12_u16 {
            let y = 60.0 + 20.0 * f32::from(row);
            let row = bench.stop(PAGE.name, "row", row, (100.0, y));
            bench.app.world_mut().entity_mut(list).add_child(row);
        }
        bench.stop(PAGE.name, "foot", 0, (100.0, 165.0));
        bench.stop(PAGE.name, "side", 0, (220.0, 100.0));
        bench.stop(PAGE.name, "walks", 0, (220.0, 165.0));
        bench
    }

    fn stop(&mut self, table: &'static str, id: &'static str, item: u16, at: (f32, f32)) -> Entity {
        self.app
            .world_mut()
            .spawn((Stop { table, id, item }, boxed(at.0, at.1, 60.0, 18.0)))
            .id()
    }

    fn focus(&mut self, id: &str, item: u16) {
        let world = self.app.world_mut();
        let found = world
            .query::<(Entity, &Stop)>()
            .iter(world)
            .find(|(_, stop)| stop.id == id && stop.item == item)
            .map(|(entity, _)| entity)
            .expect("such a stop");
        world
            .resource_mut::<InputFocus>()
            .set(found, FocusCause::Navigated);
        world.resource_mut::<InputFocusVisible>().0 = true;
    }

    fn here(&self) -> (&'static str, u16) {
        let world = self.app.world();
        let stop = world
            .resource::<InputFocus>()
            .get()
            .and_then(|focus| world.get::<Stop>(focus))
            .expect("a focus");
        (stop.id, stop.item)
    }

    fn step(&mut self, way: Way) -> (&'static str, u16) {
        self.app.world_mut().write_message(Steer::Step(way));
        self.app.update();
        self.here()
    }

    fn ring(&self) -> bool {
        self.app.world().resource::<InputFocusVisible>().0
    }
}

fn boxed(x: f32, y: f32, wide: f32, high: f32) -> (ComputedNode, UiGlobalTransform) {
    let node = ComputedNode {
        size: Vec2::new(wide, high),
        inverse_scale_factor: 1.0,
        ..ComputedNode::default()
    };
    (node, UiGlobalTransform::from_xy(x, y))
}

/// The row under the last one that is seen comes before the footer that covers
/// it, and is scrolled to. The footer comes after the last row of all.
#[test]
fn a_list_is_walked_to_its_end_before_it_is_left() {
    let mut bench = Bench::new();
    bench.focus("row", 4);
    assert_eq!(bench.step(Way::Down), ("row", 5));
    let scrolled = |bench: &Bench| {
        bench
            .app
            .world()
            .get::<ScrollPosition>(bench.list)
            .expect("a list")
            .y
    };
    assert!(scrolled(&bench) > 0.0, "it is brought into view");
    // The last row stands far under the footer until the list is scrolled.
    bench.focus("row", 11);
    assert_eq!(bench.step(Way::Down), ("foot", 0));
    bench.focus("row", 2);
    assert_eq!(bench.step(Way::Right), ("side", 0));
    // From outside only what the list shows can be stepped to.
    bench.focus("foot", 0);
    assert_eq!(bench.step(Way::Up), ("row", 4));
    bench.focus("side", 0);
    assert_eq!(bench.step(Way::Left), ("row", 2));
}

/// Without a focus the first step goes where `Tab` begins, and a sheet keeps
/// the steps to itself.
#[test]
fn the_first_step_finds_a_place_and_a_sheet_keeps_it() {
    let mut bench = Bench::new();
    assert_eq!(bench.step(Way::Down), ("row", 0));
    bench.stop(SHEET.name, "yes", 0, (100.0, 100.0));
    bench.stop(SHEET.name, "no", 0, (180.0, 100.0));
    bench.focus("yes", 0);
    assert_eq!(bench.step(Way::Right), ("no", 0));
    assert_eq!(
        bench.step(Way::Right),
        ("no", 0),
        "the page is not beside it"
    );
}

/// A place that walks itself is sent the arrow, and is left only where the
/// arrow led nowhere.
#[test]
fn a_place_that_walks_itself_gets_the_arrow_first() {
    let mut bench = Bench::new();
    bench.focus("walks", 0);
    assert_eq!(bench.step(Way::Up), ("walks", 0));
    bench.app.update();
    assert_eq!(bench.here(), ("walks", 0), "its answer is waited for");
    for _ in 0..3 {
        bench.app.update();
    }
    assert_eq!(bench.here(), ("side", 0), "there was none");
    bench.focus("walks", 0);
    assert_eq!(bench.step(Way::Left), ("foot", 0), "not its direction");
}

/// A mouse and a keyboard notice nothing of all this: an arrow key goes along
/// the stops of one name, as it always did, and from a stop that is alone it
/// leads nowhere. The terms, the sliders and the report's list read it
/// themselves.
#[test]
fn an_arrow_key_takes_no_step_aside() {
    use bevy::input::ButtonState;
    use bevy::input::keyboard::{Key, KeyCode, KeyboardInput};
    let mut bench = Bench::new();
    let arrows = [
        (KeyCode::ArrowUp, Key::ArrowUp),
        (KeyCode::ArrowDown, Key::ArrowDown),
        (KeyCode::ArrowLeft, Key::ArrowLeft),
        (KeyCode::ArrowRight, Key::ArrowRight),
    ];
    for (key_code, logical_key) in arrows {
        for id in ["side", "foot", "walks"] {
            bench.focus(id, 0);
            bench.app.world_mut().write_message(KeyboardInput {
                key_code,
                logical_key: logical_key.clone(),
                state: ButtonState::Pressed,
                text: None,
                repeat: false,
                window: Entity::PLACEHOLDER,
            });
            for _ in 0..5 {
                bench.app.update();
            }
            assert_eq!(bench.here(), (id, 0), "{key_code:?}");
        }
    }
}

/// After a mouse no ring says where the focus is. The first press of a
/// controller shows it and does no more.
#[test]
fn the_first_press_shows_the_ring_and_no_more() {
    let mut bench = Bench::new();
    let hide = |bench: &mut Bench| {
        bench.focus("row", 2);
        bench.app.world_mut().resource_mut::<InputFocusVisible>().0 = false;
    };
    hide(&mut bench);
    assert_eq!(bench.step(Way::Down), ("row", 2));
    assert!(bench.ring());
    assert_eq!(bench.step(Way::Down), ("row", 3));
    hide(&mut bench);
    bench.app.world_mut().write_message(Steer::Show);
    bench.app.update();
    assert_eq!((bench.here(), bench.ring()), (("row", 2), true));
}

/// Behind a sheet that has just opened still stands what had the focus. A step
/// begins in the sheet and never behind it.
#[test]
fn a_step_from_behind_a_sheet_begins_in_it() {
    let mut bench = Bench::new();
    bench.focus("row", 2);
    bench.app.update();
    bench.stop(SHEET.name, "yes", 0, (100.0, 300.0));
    bench.stop(SHEET.name, "no", 0, (180.0, 300.0));
    bench.focus("row", 2);
    assert_eq!(bench.step(Way::Down), ("yes", 0));
    assert_eq!(bench.step(Way::Right), ("no", 0));
    bench.focus("row", 2);
    bench.app.world_mut().write_message(Steer::Show);
    bench.app.update();
    assert_eq!(bench.here(), ("yes", 0));
}

/// Rows under one stop are left once their screen says that the cursor stood at
/// their end, and a value is never left that way.
#[test]
fn rows_are_left_at_their_end_and_a_value_is_not() {
    let mut bench = Bench::new();
    bench.stop(PAGE.name, "rows", 0, (100.0, 300.0));
    bench.stop(PAGE.name, "crop", 0, (220.0, 300.0));
    bench.stop(PAGE.name, "foot", 1, (100.0, 340.0));
    let after = |bench: &mut Bench, id: &str, end: bool| {
        bench.focus(id, 0);
        bench.step(Way::Down);
        if end {
            bench.app.world_mut().write_message(Stayed);
        }
        for _ in 0..5 {
            bench.app.update();
        }
        bench.here()
    };
    assert_eq!(after(&mut bench, "rows", false), ("rows", 0), "a row on");
    assert_eq!(after(&mut bench, "rows", true), ("foot", 1));
    assert_eq!(after(&mut bench, "crop", true), ("crop", 0));
    let graph = bench
        .app
        .world_mut()
        .run_system_once(leads)
        .expect("the graph");
    let down = |id: &str| {
        let (_, to) = graph.iter().find(|(stop, _)| stop.id == id).expect("it");
        let at = Way::ALL.iter().position(|way| *way == Way::Down);
        to[at.expect("down")].map(|stop| stop.id)
    };
    assert_eq!((down("rows"), down("crop")), (Some("foot"), None));
}

/// The graph the screens' tests read is the one that is walked.
#[test]
fn the_graph_is_what_the_steps_do() {
    let mut bench = Bench::new();
    bench.app.update();
    let graph = bench
        .app
        .world_mut()
        .run_system_once(leads)
        .expect("the graph");
    let row = |item| Stop {
        table: PAGE.name,
        id: "row",
        item,
    };
    let (_, to) = graph
        .iter()
        .find(|(stop, _)| *stop == row(3))
        .expect("the row");
    assert_eq!(to[0], Some(row(2)), "up");
    assert_eq!(to[1], Some(row(4)), "down");
}
