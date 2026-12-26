//! The shelf's three parts beside each other, laid out: in every window the
//! client has, from a phone to 4K, and in every language.
use super::table::{Shelf, decision, game, priority};
use super::*;
use crate::shellkit::InputClass;
use crate::shellkit::tokens::HIT;

/// Every step of the canvas: the smallest that is shrunk to 1280 × 720, a
/// phone, the narrow desktop windows, either side of the five sort buttons,
/// and the two past 1080p where the table is drawn larger.
const WINDOWS: [UVec2; 9] = [
    UVec2::new(640, 360),
    UVec2::new(844, 390),
    UVec2::new(960, 600),
    UVec2::new(1280, 720),
    UVec2::new(1399, 800),
    UVec2::new(1400, 900),
    UVec2::new(1920, 1080),
    UVec2::new(2560, 1440),
    UVec2::new(3840, 2160),
];

const HANDS: [InputClass; 2] = [InputClass::Pointer, InputClass::Touch];

/// A table of eight with every door there is, on this seat's own turn or not.
fn full_table(active: u8) -> Duel {
    let mut duel = game(8, active);
    duel.ai_log_heard = true;
    duel
}

fn with_the_chat(shelf: &mut Shelf) {
    shelf.app.insert_resource(crate::outside::ChatNews {
        door: true,
        ..default()
    });
}

fn union(shelf: &Shelf, parts: &[Entity]) -> Rect {
    parts
        .iter()
        .map(|part| shelf.stands(*part))
        .reduce(|a, b| a.union(b))
        .expect("something stands there")
}

/// The sort buttons, and what stands from the switches to the burger.
fn ends(shelf: &mut Shelf) -> (Vec<Entity>, Vec<Entity>) {
    let world = shelf.app.world_mut();
    let mut doors = world.query::<(Entity, &MenuButton)>();
    let (mut sorts, mut right) = (Vec::new(), Vec::new());
    for (entity, door) in doors.iter(world) {
        match door.action {
            MenuAction::SortHand(_) => sorts.push(entity),
            MenuAction::ToggleGameMenu
            | MenuAction::ToggleLog
            | MenuAction::ToggleAiLog
            | MenuAction::ToggleTowerItems => right.push(entity),
            _ => {}
        }
    }
    let strip = shelf.all::<tray::TrayStrip>()[0];
    let buttons = shelf.all::<crate::ui_button::UiButton>();
    right.extend(buttons.into_iter().filter(|b| shelf.within(*b, strip)));
    right.sort_unstable();
    right.dedup();
    (sorts, right)
}

/// What the question's room is worked out from is what the two ends are drawn
/// as, to the pixel: a wider end would stand on the question, a narrower one
/// would keep room from it for nothing.
#[test]
fn each_end_takes_what_it_says_it_takes() {
    for size in WINDOWS {
        for input in HANDS {
            for chat in [false, true] {
                let mut shelf = Shelf::new(full_table(1), size, input);
                if chat {
                    with_the_chat(&mut shelf);
                    shelf.settle();
                }
                let scale = super::table::ui_scale(size);
                let (sorts, right) = ends(&mut shelf);
                assert_eq!(right.len(), if chat { 7 } else { 6 }, "{size} {input:?}");
                let layout = shelf.app.world().resource::<LedgeLayout>();
                let window_w = layout.window_w;
                let controls = if input == InputClass::Touch {
                    Controls::touch(scale)
                } else {
                    Controls::default()
                };
                let orders = tools::orders(&Duel::default(), window_w, controls);
                assert_eq!(sorts.len(), orders.len());
                let doors = tray::Doors {
                    switches: true,
                    ai_log: true,
                    chat,
                    ..default()
                };
                let doors = doors.sized(controls, window_w);
                // The switches are as wide as the sort buttons, and the doors
                // all alike: a pointer's end is one set of squares.
                for button in sorts.iter().chain(&right) {
                    let world = shelf.app.world();
                    let door = right.contains(button)
                        && world.get::<switches::ShelfSwitch>(*button).is_none();
                    let want = if door { doors.built } else { controls };
                    let width = shelf.stands(*button).width();
                    let same = (width - want.icon() * scale).abs() <= 1.0;
                    assert!(same, "{size} {input:?}: {width}, door {door}");
                }
                let (left, right) = (union(&shelf, &sorts), union(&shelf, &right));
                let wide = size.as_vec2().x;
                let slack = 1.0;
                let want = tools::reserved(orders.len(), controls) * scale;
                assert!(
                    (left.max.x - want).abs() <= slack,
                    "{size} {input:?}: the sort buttons end at {} and say {want}",
                    left.max.x
                );
                let want = doors.reserved(controls) * scale;
                assert!(
                    (wide - right.min.x - want).abs() <= slack,
                    "{size} {input:?}: the right end is {} wide and says {want}",
                    wide - right.min.x
                );
                // Tidy: both ends on one line, of one height, as far from
                // their edge of the window.
                assert!((left.min.x - (wide - right.max.x)).abs() <= slack);
                assert!((left.min.y - right.min.y).abs() <= slack);
                assert!((left.max.y - right.max.y).abs() <= slack);
            }
        }
    }
}

