//! The table under a hand: what is under the pointer, what a press does, and
//! that nothing of it is laid out anew meanwhile.

use super::super::light::{Heat, feel, move_in};
use super::super::places::{Anchor, On, Ways, lay, mark, stand_up};
use super::super::{Home, Said, hand, scene};
use super::fit;
use crate::lobby::{Hub, LobbyState, Mailbox, Press as LobbyPress, Scrolled};
use crate::shellkit::focus::Stop;
use baylee_client_core::lobby::home::{Layer, Place, Says, Stand, Tasks, Thing, View, Why, step};
use bevy::input_focus::{InputFocus, InputFocusVisible};
use bevy::picking::hover::HoverMap;
use bevy::picking::pointer::PointerAction::{self, Cancel, Press, Release};
use bevy::picking::pointer::PointerButton::Primary;
use bevy::picking::pointer::{PointerId, PointerInput};
use bevy::prelude::*;

/// The table with a pointer that is moved by hand, a fiftieth of a second to
/// a frame.
fn lit(says: Says, still: bool) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<PointerInput>()
        .init_resource::<HoverMap>()
        .init_resource::<Heat>()
        .init_resource::<Ways>()
        .init_resource::<InputFocus>()
        .init_resource::<InputFocusVisible>()
        .init_resource::<crate::prefs::Prefs>()
        .init_resource::<Scrolled>()
        .init_resource::<Mailbox>()
        .insert_resource(Said(says))
        .insert_resource(baylee_client_kit::motion::ReduceMotion(still))
        .insert_resource(LobbyState::from_settings(
            crate::settings::ClientSettings::default(),
        ))
        .insert_resource(Home {
            fit: Some(fit((1280.0, 720.0))),
            front: true,
            ..Home::default()
        })
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(20),
        ))
        .add_systems(
            Update,
            (hand::follow, stand_up, lay, feel, move_in, mark).chain(),
        );
    let film = app.world_mut().spawn(Node::default()).id();
    scene::stage(&mut app.world_mut().commands(), film);
    for _ in 0..3 {
        app.update();
    }
    app
}

fn open() -> Says {
    Says {
        stands: [Stand::Open; 6],
        kinds: [Stand::Open; 3],
        ..Says::default()
    }
}

/// The middle of a place's first box, in per cent of the picture.
fn on(place: Place) -> (f32, f32) {
    place.boxes()[0].centre()
}

/// Puts the pointer on a point of the picture, or off the table.
fn point(app: &mut App, at: Option<(f32, f32)>) {
    use bevy::picking::backend::HitData;
    let top = app
        .world_mut()
        .query_filtered::<Entity, With<hand::TableTop>>()
        .single(app.world())
        .expect("the node that takes the pointer");
    let fit = app.world().resource::<Home>().fit.expect("a window");
    let mut map = app.world_mut().resource_mut::<HoverMap>();
    map.0.clear();
    let hits = map.0.entry(PointerId::Mouse).or_default();
    if let Some(at) = at {
        let (x, y) = fit.point(at);
        let share = Vec3::new(x / fit.window.0 - 0.5, y / fit.window.1 - 0.5, 0.0);
        hits.insert(
            top,
            HitData::new(Entity::PLACEHOLDER, 0.0, Some(share), None),
        );
    }
}

fn button(app: &mut App, action: PointerAction) {
    use bevy::camera::NormalizedRenderTarget;
    use bevy::picking::pointer::Location;
    app.world_mut().write_message(PointerInput::new(
        PointerId::Mouse,
        Location {
            target: NormalizedRenderTarget::Window(
                bevy::window::WindowRef::Primary
                    .normalize(Some(Entity::PLACEHOLDER))
                    .expect("a window reference"),
            ),
            position: Vec2::ZERO,
        },
        action,
    ));
}

fn frames(app: &mut App, many: usize) {
    for _ in 0..many {
        app.update();
    }
}

/// The strength and the width of a place's light.
fn light_of(app: &App, place: Place) -> (f32, f32) {
    let (shapes, powers) = app.world().resource::<Heat>().lights(View::Home);
    let own = place.light().w * 0.5 / 100.0;
    (powers[place as usize].x, shapes[place as usize].z / own)
}

fn hub(app: &App) -> Hub {
    app.world().resource::<LobbyState>().hub
}

