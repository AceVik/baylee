//! The shelf's icons have no word on them, so each has one in its tooltip and
//! one for a screen reader.
use super::table::{FINGER, Shelf, decision, game, priority};
use super::*;
use crate::hud::Hint;
use crate::hud::hint::HintBubble;
use crate::shellkit::InputClass;
use crate::ui_button::UiButton;
use baylee_client_core::prefs::AutoRule;
use bevy::a11y::AccessibilityNode;
use bevy::picking::pointer::PointerId;

const DESK: UVec2 = UVec2::new(1440, 900);

/// Every icon the shelf has at once, the doors only a few tables have too.
fn every_icon(shelf: &mut Shelf) -> Vec<Entity> {
    let strip = shelf.all::<tray::TrayStrip>()[0];
    let world = shelf.app.world_mut();
    let mut named = world.query_filtered::<(Entity, &Hint, Option<&MenuButton>), With<Node>>();
    let icons: Vec<(Entity, bool)> = named
        .iter(world)
        .map(|(entity, _, door)| {
            let door = door.map(|door| door.action);
            let own = matches!(
                door,
                Some(MenuAction::SortHand(_) | MenuAction::ToggleGameMenu)
            );
            (entity, own)
        })
        .collect();
    icons
        .into_iter()
        .filter(|(entity, own)| *own || shelf.within(*entity, strip))
        .map(|(entity, _)| entity)
        .collect()
}

fn table(size: UVec2) -> Shelf {
    let mut duel = game(4, 1);
    duel.ai_log_heard = true;
    let mut shelf = Shelf::new(duel, size, InputClass::Pointer);
    shelf.app.insert_resource(crate::outside::ChatNews {
        door: true,
        unread: 3,
        ..default()
    });
    shelf.settle();
    shelf
}

fn bubble(shelf: &mut Shelf) -> Option<(Rect, String)> {
    let world = shelf.app.world_mut();
    let (bubble, lines) = world
        .query_filtered::<(Entity, &Visibility, &Children), With<HintBubble>>()
        .iter(world)
        .find(|(_, seen, _)| **seen != Visibility::Hidden)
        .map(|(entity, _, lines)| (entity, lines.iter().collect::<Vec<_>>()))?;
    let words: Vec<String> = lines
        .into_iter()
        .filter_map(|line| world.get::<Text>(line).map(|text| text.0.clone()))
        .filter(|line| !line.is_empty())
        .collect();
    Some((shelf.stands(bubble), words.join("\n")))
}

/// Long enough for the pause before a tooltip, in the bench's frames.
const PAUSE: usize = 30;

#[test]
fn an_open_menu_needs_no_tooltip_on_its_button() {
    let mut shelf = table(DESK);
    let button = shelf.door(MenuAction::ToggleGameMenu).unwrap();
    let at = shelf.stands(button).center();
    shelf.rest_at(PointerId::Mouse, at);
    shelf.frames(PAUSE);
    assert!(bubble(&mut shelf).is_some());
    shelf
        .app
        .world_mut()
        .resource_mut::<crate::Duel>()
        .game_menu = true;
    shelf.frames(PAUSE);
    assert_eq!(bubble(&mut shelf), None);
}

/// Every button at both ends has its words, in every language, and a screen
/// reader the name that stands first in them.
#[test]
fn every_icon_has_a_tooltip_and_a_name() {
    let mut shelf = table(DESK);
    for asked in [false, true] {
        if asked {
            shelf.ask(decision());
        }
        for lang in Lang::ALL {
            shelf
                .app
                .world_mut()
                .resource_mut::<crate::settings::ClientSettings>()
                .lang = lang.code().to_owned();
            shelf.settle();
            let icons = every_icon(&mut shelf);
            assert_eq!(icons.len(), 12, "five orders, two switches, five doors");
            let strip = shelf.all::<tray::TrayStrip>()[0];
            let buttons = shelf.all::<UiButton>();
            for button in buttons.into_iter().filter(|b| shelf.within(*b, strip)) {
                assert!(icons.contains(&button), "{lang:?}: a door without words");
            }
            let world = shelf.app.world();
            for icon in icons {
                let words = &world.get::<Hint>(icon).expect("words").0;
                let (first, says) = words.split_once('\n').expect("a name and what it says");
                let spoken = world.get::<AccessibilityNode>(icon).expect("a name");
                let name = spoken.label().unwrap_or_default();
                assert!(!name.is_empty() && first.starts_with(name), "{words:?}");
                assert!(!says.trim().is_empty(), "{lang:?}: {words:?}");
                assert!(!words.contains('{'), "{lang:?}: unfilled {words:?}");
            }
        }
    }
}