/// The hand that plays changes at a table, and the doors stand beside the
/// burger under either; the next table's strip stands there too.
#[test]
fn the_right_end_follows_the_hand_that_plays() {
    use InputClass::{Pointer, Touch};
    let mut shelf = Shelf::new(full_table(1), UVec2::new(844, 390), Pointer);
    for (input, new_table) in [
        (Touch, false),
        (Pointer, false),
        (Touch, false),
        (Touch, true),
    ] {
        shelf.app.insert_resource(input);
        if new_table {
            let strip = shelf.all::<tray::TrayStrip>()[0];
            let world = shelf.app.world_mut();
            let root = world.get::<ChildOf>(strip).map(ChildOf::parent);
            world.despawn(strip);
            let strip = tray::spawn_tray_strip(&mut world.commands());
            if let Some(root) = root {
                world.commands().entity(root).add_child(strip);
            }
            world.flush();
        }
        shelf.settle();
        let (_, right) = ends(&mut shelf);
        let mut places: Vec<Rect> = right.iter().map(|b| shelf.stands(*b)).collect();
        places.sort_by(|a, b| a.min.x.total_cmp(&b.min.x));
        let gaps: Vec<f32> = places.windows(2).map(|b| b[1].min.x - b[0].max.x).collect();
        let doors = &gaps[2..];
        assert!(
            gaps[1] > gaps[0],
            "{input:?}: the pair stands apart: {gaps:?}"
        );
        assert!(
            doors
                .iter()
                .chain(&gaps[..1])
                .all(|gap| (2.0..=4.5).contains(gap)),
            "{input:?}: equal gaps: {gaps:?}"
        );
    }
}

/// A finger's doors share what the question leaves: as wide as the switches
/// on a phone, less with each door more, and their squares in the smallest
/// window. A pointer's are squares in every window.
#[test]
fn the_doors_share_the_room_the_question_leaves() {
    let widths = |size: UVec2, window_w: i32, controls: Controls| {
        [(false, false), (true, false), (true, true)].map(|(chat, tower)| {
            let doors = tray::Doors {
                switches: true,
                chat,
                tower,
                ..default()
            };
            let door = doors.sized(controls, window_w).built;
            assert_eq!(door.hit, controls.hit, "{size}: a press reaches as far");
            door.icon()
        })
    };
    let phone = Controls::touch(super::table::ui_scale(WINDOWS[1]));
    let [bare, chat, both] = widths(WINDOWS[1], 1558, phone);
    assert_eq!(bare, phone.icon());
    assert!(bare > chat && chat > both && both > icons::ICON);
    let least = Controls::touch(super::table::ui_scale(WINDOWS[0]));
    assert_eq!(widths(WINDOWS[0], 1280, least), [icons::ICON; 3]);
    for window_w in [1280, 3840] {
        let pointer = widths(WINDOWS[8], window_w, Controls::default());
        assert_eq!(pointer, [icons::ICON; 3]);
    }
}

/// Where the question's sentence stands, and how much its letters take.
fn sentence_of(shelf: &mut Shelf) -> Option<(Rect, Vec2)> {
    let asks = shelf.app.world().resource::<LedgeRevision>();
    let asks = asks.prompt_for_tests().map(str::to_owned)?;
    let world = shelf.app.world_mut();
    let mut spans = world.query::<&TextSpan>();
    let (line, letters) = world
        .query::<(Entity, &Children, &bevy::text::TextLayoutInfo)>()
        .iter(world)
        .find(|(_, runs, _)| {
            let first = runs.first().and_then(|run| spans.get(world, *run).ok());
            first.is_some_and(|run| !run.0.is_empty() && asks.starts_with(&run.0))
        })
        .map(|(line, _, text)| (line, text.size))
        .expect("the sentence is written");
    Some((shelf.stands(line), letters))
}