/// Every place is under the pointer where its keys stop.
#[test]
fn a_place_is_met_in_the_middle_of_its_box() {
    let mut app = lit(open(), false);
    for place in Place::ALL {
        point(&mut app, Some(on(place)));
        app.update();
        let met = app.world().resource::<Heat>().pointed.map(|on| on.thing);
        assert_eq!(met, Some(Thing::Place(place)));
    }
}

/// A press draws the light closer; dragging off lets it go, coming back takes
/// it up again, and only letting go of the same thing opens the page.
#[test]
fn a_press_belongs_to_the_thing_it_went_down_on() {
    let mut app = lit(open(), false);
    point(&mut app, Some(on(Place::Play)));
    frames(&mut app, 40);
    let (light, wide) = light_of(&app, Place::Play);
    assert!((light - 1.0).abs() < 0.01 && (wide - 1.0).abs() < 0.01);
    assert!(light_of(&app, Place::Tower).0 < 0.01);
    button(&mut app, Press(Primary));
    frames(&mut app, 12);
    assert!(light_of(&app, Place::Play).1 < 0.9, "pressed");
    point(&mut app, Some(on(Place::Tower)));
    frames(&mut app, 40);
    assert!(light_of(&app, Place::Play).0 < 0.01, "dragged off");
    let (light, wide) = light_of(&app, Place::Tower);
    assert!(light > 0.99 && wide > 0.99, "lit, and not pressed itself");
    button(&mut app, Release(Primary));
    app.update();
    assert_eq!(hub(&app), Hub::Play, "let go elsewhere");

    point(&mut app, Some(on(Place::Play)));
    button(&mut app, Press(Primary));
    frames(&mut app, 3);
    point(&mut app, None);
    frames(&mut app, 5);
    // The lantern beside the box is Play's as well.
    point(&mut app, Some(Place::Play.boxes()[1].centre()));
    app.update();
    button(&mut app, Release(Primary));
    app.update();
    assert_eq!(hub(&app), Hub::Tables, "let go on the same thing");
}

/// A press and its release within one frame are a press.
#[test]
fn a_press_within_one_frame_is_not_lost() {
    let mut app = lit(open(), false);
    point(&mut app, Some(on(Place::Play)));
    button(&mut app, Press(Primary));
    button(&mut app, Release(Primary));
    app.update();
    assert_eq!(hub(&app), Hub::Tables);

    let mut app = lit(open(), false);
    point(&mut app, Some(on(Place::Play)));
    button(&mut app, Press(Primary));
    app.update();
    button(&mut app, Cancel);
    app.update();
    button(&mut app, Release(Primary));
    app.update();
    assert_eq!(hub(&app), Hub::Play, "a press that was called off");
}

/// With a menu over the table a press closes that and opens nothing.
#[test]
fn a_menu_over_the_table_has_the_pointer() {
    let mut app = lit(open(), false);
    app.world_mut().resource_mut::<LobbyState>().front_menu = true;
    point(&mut app, Some(on(Place::Play)));
    button(&mut app, Press(Primary));
    app.update();
    assert_eq!(app.world().resource::<Heat>().pointed, None);
    app.world_mut().resource_mut::<LobbyState>().front_menu = false;
    button(&mut app, Release(Primary));
    app.update();
    assert_eq!(hub(&app), Hub::Play);
}

/// What asks a question first is lit less, and what cannot be entered least;
/// that one says why, and stays where it is.
#[test]
fn a_barred_place_is_lit_least_and_says_why() {
    let mut says = open();
    says.stands[Place::Ranked as usize] = Stand::Barred(Why::SignIn);
    says.stands[Place::Tasks as usize] = Stand::Closed;
    let mut app = lit(says, false);
    point(&mut app, Some(on(Place::Tasks)));
    frames(&mut app, 40);
    assert!((light_of(&app, Place::Tasks).0 - 0.6).abs() < 0.01);
    point(&mut app, Some(on(Place::Ranked)));
    frames(&mut app, 40);
    assert!((light_of(&app, Place::Ranked).0 - 0.25).abs() < 0.01);
    let heat = app.world().resource::<Heat>();
    let ranked = Thing::Place(Place::Ranked);
    assert!(heat.slip(ranked) > 0.99);
    assert!(heat.stir_of(ranked).look(Layer::Shield).pose.shift.1.abs() < 0.01);
    button(&mut app, Press(Primary));
    app.update();
    let nudged = (0..5).any(|_| {
        app.update();
        let heat = app.world().resource::<Heat>();
        let look = heat.stir_of(ranked).look(Layer::Shield);
        look.pose.shift.0.abs() > 0.5
    });
    assert!(nudged, "it shakes its head");
    button(&mut app, Release(Primary));
    app.update();
    assert_eq!(hub(&app), Hub::Play);
}

