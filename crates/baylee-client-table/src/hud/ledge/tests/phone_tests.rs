//! The bar as a phone draws it, laid out: everything on it is a finger's to
//! hit, nothing lies over anything else, in every language.
use super::table::{Shelf, decision, game, priority};
use super::*;
use crate::hud::{SeatStep, StepChip, StepRevision, StepSheet};
use crate::shellkit::InputClass;
use crate::shellkit::tokens::HIT;
use crate::ui_button::UiButton;
use baylee_client_core::tableview::TableFrame;

/// The two phones the pictures are taken on, and a small one.
const PHONES: [UVec2; 3] = [
    UVec2::new(667, 375),
    UVec2::new(844, 390),
    UVec2::new(915, 412),
];

/// Half a point: a node's corners stand on whole pixels.
const ROUNDED: f32 = 0.51;

/// How high a phone's controls are drawn, in points: no larger than they
/// need to be, for a finger reaches them beyond the drawing.
const DRAWN: std::ops::RangeInclusive<f32> = 34.0..=39.0;

/// How far `at` lies beside `place`.
fn beside(at: Vec2, place: Rect) -> f32 {
    at.distance(at.clamp(place.min, place.max))
}

/// Puts a finger to the four sides of `one`, `across` points apart, and says
/// where it met something else, though nothing else stood nearer.
fn missed(shelf: &mut Shelf, one: Entity, across: f32) -> Option<(Vec2, Option<Entity>)> {
    let all = pressed(shelf);
    let glass = shelf.glass();
    let place = shelf.stands(one);
    let half = across * 0.5 - 1.0;
    for side in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        let at = place.center() + side * half;
        let nearer = |(other, there): &(Entity, Rect)| {
            *other != one && beside(at, *there) <= beside(at, place) + 1.0
        };
        if !glass.contains(at) || all.iter().any(nearer) {
            continue;
        }
        shelf.rest_at(super::table::FINGER, at);
        let met = shelf.under(super::table::FINGER);
        if !met.is_some_and(|met| shelf.within(met, one)) {
            return Some((at, met));
        }
    }
    None
}

fn glass(size: UVec2) -> Shelf {
    let mut duel = game(4, 0);
    let glass = size.as_vec2();
    duel.canvas_frame = Some(TableFrame::of(glass.x, glass.y));
    let scale = crate::hud::scale::shell_scale(
        glass,
        glass,
        crate::shellkit::Platform::Mobile,
        InputClass::Touch,
    );
    let mut shelf = Shelf::at(duel, size, scale, InputClass::Touch);
    let strip = shelf.all::<tray::TrayStrip>()[0];
    let app = &mut shelf.app;
    app.init_resource::<StepRevision>();
    app.init_resource::<handtools::HandToolsRevision>();
    app.add_systems(
        Update,
        (
            crate::hud::hand_drawer::slide_the_hand,
            crate::hud::sync_steps,
            handtools::sync_hand_tools,
        )
            .chain()
            .after(sync_ledge),
    );
    app.insert_resource(State::new(crate::DuelPhase::Playing));
    app.world_mut()
        .resource_mut::<crate::prefs::Prefs>()
        .edit()
        .reduce_motion = true;
    let world = app.world_mut();
    let root = world.get::<ChildOf>(strip).map(ChildOf::parent).unwrap();
    let steps = steps::spawn(&mut world.commands());
    let tools = handtools::spawn(&mut world.commands());
    world
        .commands()
        .entity(root)
        .insert(crate::hud::HudRoot)
        .add_children(&steps)
        .add_child(tools);
    world.flush();
    shelf
}

fn speak(shelf: &mut Shelf, lang: Lang) {
    let world = shelf.app.world_mut();
    let mut settings = world.resource_mut::<crate::settings::ClientSettings>();
    lang.code().clone_into(&mut settings.lang);
    shelf.settle();
}

