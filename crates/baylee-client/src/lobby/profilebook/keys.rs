//! The book's keys: from bookmark to bookmark, from leaf to leaf, and by
//! the arrows to whatever lies next on the open pages.

use super::{Lead, Reading, Want};
use crate::lobby::LobbyState;
use crate::shellkit::focus::Stop;
use baylee_client_core::lobby::home::Area;
use baylee_client_core::lobby::profilebook::{Heading, Side, reach};
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input_focus::{FocusCause, InputFocus, InputFocusVisible};
use bevy::prelude::*;

/// The bookmarks' stops.
pub(super) const MARKS: [&str; 6] = ["mark-1", "mark-2", "mark-3", "mark-4", "mark-5", "mark-6"];

/// The most stops one page has.
const MOST: usize = 24;

macro_rules! stops {
    ($page:literal) => {
        [
            concat!($page, "-01"),
            concat!($page, "-02"),
            concat!($page, "-03"),
            concat!($page, "-04"),
            concat!($page, "-05"),
            concat!($page, "-06"),
            concat!($page, "-07"),
            concat!($page, "-08"),
            concat!($page, "-09"),
            concat!($page, "-10"),
            concat!($page, "-11"),
            concat!($page, "-12"),
            concat!($page, "-13"),
            concat!($page, "-14"),
            concat!($page, "-15"),
            concat!($page, "-16"),
            concat!($page, "-17"),
            concat!($page, "-18"),
            concat!($page, "-19"),
            concat!($page, "-20"),
            concat!($page, "-21"),
            concat!($page, "-22"),
            concat!($page, "-23"),
            concat!($page, "-24"),
        ]
    };
}

const LEFT: [&str; MOST] = stops!("left");
const RIGHT: [&str; MOST] = stops!("right");

/// The stop of a page's next thing, in reading order.
pub(super) fn stop_id(side: Side, at: usize) -> &'static str {
    let page = if side == Side::Right { &RIGHT } else { &LEFT };
    page[at.min(MOST - 1)]
}

/// The book's stops in reading order: the way out, the bookmarks, the left
/// page, the right one, and a small page's foot.
pub(crate) const STOPS: [&str; 3 + 6 + 2 * MOST] = {
    let mut all = [""; 3 + 6 + 2 * MOST];
    all[0] = "close";
    let mut at = 0;
    while at < 6 {
        all[1 + at] = MARKS[at];
        at += 1;
    }
    at = 0;
    while at < MOST {
        all[7 + at] = LEFT[at];
        all[7 + MOST + at] = RIGHT[at];
        at += 1;
    }
    all[7 + 2 * MOST] = "back";
    all[8 + 2 * MOST] = "next";
    all
};

/// The lobby's top line under the book.
const BEAM: [&str; 10] = [
    "return", "baylee", "back", "advent", "gateway", "chat", "friends", "bell", "settings", "quit",
];

/// The same in the home's picture, where the top line follows.
pub(crate) const IN_THE_HOME: [&str; 6 + 2 * MOST + BEAM.len()] = {
    let mut all = [""; 6 + 2 * MOST + BEAM.len()];
    let mut at = 0;
    while at < 6 + 2 * MOST {
        all[at] = STOPS[1 + at];
        at += 1;
    }
    at = 0;
    while at < BEAM.len() {
        all[6 + 2 * MOST + at] = BEAM[at];
        at += 1;
    }
    all
};

/// What a key asks of the book.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Asked {
    /// The bookmark in this place.
    Mark(usize),
    /// A leaf on or back.
    Leaf(i8),
    Arrow(Heading),
}

fn asked(key: &Key) -> Option<Asked> {
    Some(match key {
        Key::PageDown => Asked::Leaf(1),
        Key::PageUp => Asked::Leaf(-1),
        Key::ArrowUp => Asked::Arrow(Heading::Up),
        Key::ArrowDown => Asked::Arrow(Heading::Down),
        Key::ArrowLeft => Asked::Arrow(Heading::Left),
        Key::ArrowRight => Asked::Arrow(Heading::Right),
        Key::Character(c) => match c.as_str() {
            "]" => Asked::Leaf(1),
            "[" => Asked::Leaf(-1),
            digit => Asked::Mark(
                digit
                    .parse::<usize>()
                    .ok()
                    .filter(|n| (1..=6).contains(n))?
                    - 1,
            ),
        },
        _ => return None,
    })
}

/// Whether something else has the keyboard: the chat's box, the report form
/// or the assistant's question, whose digits and brackets are text, a menu,
/// or a field of the lobby's own.
fn elsewhere(state: &LobbyState, outside: Option<&crate::outside::OuterKeys>) -> bool {
    outside.is_some_and(|keys| keys.chat || keys.report)
        || state.header_menu.is_some()
        || state.menu.is_some()
        || state.lobby.typing_here() && crate::lobby::keyboard::field_drawn(state)
}

