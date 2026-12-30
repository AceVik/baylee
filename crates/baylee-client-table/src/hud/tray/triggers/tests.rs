//! The sheet as it is drawn, without a window: what its marks and its words
//! say of what is certain and what is not.

use super::*;
use crate::hud::tray::band_in;
use crate::hud::tray::tests::spawn_test_sheet;
use crate::hud::{PromptAction, PromptButton};
use crate::triggersheet::tests::{at_life, world};
use crate::triggersheet::{go, keep_up};
use baylee_client_core::prefs::Preferences;
use bevy::ecs::system::RunSystemOnce as _;

mod carrying;

const WINDOW: Vec2 = Vec2::new(1280.0, 800.0);
const ANKH: &str = "Ankh of Mishra";
const GEOPEDE: &str = "Tunneling Geopede";
const SKULL: &str = "\u{f54c}";
const NEVER: &str = "\u{f05e}";

/// The sheet of a question in a desk's window, in this order.
fn drawn(duel: crate::Duel, preferences: Preferences, way: Way) -> App {
    let mut world = world(duel, preferences);
    world.run_system_once(keep_up).unwrap();
    let mut duel = world.remove_resource::<crate::Duel>().expect("a duel");
    go(&mut duel, way);
    let view = duel.view.clone().expect("a view");
    duel.browser.follow(&view, duel.interaction.as_ref());
    let mut app = App::new();
    app.add_plugins(AssetPlugin::default());
    app.insert_resource(duel);
    let size = Size::of(WINDOW, 1.0, 1.0);
    let place = placement(band_in(WINDOW), size);
    let stand = Stand {
        place,
        seen: WINDOW,
        zoom: size.zoom,
        ui: 1.0,
        touch: false,
        scroll_y: 0.0,
        held: None,
    };
    spawn_test_sheet(&mut app, &view, false, place, Some(stand));
    app
}

/// How strongly each of these marks is drawn.
fn inks(app: &mut App, glyph: &str) -> Vec<f32> {
    let mut texts = app.world_mut().query::<(&Text, &TextColor)>();
    let mut inks: Vec<f32> = texts
        .iter(app.world())
        .filter(|(text, _)| text.0 == glyph)
        .map(|(_, ink)| ink.0.alpha())
        .collect();
    inks.sort_by(f32::total_cmp);
    inks
}

/// A skull and a crossed circle say what is known. Beside "you may lose" both
/// are paler in the rows; the one beside those words says no more than they.
#[test]
fn what_only_may_happen_is_marked_paler() {
    let mut known = drawn(
        at_life(&[ANKH, GEOPEDE], 2, 1),
        Preferences::default(),
        Way::Came,
    );
    assert_eq!(inks(&mut known, SKULL), [1.0, 1.0, 1.0]);
    assert_eq!(inks(&mut known, NEVER), [1.0]);

    let open = ["Soul's Attendant", "Maggot Carrier", "Soul Warden"];
    let mut open = drawn(at_life(&open, 1, 20), Preferences::default(), Way::Came);
    let skulls = inks(&mut open, SKULL);
    assert_eq!(skulls.len(), 3);
    assert!(skulls[1] < 0.6 && skulls[2] > 0.99, "{skulls:?}");
    let never = inks(&mut open, NEVER);
    assert!(never.len() == 1 && never[0] < 0.6, "{never:?}");
}

/// What the one lit button says.
fn confirm_says(app: &mut App) -> String {
    let mut buttons = app.world_mut().query::<(&PromptButton, &Children)>();
    let words: Vec<Entity> = buttons
        .iter(app.world())
        .filter(|(button, _)| button.action == PromptAction::Confirm)
        .flat_map(|(_, children)| children.iter())
        .collect();
    let [words] = words[..] else {
        panic!("one button with one line, not {}", words.len());
    };
    app.world().get::<Text>(words).expect("its words").0.clone()
}