/// Nothing of a question stands on either end, and all of it in the window,
/// in every language.
#[test]
fn a_question_stands_between_the_ends_in_every_language() {
    let mut wrong = Vec::new();
    for size in WINDOWS {
        for input in HANDS {
            for active in [0, 1] {
                for (what, question) in [("a hand", decision()), ("priority", priority(0))] {
                    let mut shelf = Shelf::new(full_table(active), size, input);
                    with_the_chat(&mut shelf);
                    shelf.ask(question);
                    for lang in Lang::ALL {
                        shelf
                            .app
                            .world_mut()
                            .resource_mut::<crate::settings::ClientSettings>()
                            .lang = lang.code().to_owned();
                        shelf.settle();
                        let (sorts, right) = ends(&mut shelf);
                        let (left, right) = (union(&shelf, &sorts), union(&shelf, &right));
                        let answers = shelf.all::<PromptButton>();
                        assert!(!answers.is_empty(), "{what} at {size}");
                        let row = union(&shelf, &answers);
                        if let Some((line, text)) = sentence_of(&mut shelf) {
                            // Within the shelf, or a finger's taller tray.
                            let tall = if input == InputClass::Touch {
                                let scale = super::table::ui_scale(size);
                                (Controls::touch(scale).hit + 10.) * scale
                            } else {
                                hand::LEDGE_H * super::table::ui_scale(size)
                            };
                            let whole = text.y <= line.height() + 0.5 && line.height() <= tall;
                            if line.min.x < left.max.x || line.max.x > row.min.x + 0.5 || !whole {
                                wrong.push(format!(
                                    "{what} at {size} {input:?} {lang:?}: {text} written in \
                                     {line:?} beside {row:?}"
                                ));
                            }
                        }
                        if row.min.x < left.max.x || row.max.x > right.min.x {
                            wrong.push(format!(
                                "{what} at {size} {input:?} {lang:?}: {row:?} between {left:?} \
                                 and {right:?}"
                            ));
                        }
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The ends take no more of a window than they did with their words, when the
/// left one had 128 px under 1400 and 312 over it and the right one 142, or
/// 176 with the chat's door: what the icons freed is the question's.
#[test]
fn the_question_has_more_room_than_it_had() {
    let controls = Controls::default();
    for (window_w, before) in [(1280, 128.0), (1399, 128.0), (1400, 312.0), (3840, 312.0)] {
        for (chat, right) in [(false, 142.0), (true, 176.0)] {
            let orders = tools::orders(&Duel::default(), window_w, controls);
            let doors = tray::Doors {
                switches: true,
                chat,
                ..default()
            };
            let now = tools::reserved(orders.len(), controls) + doors.reserved(controls);
            assert!(
                now < before + right,
                "{window_w}, chat {chat}: {now} against {}",
                before + right
            );
        }
    }
}

/// A finger has its 44 px, on the screen and not only in the layout, on every
/// button that turned into an icon.
#[test]
fn a_finger_reaches_every_new_icon() {
    for size in [WINDOWS[0], WINDOWS[1], WINDOWS[3], WINDOWS[6]] {
        let mut shelf = Shelf::new(full_table(1), size, InputClass::Touch);
        let (mut icons, _) = ends(&mut shelf);
        for rule in switches::SWITCHES {
            icons.push(shelf.switch(rule).expect("it stands"));
        }
        assert_eq!(icons.len(), 3, "one sort button and the switches");
        for icon in icons {
            let face = shelf.stands(icon);
            let kids = shelf.app.world().get::<Children>(icon).expect("a mark");
            let reach = kids
                .iter()
                .filter(|kid| shelf.has::<icons::Reach>(*kid))
                .map(|kid| shelf.stands(kid))
                .reduce(|a, b| a.union(b))
                .expect("a finger's reach");
            assert!(
                face.width() >= HIT - 0.5 && reach.height() >= HIT - 0.5,
                "{size}: {face:?} in {reach:?}"
            );
            assert!(reach.max.y <= size.as_vec2().y, "{size}: {reach:?}");
            // And the picking finds the button through all of it.
            for down in 0..12_u8 {
                let y = reach.min.y + 1. + f32::from(down) / 11. * (reach.height() - 2.);
                let x = if down % 2 == 0 {
                    reach.min.x + 2.
                } else {
                    reach.max.x - 2.
                };
                let at = Vec2::new(x, y);
                shelf.rest_at(super::table::FINGER, at);
                let under = shelf.under(super::table::FINGER).expect("something");
                assert!(shelf.within(under, icon), "{size}: {at} is not its button");
            }
        }
    }
}