/// Reads the keys while the book is in front.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
pub(super) fn keys(
    mut keys: MessageReader<KeyboardInput>,
    codes: Option<Res<ButtonInput<KeyCode>>>,
    outside: Option<Res<crate::outside::OuterKeys>>,
    state: Res<LobbyState>,
    reduce: Option<Res<baylee_client_kit::motion::ReduceMotion>>,
    mut reading: ResMut<Reading>,
    stops: Query<(Entity, &Stop, &ComputedNode, &UiGlobalTransform)>,
    mut asks: MessageWriter<super::Ask>,
    (focus, visible): (
        Option<ResMut<InputFocus>>,
        Option<ResMut<InputFocusVisible>>,
    ),
) {
    if !reading.in_front() || elsewhere(&state, outside.as_deref()) {
        keys.clear();
        return;
    }
    let chord = codes.as_deref().is_some_and(|codes| {
        codes.any_pressed([
            KeyCode::ControlLeft,
            KeyCode::SuperLeft,
            KeyCode::SuperRight,
        ])
    });
    let still = baylee_client_kit::motion::ReduceMotion::on(reduce.as_deref());
    let (Some(mut focus), Some(mut visible)) = (focus, visible) else {
        return;
    };
    for key in keys.read() {
        if key.state != ButtonState::Pressed || chord {
            continue;
        }
        if key.logical_key == Key::Escape {
            reading.escape(still, &mut asks);
            continue;
        }
        match asked(&key.logical_key) {
            Some(Asked::Mark(at)) => {
                if let Some(chapter) = reading.tabs().get(at) {
                    reading.follow(&Lead::Go(*chapter, None), still, &mut asks);
                    reading.want = Some(Want::Mark(at));
                    visible.0 = true;
                }
            }
            Some(Asked::Leaf(by)) => {
                if let Some(chapter) = reading.leaf_on(by, still) {
                    let tabs = reading.tabs();
                    reading.want = tabs.iter().position(|c| *c == chapter).map(Want::Mark);
                    visible.0 = true;
                }
            }
            Some(Asked::Arrow(heading)) => {
                let order = reading.order();
                let all: Vec<(Entity, Area)> = stops
                    .iter()
                    .filter(|(_, stop, node, _)| stop.table == order && !node.is_empty())
                    .map(|(entity, _, node, at)| {
                        let bounds = Rect::from_center_size(at.translation, node.size());
                        let area = Area::of(bounds.min.x, bounds.min.y, bounds.max.x, bounds.max.y);
                        (entity, area)
                    })
                    .collect();
                let spots: Vec<Area> = all.iter().map(|(_, area)| *area).collect();
                let here = all
                    .iter()
                    .position(|(entity, _)| focus.get() == Some(*entity));
                let to = here.and_then(|from| reach(&spots, from, heading));
                if let Some(to) = to {
                    focus.set(all[to].0, FocusCause::Navigated);
                } else if here.is_none() {
                    reading.want = Some(Want::Open);
                }
                visible.0 = true;
            }
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stop_has_a_name_of_its_own_and_none_is_empty() {
        let mut all = STOPS.to_vec();
        assert!(all.iter().all(|id| !id.is_empty()));
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), STOPS.len());
        assert_eq!(stop_id(Side::Right, 0), "right-01");
        assert_eq!(stop_id(Side::Left, 99), "left-24");
    }

    #[test]
    fn digits_brackets_and_pages_lead_through_the_book() {
        let typed = |c: &str| asked(&Key::Character(c.into()));
        assert_eq!(typed("1"), Some(Asked::Mark(0)));
        assert_eq!(typed("6"), Some(Asked::Mark(5)));
        assert_eq!((typed("0"), typed("7"), typed("x")), (None, None, None));
        assert_eq!(
            (typed("]"), typed("[")),
            (Some(Asked::Leaf(1)), Some(Asked::Leaf(-1)))
        );
        assert_eq!(asked(&Key::PageUp), Some(Asked::Leaf(-1)));
        assert_eq!(asked(&Key::Enter), None);
    }

    /// "3 decks [1]" typed into the report form is text, and turns no leaf of
    /// the book under it; nor does what the chat's box takes.
    #[test]
    fn a_form_over_the_book_keeps_its_keys() {
        use crate::outside::OuterKeys;
        let mut state = LobbyState::default();
        // Past the sign-in, whose own fields take the keys.
        let _ = state.lobby.play_offline();
        assert!(!elsewhere(&state, None));
        assert!(!elsewhere(&state, Some(&OuterKeys::default())));
        let report = OuterKeys {
            report: true,
            ..OuterKeys::default()
        };
        assert!(elsewhere(&state, Some(&report)));
        let chat = OuterKeys {
            chat: true,
            ..OuterKeys::default()
        };
        assert!(elsewhere(&state, Some(&chat)));
    }
}