/// The key a player bound is the one a door names, and it is read again when
/// the keymap changes.
#[test]
fn a_door_names_the_key_it_is_bound_to() {
    use baylee_client_core::prefs::{Action, Chord};
    let mut shelf = table(DESK);
    let first = |shelf: &mut Shelf| {
        let log = shelf.door(MenuAction::ToggleLog).expect("the log's door");
        let hint = shelf.app.world().get::<Hint>(log).expect("words");
        hint.0.lines().next().expect("a name").to_owned()
    };
    assert_eq!(first(&mut shelf), "Game log (L)");
    shelf
        .app
        .world_mut()
        .resource_mut::<crate::prefs::Prefs>()
        .edit()
        .keymap
        .bind(Action::ToggleLog, vec![Chord::key("KeyO")]);
    shelf.settle();
    assert_eq!(first(&mut shelf), "Game log (O)");
    shelf.app.insert_resource(InputClass::Touch);
    shelf.settle();
    assert_eq!(first(&mut shelf), "Game log", "a finger has no keys");
}

/// The bubble is as tall as what is written in it: a sentence that wrapped
/// hung a line out of its frame.
#[test]
fn a_tooltip_holds_every_line_of_its_words() {
    let mut shelf = table(DESK);
    for lang in Lang::ALL {
        shelf
            .app
            .world_mut()
            .resource_mut::<crate::settings::ClientSettings>()
            .lang = lang.code().to_owned();
        shelf.settle();
        for icon in every_icon(&mut shelf) {
            let at = shelf.stands(icon).center();
            // Away from the row first: the next one's words are then written
            // into a bubble that is down, at the place it last stood.
            shelf.rest_at(PointerId::Mouse, Vec2::new(720.0, 20.0));
            shelf.frames(PAUSE);
            assert_eq!(bubble(&mut shelf), None);
            shelf.rest_at(PointerId::Mouse, at);
            shelf.frames(PAUSE);
            let (frame, words) = bubble(&mut shelf).expect("its tooltip");
            let world = shelf.app.world_mut();
            let mut bubbles = world.query_filtered::<&Children, With<HintBubble>>();
            let lines: Vec<Entity> = bubbles.single(world).expect("one bubble").to_vec();
            let written: f32 = lines
                .iter()
                .filter_map(|line| world.get::<bevy::text::TextLayoutInfo>(*line))
                .map(|text| text.size.y)
                .sum();
            assert!(
                written + 10.0 <= frame.height() + 0.5,
                "{lang:?}: {written} of letters in {frame:?}: {words}"
            );
            for line in lines {
                let line = shelf.stands(line);
                assert!(
                    line.is_empty() || frame.contains(line.max),
                    "{lang:?}: {words}"
                );
            }
        }
    }
}

/// The mark of every icon stands in the middle of its button, and the two of
/// the stack's switch do so together.
#[test]
fn a_mark_stands_in_the_middle_of_its_button() {
    let mut shelf = table(DESK);
    for on in [false, true] {
        shelf.set(AutoRule::PassStack, on);
        shelf.settle();
        for icon in every_icon(&mut shelf) {
            let button = shelf.stands(icon);
            let world = shelf.app.world();
            let children = world.get::<Children>(icon).expect("a mark");
            let marks: Vec<Entity> = children
                .iter()
                // Not the chat's count, which hangs on the corner.
                .filter(|child| world.get::<Text>(*child).is_some())
                .collect();
            let ink = marks
                .iter()
                .map(|mark| shelf.stands(*mark))
                .reduce(|a, b| a.union(b))
                .expect("a mark");
            let off = (ink.center() - button.center()).abs();
            assert!(off.max_element() <= 1.5, "{off} off in {button:?}: {ink:?}");
            assert!(
                button.contains(ink.min) && button.contains(ink.max),
                "{ink:?}"
            );
        }
    }
}

/// The tooltip of every icon, in the smallest window, a phone's and a large
/// one: after a rest and not before, off its button and in the window.
#[test]
fn a_tooltip_waits_and_stands_beside_its_icon() {
    for size in [UVec2::new(640, 360), UVec2::new(844, 390), DESK] {
        let mut shelf = table(size);
        let screen = Rect::from_corners(Vec2::ZERO, size.as_vec2());
        for lang in [Lang::En, Lang::De, Lang::Ja] {
            shelf
                .app
                .world_mut()
                .resource_mut::<crate::settings::ClientSettings>()
                .lang = lang.code().to_owned();
            shelf.settle();
            for icon in every_icon(&mut shelf) {
                // Away first, for longer than a row is read in.
                shelf.rest_at(PointerId::Mouse, Vec2::new(2., 2.));
                shelf.frames(PAUSE);
                assert!(bubble(&mut shelf).is_none());
                let owner = shelf.stands(icon);
                shelf.rest_at(PointerId::Mouse, owner.center());
                assert!(bubble(&mut shelf).is_none(), "{size}: at once");
                shelf.frames(PAUSE);
                let hint = shelf.app.world().get::<Hint>(icon).expect("words");
                let hint = hint.0.clone();
                let (at, words) = bubble(&mut shelf).expect("it is up");
                assert_eq!(words, hint);
                assert!(
                    at.intersect(owner).is_empty(),
                    "{size}: {at:?} on {owner:?}"
                );
                assert!(
                    screen.contains(at.min) && screen.contains(at.max),
                    "{size} {lang:?}: {at:?} leaves the window"
                );
            }
        }
    }
}