/// The account may have the longest reach for its usual one. The button names
/// it on every question then, before anything is pressed: nobody lays a rule
/// by a plain "Confirm".
#[test]
fn a_usual_reach_that_lays_a_rule_is_on_the_button_unpressed() {
    for (reach, says) in [
        (Reach::Once, "Confirm"),
        (Reach::Suggest, "Confirm"),
        (Reach::Game, "Confirm \u{b7} Whole game"),
        (Reach::Always, "Confirm \u{b7} Always"),
    ] {
        let mut preferences = Preferences::default();
        preferences.trigger_order.reach = reach;
        let duel = at_life(&[ANKH, GEOPEDE], 20, 20);
        let mut app = drawn(duel, preferences, Way::Suggested);
        assert_eq!(confirm_says(&mut app), says, "{reach:?}");
    }
}

/// The lines beside the clock, their ink, and how they stand to it.
fn at_the_clock(app: &mut App) -> (Vec<String>, Vec<Color>, FlexDirection) {
    app.world_mut().run_system_once(tell_the_time).unwrap();
    let mut words = app
        .world_mut()
        .query::<(&TriggerAtZero, &Text, &TextColor, &Node)>();
    let mut words: Vec<_> = words
        .iter(app.world())
        .map(|(at, text, ink, node)| {
            // A line with nothing in it takes no room from the other.
            assert_eq!(node.display == Display::None, text.0.is_empty());
            (at.1, text.0.clone(), ink.0)
        })
        .collect();
    words.sort_by_key(|(at, ..)| *at);
    let (says, inks) = words.into_iter().map(|(_, says, ink)| (says, ink)).unzip();
    let mut lines = app.world_mut().query::<(&Node, &TriggerClockLine)>();
    let (node, _) = lines.single(app.world()).expect("one clock");
    (says, inks, node.flex_direction)
}

/// What comes of the triggers at zero is said beside the clock: in the colour
/// of a warning where the player loses by it, and not before it matters.
#[test]
fn beside_the_clock_stands_what_happens_at_zero() {
    let open = ["Maggot Carrier", "Soul Warden", "Soul's Attendant"];
    for (names, life, way, says, ink) in [
        (
            &[ANKH, GEOPEDE][..],
            (20, 20),
            Way::Came,
            ["then this order", ""],
            SOFT,
        ),
        (
            &[GEOPEDE, ANKH],
            (2, 1),
            Way::Reverse,
            ["then as they came", ""],
            SOFT,
        ),
        (
            &[ANKH, GEOPEDE],
            (2, 1),
            Way::Came,
            ["then as they came:", "you lose"],
            RED,
        ),
        (
            &open,
            (1, 20),
            Way::Came,
            ["then as they came:", "you may lose"],
            RED,
        ),
    ] {
        let duel = at_life(names, life.0, life.1);
        let mut app = drawn(duel, Preferences::default(), way);
        let clock = |app: &mut App, left| {
            let mut duel = app.world_mut().resource_mut::<crate::Duel>();
            duel.clock.sync(Some(left), true);
        };
        clock(&mut app, 600_000);
        assert_eq!(at_the_clock(&mut app).0, ["", ""], "there is time");
        clock(&mut app, 9_000);
        let (words, inks, direction) = at_the_clock(&mut app);
        assert_eq!(words, says);
        assert_eq!(inks, [ink; 2], "{says:?}");
        assert_eq!(direction, FlexDirection::Row);
    }
}

/// In every window, on whatever canvas, the sheet is written at least as
/// large as on a phone, and the player's larger step always makes it
/// larger or leaves it.
#[test]
fn the_sheet_is_never_written_too_small_to_read() {
    for (seen, ui) in [
        ((844.0, 390.0), 0.5),
        ((720.0, 900.0), 0.56),
        ((960.0, 700.0), 0.75),
        ((1280.0, 720.0), 1.0),
        ((1920.0, 1080.0), 1.0),
        ((3840.0, 2160.0), 2.0),
    ] {
        let mut before = 0.0;
        for step in [0.8, 0.9, 1.0, 1.15, 1.3] {
            let size = Size::of(seen.into(), ui, step);
            let least = READABLE * step.min(1.0) - 0.001;
            assert!(size.zoom * ui >= least, "{seen:?} at {step}");
            assert!(size.zoom >= before, "{seen:?} at {step}");
            before = size.zoom;
        }
    }
}