/// What stands on the glass and can be pressed.
fn pressed(shelf: &mut Shelf) -> Vec<(Entity, Rect)> {
    let mut all = shelf.all::<UiButton>();
    all.extend(shelf.all::<crate::ui_button::Reachable>());
    all.sort_unstable();
    all.dedup();
    let places = all.into_iter().map(|e| (e, shelf.stands(e)));
    places.filter(|(_, at)| at.width() > 1.0).collect()
}

/// The words of `entity` and whether they stay inside it.
fn words_fit(shelf: &mut Shelf, entity: Entity) -> bool {
    let world = shelf.app.world_mut();
    let mut lines = world.query_filtered::<Entity, With<Text>>();
    let lines: Vec<Entity> = lines.iter(world).collect();
    let at = shelf.stands(entity);
    lines
        .into_iter()
        .filter(|line| shelf.within(*line, entity))
        .all(|line| {
            let words = shelf.stands(line);
            words.min.x >= at.min.x - ROUNDED && words.max.x <= at.max.x + ROUNDED
        })
}

#[test]
fn everything_on_a_phones_bar_is_a_fingers_and_nothing_lies_over_it() {
    for size in PHONES {
        // A question that can be declined has an answer at either thumb.
        for (what, question, ends) in [("a mulligan", decision(), 2), ("priority", priority(0), 1)]
        {
            let mut shelf = glass(size);
            shelf.ask(question);
            for lang in Lang::ALL {
                speak(&mut shelf, lang);
                let all = pressed(&mut shelf);
                let sender = all.iter().map(|(_, at)| at.max.x).fold(0.0, f32::max);
                for (index, (one, at)) in all.iter().enumerate() {
                    assert!(
                        at.width() + ROUNDED >= *DRAWN.start(),
                        "{what} at {size} in {lang:?}: {at:?} is too narrow"
                    );
                    assert!(
                        DRAWN.contains(&at.height()),
                        "{what} at {size} in {lang:?}: {at:?} is not a phone's height"
                    );
                    assert!(
                        at.min.x >= 0.0 && at.max.x <= size.x as f32,
                        "{what} at {size} in {lang:?}: {at:?} leaves the glass"
                    );
                    for (other, there) in &all[index + 1..] {
                        let over = at.intersect(*there);
                        assert!(
                            over.width() <= ROUNDED || over.height() <= ROUNDED,
                            "{what} at {size} in {lang:?}: {one} at {at:?} lies over {other} \
                             at {there:?}"
                        );
                    }
                }
                // The answer that sends stands under the right thumb.
                let far = shelf.all::<crate::ui_button::Reaches>();
                assert_eq!(far.len(), ends, "{what} at {size} in {lang:?}");
                assert!(
                    size.x as f32 - sender <= 16.0,
                    "{what} at {size} in {lang:?}: the last answer ends at {sender}"
                );
                if lang != Lang::En {
                    continue;
                }
                for (one, at) in all {
                    let missed = missed(&mut shelf, one, HIT);
                    assert_eq!(missed, None, "{what} at {size}: a finger by {at:?}");
                }
                for end in far {
                    let missed = missed(&mut shelf, end, rail::SENDER);
                    assert_eq!(missed, None, "{what} at {size}: the answer at a thumb");
                }
            }
        }
    }
}

/// For whoever does not find the swipe. While a question asks for the hand
/// there is no arrow: it stays open.
#[test]
fn the_arrow_beside_the_hand_opens_it_and_lets_it_sink() {
    for size in PHONES {
        let mut shelf = glass(size);
        shelf.ask(priority(0));
        shelf.settle();
        for open in [true, false, true] {
            let arrow = shelf.all::<handtools::HandChevron>()[0];
            assert_eq!(missed(&mut shelf, arrow, HIT), None, "{size}");
            let at = shelf.stands(arrow).center();
            shelf.press(super::table::FINGER, at);
            shelf.release(super::table::FINGER, at);
            shelf.settle();
            assert_eq!(shelf.duel().hand_drawer_open(), open, "{size}");
            let column = shelf.all::<handtools::HandTools>()[0];
            let tools = pressed(&mut shelf);
            let tools = tools.iter().filter(|(one, _)| shelf.within(*one, column));
            let count = if open { 2 } else { 1 };
            assert_eq!(tools.count(), count, "{size}: the order only when open");
        }
        // The game menu has the hand's room as long as it is open.
        for menu in [true, false] {
            shelf.duel().game_menu = menu;
            shelf.settle();
            let duel = shelf.duel();
            assert_eq!(duel.hand_drawer_open(), !menu, "{size}");
            assert_eq!(duel.hand_drawn_open, !menu, "{size}");
        }
        shelf.ask(decision());
        shelf.settle();
        assert!(shelf.all::<handtools::HandChevron>().is_empty(), "{size}");
    }
}