/// Along a row the second tooltip needs no pause.
#[test]
fn the_next_icon_answers_at_once() {
    let mut shelf = table(DESK);
    let switch = |shelf: &mut Shelf, rule| {
        let switch = shelf.switch(rule).expect("it stands");
        shelf.stands(switch).center()
    };
    let one = switch(&mut shelf, AutoRule::SkipOpponentTurns);
    shelf.rest_at(PointerId::Mouse, one);
    shelf.frames(PAUSE);
    let first = bubble(&mut shelf).expect("the first");
    let two = switch(&mut shelf, AutoRule::PassStack);
    shelf.rest_at(PointerId::Mouse, two);
    let second = bubble(&mut shelf).expect("the second, already");
    assert_ne!(first.1, second.1);
}

/// A tooltip says what is so now: pressed under it, the switch says that it is
/// on, and views drawing the shelf anew do not take it down.
#[test]
fn a_tooltip_follows_the_switch_it_names() {
    let mut shelf = table(DESK);
    let switch = shelf.switch(AutoRule::PassStack).expect("it stands");
    let at = shelf.stands(switch).center();
    shelf.rest_at(PointerId::Mouse, at);
    shelf.frames(PAUSE);
    let off = bubble(&mut shelf).expect("it is up").1;
    assert!(off.contains(Phrase::ShelfTipOff.text(Lang::En)), "{off}");
    shelf.press(PointerId::Mouse, at);
    shelf.release(PointerId::Mouse, at);
    shelf.settle();
    let on = bubble(&mut shelf).expect("it stays").1;
    assert!(on.contains(Phrase::ShelfTipOn.text(Lang::En)), "{on}");

    // The log's door is drawn anew on every view that holds the zones; its
    // tooltip stays through that, and goes when its own press answered it.
    let log = shelf.door(MenuAction::ToggleLog).expect("the log's door");
    let at = shelf.stands(log).center();
    shelf.rest_at(PointerId::Mouse, at);
    shelf.frames(PAUSE);
    assert!(bubble(&mut shelf).is_some());
    for player in [1, 0, 2] {
        shelf.ask(priority(player));
        shelf.duel().ai_log_open ^= true;
        for _ in 0..3 {
            shelf.frames(1);
            assert!(bubble(&mut shelf).is_some(), "it blinked");
        }
    }
    let at = {
        let log = shelf.door(MenuAction::ToggleLog).expect("the log's door");
        shelf.stands(log).center()
    };
    shelf.press(PointerId::Mouse, at);
    shelf.release(PointerId::Mouse, at);
    shelf.frames(PAUSE);
    assert!(shelf.duel().log_open);
    assert!(bubble(&mut shelf).is_none(), "the panel is the answer");
}

/// The focus a key moved shows the same tooltip. The focus a click leaves
/// behind does not.
#[test]
fn the_focus_shows_it_too() {
    use bevy::input_focus::{FocusCause, InputFocus, InputFocusVisible};
    let mut shelf = table(DESK);
    let switch = shelf.switch(AutoRule::PassStack).expect("it stands");
    shelf
        .app
        .world_mut()
        .resource_mut::<InputFocus>()
        .set(switch, FocusCause::Navigated);
    shelf.app.insert_resource(InputFocusVisible(false));
    shelf.frames(2 * PAUSE);
    assert!(bubble(&mut shelf).is_none(), "no ring, no words");
    shelf.app.insert_resource(InputFocusVisible(true));
    shelf.frames(2 * PAUSE);
    let owner = shelf.stands(switch);
    let (at, words) = bubble(&mut shelf).expect("it is up");
    assert!(words.starts_with(Phrase::AutoPassStackSwitch.text(Lang::En)));
    assert!(at.intersect(owner).is_empty());
}

/// Under a finger the shell's own panel says it, on a hold: the bubble of a
/// pointer stays away.
#[test]
fn a_finger_gets_no_bubble() {
    let mut shelf = Shelf::new(game(3, 1), UVec2::new(844, 390), InputClass::Touch);
    let switch = shelf.switch(AutoRule::PassStack).expect("it stands");
    let at = shelf.stands(switch).center();
    shelf.press(FINGER, at);
    shelf.frames(2 * PAUSE);
    assert!(bubble(&mut shelf).is_none());
}