/// The keys' stops are the same entities whatever is said, pressed or shown.
#[test]
fn nothing_is_laid_out_anew() {
    let stops = |app: &mut App| {
        let mut all: Vec<(Entity, Thing, bool, Option<LobbyPress>)> = app
            .world_mut()
            .query_filtered::<(Entity, &On, Has<Stop>, Option<&LobbyPress>), With<Anchor>>()
            .iter(app.world())
            .map(|(e, on, stops, press)| (e, on.0, stops, press.copied()))
            .collect();
        all.sort_by_key(|(e, ..)| *e);
        all
    };
    let mut app = lit(open(), false);
    let before = stops(&mut app);
    assert_eq!(before.len(), Thing::ALL.len());
    for (_, thing, stops, _) in &before {
        assert_eq!(*stops, thing.view() == View::Home, "{thing:?}");
    }
    point(&mut app, Some(on(Place::Tasks)));
    app.world_mut().resource_mut::<Said>().0.stands[Place::Tasks as usize] =
        Stand::Barred(Why::Unreachable);
    app.world_mut().resource_mut::<Home>().fit = Some(fit((1920.0, 1080.0)));
    frames(&mut app, 2);
    let after = stops(&mut app);
    for ((was, thing, ..), (is, _, stops, press)) in before.iter().zip(&after) {
        assert_eq!(was, is, "{thing:?}");
        if *thing == Thing::Place(Place::Tasks) {
            assert!(*stops && press.is_none(), "it cannot be entered now");
        }
    }
    let mut home = app.world_mut().resource_mut::<Home>();
    (home.front, home.step, home.view) = (false, true, View::Close);
    frames(&mut app, 2);
    for (_, thing, stops, _) in stops(&mut app) {
        assert_eq!(stops, thing.view() == View::Close, "{thing:?}");
    }
    point(&mut app, Some(step::Kind::House.boxes()[0].centre()));
    app.update();
    let met = app.world().resource::<Heat>().pointed.map(|on| on.thing);
    assert_eq!(met, Some(Thing::Kind(step::Kind::House)));
}

/// What is new breathes in a light of its own while nobody looks, and the
/// pointer's light takes its place without a jump.
#[test]
fn no_light_jumps() {
    let mut says = open();
    says.tables = 2;
    says.tasks = Some(Tasks::New(baylee_client_core::lobby::home::Left::Hours(3)));
    let mut app = lit(says, false);
    frames(&mut app, 100);
    let breath = app.world().resource::<Heat>().lights(View::Home).1[Place::Tasks as usize];
    assert!((breath.x - 0.3).abs() < 0.01 && (breath.z - 0.15).abs() < 0.01);
    let mut last = app.world().resource::<Heat>().lights(View::Home);
    let way = [
        Some(on(Place::Ranked)),
        Some(on(Place::Play)),
        None,
        Some(on(Place::Tasks)),
        Some(on(Place::Tower)),
        None,
    ];
    for at in way.into_iter().flat_map(|at| [at; 7]).chain([None; 30]) {
        point(&mut app, at);
        app.update();
        let now = app.world().resource::<Heat>().lights(View::Home);
        for (a, b) in last.1.iter().zip(&now.1) {
            // A fiftieth of a second takes a light at most half the way.
            assert!((*a - *b).abs().max_element() < 0.5, "{a} to {b}");
        }
        last = now;
    }
}