#[test]
fn a_tap_on_the_step_shows_every_step_of_both_turns_whole() {
    for size in PHONES {
        let mut shelf = glass(size);
        shelf.ask(priority(0));
        shelf.settle();
        let chip = shelf.all::<StepChip>()[0];
        let at = shelf.stands(chip).center();
        shelf.press(super::table::FINGER, at);
        let met = shelf.under(super::table::FINGER);
        assert_eq!(met, Some(chip), "{size}: the step at {at} is covered");
        shelf.release(super::table::FINGER, at);
        for lang in Lang::ALL {
            speak(&mut shelf, lang);
            assert!(
                shelf.duel().steps_open,
                "{size}: the tap on the step at {at} opened nothing"
            );
            assert!(words_fit(&mut shelf, chip), "{size} {lang:?}: the step");
            let sheet = shelf.all::<StepSheet>()[0];
            let sheet = shelf.stands(sheet);
            let bar = shelf.stands(chip);
            assert!(sheet.min.y >= 0.0 && sheet.width() > 1.0, "{sheet:?}");
            assert!(sheet.max.x <= size.x as f32, "{size}: {sheet:?}");
            let cells = shelf.all::<SeatStep>();
            assert_eq!(cells.len(), 20, "a stop on ten steps, twice");
            for cell in cells {
                let at = shelf.stands(cell);
                assert!(at.width() + ROUNDED >= HIT, "{size}: {at:?}");
                assert!(at.height() + ROUNDED >= 28.0, "{size}: {at:?}");
                assert!(
                    at.min.y >= sheet.min.y - ROUNDED && at.max.y <= sheet.max.y + ROUNDED,
                    "{size}: {at:?} is cut by {sheet:?}, the bar at {bar:?}"
                );
                assert!(words_fit(&mut shelf, cell), "{size} {lang:?}: {at:?}");
            }
        }
        shelf.press(super::table::FINGER, at);
        shelf.release(super::table::FINGER, at);
        shelf.settle();
        assert!(!shelf.duel().steps_open, "{size}: and the next shuts it");
    }
}

/// On a larger glass the mats have the letters, far under a finger's size:
/// what they open has every step whole, too, and the bar has no step on it.
#[test]
fn a_tablets_sheet_of_steps_is_a_fingers_too() {
    for size in [UVec2::new(1180, 820), UVec2::new(1366, 1024)] {
        let mut shelf = glass(size);
        shelf.ask(priority(0));
        shelf.settle();
        let chip = shelf.all::<StepChip>()[0];
        assert!(
            shelf.stands(chip).width() < 1.0,
            "{size}: a step on the bar"
        );
        shelf.duel().steps_open = true;
        for lang in Lang::ALL {
            speak(&mut shelf, lang);
            let cells = shelf.all::<SeatStep>();
            assert_eq!(cells.len(), 20);
            for cell in cells {
                let at = shelf.stands(cell);
                assert!(at.height() + ROUNDED >= HIT && at.width() + ROUNDED >= HIT);
                assert!(at.min.x >= 0.0 && at.max.x <= size.x as f32 && at.min.y >= 0.0);
                assert!(words_fit(&mut shelf, cell), "{size} {lang:?}: {at:?}");
            }
        }
    }
}
