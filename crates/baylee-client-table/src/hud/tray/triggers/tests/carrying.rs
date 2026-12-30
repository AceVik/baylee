//! Rows carried by a mouse and by a finger, and a list a finger scrolls.

use super::super::drag::{TriggerDrag, TriggerGrip, move_the_rows};
use super::*;
use crate::hud::HudRoot;
use crate::test_hand::{Hand, wait, window};
use bevy::ui::UiGlobalTransform;
use std::time::Duration;

const NAMES: [&str; 6] = [
    ANKH,
    GEOPEDE,
    "Soul Warden",
    "Maggot Carrier",
    "Soul's Attendant",
    "Dingus Egg",
];

/// The sheet of these triggers in a window this high, laid out and moving.
fn standing(names: &[&str], high: f32, touch: bool) -> (App, Entity) {
    let seen = Vec2::new(1280.0, high);
    let mut world = world(at_life(names, 40, 40), Preferences::default());
    world.run_system_once(keep_up).unwrap();
    let mut duel = world.remove_resource::<crate::Duel>().expect("a duel");
    let prefs = world
        .remove_resource::<crate::prefs::Prefs>()
        .expect("preferences");
    go(&mut duel, Way::Came);
    let view = duel.view.clone().expect("a view");
    duel.browser.follow(&view, duel.interaction.as_ref());
    let (mut app, _) = crate::face::testing::layout_app();
    let window = window(&mut app, seen);
    app.insert_resource(duel)
        .insert_resource(prefs)
        .init_resource::<TriggerDrag>()
        .add_systems(Update, move_the_rows);
    let size = Size::of(seen, 1.0, 1.0);
    let place = placement(band_in(seen), size);
    let stand = Stand {
        place,
        seen,
        zoom: size.zoom,
        ui: 1.0,
        touch,
        scroll_y: 0.0,
        held: None,
    };
    let root = app
        .world_mut()
        .spawn((
            HudRoot,
            Node {
                width: percent(100),
                height: percent(100),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let sheet = spawn_test_sheet(&mut app, &view, false, place, Some(stand));
    app.world_mut().entity_mut(root).add_child(sheet);
    wait(&mut app, Duration::from_millis(400));
    (app, window)
}

/// The triggers from the top, by the place they came in.
fn order(app: &App) -> Vec<usize> {
    let duel = app.world().resource::<crate::Duel>();
    let order = duel.interaction.as_ref().and_then(|it| it.arrangement());
    let cards = order.expect("an order").cards(Row::Pile(0));
    let came: Vec<ObjectId> = (0..NAMES.len())
        .map(|at| ObjectId::queued_trigger(u32::try_from(at).unwrap()))
        .collect();
    cards
        .iter()
        .map(|card| came.iter().position(|it| it == card).expect("one of them"))
        .collect()
}

fn rect<T: Component>(app: &mut App, is: impl Fn(&T) -> bool) -> Vec<Rect> {
    let world = app.world_mut();
    let mut nodes = world.query::<(&T, &ComputedNode, &UiGlobalTransform)>();
    let mut found: Vec<Rect> = nodes
        .iter(world)
        .filter(|(it, ..)| is(it))
        .map(|(_, node, at)| Rect::from_center_size(at.translation, node.size()))
        .collect();
    found.sort_by(|a, b| a.min.y.total_cmp(&b.min.y));
    found
}

fn row(app: &mut App, came: u32) -> Rect {
    let card = ObjectId::queued_trigger(came);
    rect::<TriggerRow>(app, |row| row.object == card)[0]
}

fn scrolled_to(app: &mut App) -> f32 {
    let world = app.world_mut();
    let mut lists = world.query_filtered::<&ScrollPosition, With<TrayScroll>>();
    lists.single(world).expect("one list").y
}

/// The mouse takes a row along from six pixels on, and the order goes with it
/// while it is carried.
#[test]
fn a_mouse_carries_a_row_from_six_pixels_on() {
    let (mut app, window) = standing(&NAMES[..3], 800.0, false);
    assert_eq!(order(&app), [0, 1, 2]);
    let (from, below) = (row(&mut app, 0), row(&mut app, 1));
    let grab = Vec2::new(from.min.x + 200.0, from.center().y);
    let mut mouse = Hand::mouse(window);
    mouse.presses(&mut app, grab);
    mouse.goes(&mut app, grab + Vec2::Y * 5.0);
    assert!(!app.world().resource::<TriggerDrag>().carries());
    mouse.goes(&mut app, grab + Vec2::Y * 7.0);
    assert!(app.world().resource::<TriggerDrag>().carries());
    assert_eq!(order(&app), [0, 1, 2]);
    // Half of the next row is covered: it makes room.
    let past = below.center().y - from.max.y + 4.0;
    mouse.travels(&mut app, grab + Vec2::Y * past);
    assert_eq!(order(&app), [1, 0, 2], "while it is carried");
    mouse.lets_go(&mut app);
    let drag = app.world().resource::<TriggerDrag>();
    assert!(!drag.carries() && drag.takes_the_click());
    assert_eq!(order(&app), [1, 0, 2]);
}

/// A finger takes a row along by its grip at once, and anywhere else once it
/// has rested there; before that it scrolls.
#[test]
fn a_finger_carries_by_the_grip_or_after_a_rest() {
    let past = |app: &mut App| row(app, 1).center().y - row(app, 0).max.y + 4.0;
    let (mut app, window) = standing(&NAMES[..3], 800.0, true);
    let down = past(&mut app);
    let grip = rect::<TriggerGrip>(&mut app, |_| true)[0].center();
    let mut finger = Hand::finger(window, 1);
    finger.presses(&mut app, grip);
    finger.travels(&mut app, grip + Vec2::Y * down);
    assert_eq!(order(&app), [1, 0, 2], "by its grip");
    finger.lets_go(&mut app);

    for (rests, carried) in [(200, false), (400, true)] {
        let (mut app, window) = standing(&NAMES[..3], 800.0, true);
        let down = past(&mut app);
        let from = row(&mut app, 0);
        let grab = Vec2::new(from.min.x + 200.0, from.center().y);
        let mut finger = Hand::finger(window, 1);
        finger.presses(&mut app, grab);
        wait(&mut app, Duration::from_millis(rests));
        finger.travels(&mut app, grab + Vec2::Y * down);
        assert_eq!(
            app.world().resource::<TriggerDrag>().carries(),
            carried,
            "after {rests} ms"
        );
        let expected = if carried { [1, 0, 2] } else { [0, 1, 2] };
        assert_eq!(order(&app), expected, "after {rests} ms");
        finger.lets_go(&mut app);
        assert!(app.world().resource::<TriggerDrag>().takes_the_click());
    }
}

/// In a window that shows not all of them a finger scrolls the rows, and a
/// row carried to the edge scrolls them on.
#[test]
fn a_finger_scrolls_and_a_carried_row_scrolls_at_the_edge() {
    let (mut app, window) = standing(&NAMES, 480.0, true);
    let from = row(&mut app, 1);
    let grab = Vec2::new(from.min.x + 200.0, from.center().y);
    let mut finger = Hand::finger(window, 1);
    finger.presses(&mut app, grab);
    finger.travels(&mut app, grab - Vec2::Y * 60.0);
    let there = scrolled_to(&mut app);
    assert!(there > 40.0, "{there}");
    assert_eq!(order(&app), [0, 1, 2, 3, 4, 5]);
    finger.lets_go(&mut app);

    let (mut app, window) = standing(&NAMES, 480.0, false);
    let list = rect::<TrayScroll>(&mut app, |_| true)[0];
    let from = row(&mut app, 0);
    let grab = Vec2::new(from.min.x + 200.0, from.center().y);
    let mut mouse = Hand::mouse(window);
    mouse.presses(&mut app, grab);
    mouse.travels(&mut app, Vec2::new(grab.x, list.max.y - 8.0));
    let before = scrolled_to(&mut app);
    wait(&mut app, Duration::from_millis(1500));
    assert!(scrolled_to(&mut app) > before + 40.0);
    assert_eq!(order(&app), [1, 2, 3, 4, 5, 0], "to the very end");
}