/// With reduced motion a light only fades, and a page opens without the
/// camera moving or the table fading over it.
#[test]
fn reduced_motion_moves_nothing() {
    for still in [true, false] {
        let mut app = lit(open(), still);
        point(&mut app, Some(on(Place::Ranked)));
        let mut rose = false;
        for _ in 0..20 {
            app.update();
            let heat = app.world().resource::<Heat>();
            let look = heat
                .stir_of(Thing::Place(Place::Ranked))
                .look(Layer::Shield);
            rose |= look.pose.shift != (0.0, 0.0);
        }
        assert_eq!(rose, !still, "the shield");
        assert!(light_of(&app, Place::Ranked).0 > 0.99);

        point(&mut app, Some(on(Place::Play)));
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.covered = true;
        state
            .lobby
            .apply(baylee_client_core::lobby::LobbyEvent::LoggedIn {
                token: "test".to_owned(),
                username: None,
            });
        state.hub = Hub::Tables;
        app.world_mut().resource_mut::<Home>().front = false;
        let mut moved = false;
        let mut lay_over = false;
        for _ in 0..25 {
            app.update();
            let mut stages = app
                .world_mut()
                .query_filtered::<&UiTransform, With<scene::Stage>>();
            moved |= stages
                .iter(app.world())
                .any(|at| *at != UiTransform::IDENTITY);
            let heat = app.world().resource::<Heat>();
            lay_over |= heat.over_the_page().is_some();
        }
        assert_eq!(moved, !still, "the camera");
        assert_eq!(lay_over, !still, "the table over the page");
        let heat = app.world().resource::<Heat>();
        assert_eq!(heat.left, Some(Thing::Place(Place::Play)));
    }
}

/// Whoever sits in a waiting room looks at the table's wood: the things along
/// its far edge, whose plates have no words then, are out of sight in every
/// window, and the picture still fills it.
#[test]
fn a_waiting_room_sits_down_at_the_table() {
    for still in [true, false] {
        for window in [
            (1280.0, 720.0),
            (1920.0, 1080.0),
            (3440.0, 1440.0),
            (1200.0, 900.0),
        ] {
            let mut app = lit(open(), still);
            let fit = fit(window);
            let mut home = app.world_mut().resource_mut::<Home>();
            *home = Home {
                fit: Some(fit),
                view: View::Close,
                room: true,
                ..Home::default()
            };
            frames(&mut app, if still { 2 } else { 60 });
            let (larger, off) = app.world().resource::<Heat>().stands(&fit);
            let middle = Vec2::from(window) * 0.5;
            let seen = |at| middle + (Vec2::from(fit.point(at)) - middle) * larger + off;
            for kind in step::Kind::ALL {
                for area in Thing::Kind(kind).boxes() {
                    let low = seen((area.x0, area.y1)).y;
                    assert!(low < window.1 * 0.052, "{kind:?} at {window:?}: {low}");
                }
            }
            assert!(seen((50.0, 100.0)).y >= window.1 - 0.5, "to the lowest row");
        }
    }
}

/// A frame that took a second, because a room was built in it, does not
/// swallow the way to the seat: it goes on from where it was seen last.
#[test]
fn a_long_frame_swallows_no_movement() {
    let stall = |seconds| {
        bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f32(seconds))
    };
    let mut app = lit(open(), false);
    let fit = fit((1920.0, 1080.0));
    let sat = |app: &App| app.world().resource::<Heat>().stands(&fit).0;
    frames(&mut app, 3);
    let mut home = app.world_mut().resource_mut::<Home>();
    *home = Home {
        fit: Some(fit),
        view: View::Close,
        room: true,
        ..Home::default()
    };
    app.insert_resource(stall(1.0));
    app.update();
    app.insert_resource(stall(0.02));
    app.update();
    let soon = sat(&app);
    assert!(soon < 1.6, "one frame took it to {soon}");
    frames(&mut app, 60);
    assert!(sat(&app) > 2.1, "and then it never came");
}

/// The lantern calls once when the first table opens, and not for a second
/// one, nor while a page lies over the table.
#[test]
fn the_lantern_calls_for_the_first_open_table() {
    const LAMP: usize = 6;
    let loudest = |app: &mut App, tables: usize| {
        app.world_mut().resource_mut::<Said>().0.tables = tables;
        let mut most = 0.0_f32;
        for _ in 0..80 {
            app.update();
            let (_, powers) = app.world().resource::<Heat>().lights(View::Home);
            most = most.max(powers[LAMP].x);
        }
        most
    };
    let mut app = lit(open(), false);
    assert!(loudest(&mut app, 0) < 0.11);
    assert!(
        (0.55..=0.61).contains(&loudest(&mut app, 1)),
        "the first one"
    );
    assert!(loudest(&mut app, 2) < 0.11, "a second one");
    assert!(loudest(&mut app, 0) < 0.11, "none again");
    app.world_mut().resource_mut::<Home>().front = false;
    assert!(loudest(&mut app, 1) < 0.11, "under a page");
    let mut still = lit(open(), true);
    assert!(loudest(&mut still, 1) < 0.11, "with reduced motion");
}
