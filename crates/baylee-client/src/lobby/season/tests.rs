//! The holidays as the lobby's own schedule draws them, in every kind of
//! window, without a GPU.

use super::clock::Clock;
use super::sky::{Sky, SkyMaterial};
use super::snow::{Falling, Outdoors, Pane, SnowMaterial};
use super::tree::{Tree, TreeMaterial};
use super::wish::{Wish, WishMaterial};
use super::words::{Hangs, Number, says};
use super::{Holidays, sky, snow, tree, wish, words};
use crate::lobby::LobbyState;
use crate::lobby::home;
use crate::lobby::tests::{headless, settle};
use crate::settings::ClientSettings;
use baylee_client_core::i18n::Lang;
use baylee_client_core::season::{Civil, Countdown, Look, read};
use bevy::asset::AssetPlugin;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use bevy::window::PrimaryWindow;
use std::time::Duration;

/// A desktop's, a laptop's, a wide one, a tablet's, a small one, and a phone's
/// both ways.
const WINDOWS: [(f32, f32); 7] = [
    (1920.0, 1080.0),
    (1440.0, 900.0),
    (2560.0, 1080.0),
    (1280.0, 960.0),
    (1024.0, 640.0),
    (390.0, 844.0),
    (844.0, 390.0),
];

/// One frame of these tests.
const STEP: f32 = 0.1;

fn at(text: &str) -> Civil {
    read(text).expect("a moment")
}

/// The lobby in a window of this size, at this moment by the player's clock.
fn lobby(size: (f32, f32), now: &str) -> App {
    let mut app = headless();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
        STEP,
    )));
    // A frame may be longer here than the client's clock lets one be.
    app.world_mut()
        .resource_mut::<Time<Virtual>>()
        .set_max_delta(Duration::from_secs(5));
    let mut window = Window::default();
    window.resolution.set(size.0, size.1);
    app.world_mut().spawn((window, PrimaryWindow));
    let film = app.world_mut().spawn(Node::default()).id();
    let stage = home::scene::stage(&mut app.world_mut().commands(), film);
    app.world_mut().flush();
    // Nothing lays a node out here.
    app.world_mut().entity_mut(stage).insert(ComputedNode {
        size: size.into(),
        ..default()
    });
    // The sign-in has nothing of the season but its snow.
    let _ = app
        .world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .play_offline();
    app.add_plugins(AssetPlugin::default())
        .init_asset::<Image>()
        .init_asset::<TreeMaterial>()
        .init_asset::<SkyMaterial>()
        .init_asset::<SnowMaterial>()
        .init_asset::<WishMaterial>();
    tree::systems(&mut app);
    snow::systems(&mut app);
    sky::systems(&mut app);
    words::install(&mut app);
    wish::systems(&mut app);
    set(&mut app, now);
    app.world_mut().remove_resource::<Holidays>();
    settle(&mut app);
    app.update();
    app
}

fn set(app: &mut App, now: &str) {
    let seconds = app.world().resource::<Time>().elapsed_secs_f64();
    let to = Some(at(now));
    app.world_mut().resource_mut::<Clock>().set(to, seconds);
}

/// Lets this many seconds pass, with every picture there at once.
fn pass(app: &mut App, seconds: f32) {
    pass_by(app, seconds, STEP);
}

/// Lets them pass in frames of this length.
fn pass_by(app: &mut App, seconds: f32, step: f32) {
    let frame = |step| TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(step));
    app.insert_resource(frame(step));
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // a few frames
    for _ in 0..(seconds / step).ceil() as usize {
        let mut holidays = app.world_mut().resource_mut::<Holidays>();
        (holidays.ready, holidays.frame) = ([true; 3], true);
        app.update();
    }
    app.insert_resource(frame(STEP));
}

fn much(app: &App, look: Look) -> f32 {
    app.world().resource::<Holidays>().shown.much(look)
}

fn count<C: Component>(app: &mut App) -> usize {
    app.world_mut()
        .query_filtered::<(), With<C>>()
        .iter(app.world())
        .count()
}

/// Whether the wish is seen: it is laid out a moment before.
fn wished(app: &mut App) -> bool {
    let mut wishes = app.world_mut().query_filtered::<&Visibility, With<Wish>>();
    wishes
        .iter(app.world())
        .any(|sight| *sight != Visibility::Hidden)
}

fn number(app: &mut App) -> String {
    let mut query = app.world_mut().query_filtered::<&Text, With<Number>>();
    query.single(app.world()).expect("a countdown").0.clone()
}

#[test]
fn christmas_has_its_tree_in_every_window_and_nothing_else() {
    for size in WINDOWS {
        let mut app = lobby(size, "2026-12-24T18:00:00");
        pass(&mut app, 9.0);
        assert!(much(&app, Look::Christmas) >= 1.0, "{size:?}");
        let mut trees = app.world_mut().query::<(&Tree, &Node)>();
        let trees: Vec<_> = trees.iter(app.world()).collect();
        assert_eq!(trees.len(), 1, "{size:?}");
        assert_eq!(trees[0].0.0, Look::Christmas);
        let (Val::Px(top), Val::Px(height)) = (trees[0].1.top, trees[0].1.height) else {
            panic!("{size:?}: {:?}", trees[0].1);
        };
        assert!(top >= 0.0 && top + height <= size.1 + 1.0, "{size:?}");
        assert_eq!(
            count::<Pane>(&mut app),
            1,
            "{size:?}: one drawing, one pane"
        );
        assert_eq!(
            count::<Outdoors>(&mut app),
            0,
            "{size:?}: nobody is outdoors"
        );
        assert_eq!(count::<Hangs>(&mut app), 0);
        assert_eq!(count::<Sky>(&mut app), 0);
        assert_eq!(count::<Wish>(&mut app), 0);
    }
}

#[test]
fn an_ordinary_evening_has_nothing_of_it() {
    let mut app = lobby((1920.0, 1080.0), "2026-10-12T20:00:00");
    pass(&mut app, 1.0);
    assert_eq!(count::<Tree>(&mut app), 0);
    assert_eq!(count::<Pane>(&mut app), 0);
    assert_eq!(count::<Hangs>(&mut app), 0);
    assert_eq!(count::<Sky>(&mut app), 0);
    assert!(!app.world().resource::<Holidays>().lively());
}

#[test]
fn midnight_brings_the_wish_the_fireworks_and_the_other_tree() {
    // The home, a small window and a phone.
    for size in [WINDOWS[0], WINDOWS[4], WINDOWS[5]] {
        let mut app = lobby(size, "2026-12-31T23:59:50");
        pass(&mut app, 8.5);
        assert_eq!(count::<Hangs>(&mut app), 1, "{size:?}");
        assert_eq!(number(&mut app), "2", "{size:?}");
        assert!(!wished(&mut app), "{size:?}");
        assert!(app.world().resource::<Holidays>().lively());
        pass(&mut app, 6.0);
        // 4.5 seconds into the new year.
        assert_eq!(count::<Sky>(&mut app), 1, "{size:?}");
        assert!(wished(&mut app), "{size:?}");
        let new = much(&app, Look::NewYear);
        assert!(
            new > 0.2 && new < 0.8,
            "{size:?}: a dissolve, not a cut: {new}"
        );
        assert_eq!(count::<Tree>(&mut app), 2, "{size:?}");
        // The frame says the year, where there is room for it.
        let framed = app.world().resource::<home::Home>().fit.is_some();
        pass(&mut app, 8.0);
        assert_eq!(count::<Tree>(&mut app), 1, "{size:?}");
        assert_eq!(
            count::<Pane>(&mut app),
            0,
            "{size:?}: nothing is before the fireworks"
        );
        assert_eq!(count::<Hangs>(&mut app), usize::from(framed), "{size:?}");
        if framed {
            assert_eq!(number(&mut app), "2027");
        }
        // Four minutes of it, a second a frame.
        pass_by(&mut app, 232.0, 1.0);
        assert_eq!(count::<Hangs>(&mut app), 0, "{size:?}");
        assert_eq!(count::<Sky>(&mut app), 0, "{size:?}: it is over");
        assert_eq!(count::<Wish>(&mut app), 0, "{size:?}");
        assert_eq!(count::<Pane>(&mut app), 1, "{size:?}: it freezes again");
        assert!(!app.world().resource::<Holidays>().lively());
    }
}

#[test]
fn whoever_comes_later_is_greeted_once_that_day() {
    let mut app = lobby((1920.0, 1080.0), "2027-01-02T10:00:00");
    app.init_resource::<ClientSettings>();
    pass(&mut app, 3.0);
    assert_eq!(count::<Sky>(&mut app), 1);
    assert_eq!(count::<Wish>(&mut app), 1);
    assert_eq!(number(&mut app), "2027");
    pass(&mut app, 12.0);
    assert_eq!(count::<Sky>(&mut app), 0);
    assert_eq!(count::<Hangs>(&mut app), 0);
    assert_eq!(count::<Wish>(&mut app), 0);
    let greeted = app.world().resource::<Holidays>().greeting.greeted();
    assert!(greeted.is_some());
    // Nothing of a clock that somebody set is kept.
    let settings = app.world().resource::<ClientSettings>();
    assert_eq!(settings.new_year_greeted, None);
}

/// Where the chat and the contacts lie in the lobby.
const WINDOW: i32 = crate::shellkit::tokens::z::PAGE + 2;

fn wish_lies(app: &mut App) -> i32 {
    let mut wishes = app
        .world_mut()
        .query_filtered::<&GlobalZIndex, With<Wish>>();
    wishes.single(app.world()).expect("the wish").0
}

/// It covers the controls of a page, so there it goes soon; back in the tavern
/// it is there for its whole time.
#[test]
fn the_wish_leaves_a_page_early() {
    let mut app = lobby((1920.0, 1080.0), "2026-12-31T23:59:58");
    let open = |app: &mut App, open| {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        if open {
            state.read_book(crate::lobby::Chapter::Overview);
        } else {
            state.shut_the_book();
        }
    };
    open(&mut app, true);
    pass(&mut app, 5.0);
    assert_eq!(count::<Wish>(&mut app), 1);
    assert!(wish_lies(&mut app) > WINDOW, "over the page");
    pass(&mut app, 6.0);
    assert_eq!(count::<Wish>(&mut app), 0);
    open(&mut app, false);
    pass(&mut app, 1.0);
    assert_eq!(count::<Wish>(&mut app), 1);
    assert!(wish_lies(&mut app) < WINDOW, "under the contacts");
    // A page that is opened now takes it along.
    open(&mut app, true);
    pass_by(&mut app, 0.3, 1.0 / 60.0);
    assert_eq!(count::<Wish>(&mut app), 0);
}

#[test]
fn less_motion_keeps_the_wish_and_leaves_the_fireworks_out() {
    let mut app = lobby((1920.0, 1080.0), "2027-01-02T10:00:00");
    app.world_mut()
        .resource_mut::<crate::prefs::Prefs>()
        .edit()
        .reduce_motion = true;
    pass(&mut app, 4.0);
    assert_eq!(count::<Sky>(&mut app), 0);
    assert_eq!(count::<Wish>(&mut app), 1);
    assert_eq!(count::<Pane>(&mut app), 0, "no frost is behind the wish");
}

#[test]
fn the_look_goes_on_the_seventh_and_dissolves() {
    let mut app = lobby((1920.0, 1080.0), "2027-01-06T23:59:55");
    app.world_mut().resource_mut::<Holidays>().shown = baylee_client_core::season::Shown::at(
        &baylee_client_core::season::Season::at(at("2027-01-06T23:59:55")),
    );
    pass(&mut app, 9.0);
    let new = much(&app, Look::NewYear);
    assert!(new > 0.1 && new < 0.9, "{new}");
    pass(&mut app, 6.0);
    assert_eq!(count::<Tree>(&mut app), 0);
}

#[test]
fn the_countdown_says_what_is_left() {
    for (left, said) in [
        (Some(Countdown::Hours(17, 4)), "17:04"),
        (Some(Countdown::Seconds(9)), "9"),
        (None, "2027"),
    ] {
        assert_eq!(says(left, 2027, Lang::De), said);
    }
    for lang in Lang::ALL {
        assert!(
            says(Some(Countdown::Minutes(42)), 2027, lang).contains("42"),
            "{lang:?}"
        );
    }
}

/// It once hung there as a dark panel while its frame was read.
#[test]
fn the_medallion_waits_for_its_frame() {
    let now = at("2026-12-31T23:59:30");
    let mut holidays = Holidays::starting(now, None);
    for _ in 0..50 {
        holidays.follow(now, STEP, true, false, true);
        assert!(holidays.counting.here() <= 0.0);
    }
    holidays.frame = true;
    holidays.follow(now, STEP, true, false, true);
    let first = holidays.counting.here();
    assert!(first > 0.0 && first < 0.5, "it fades in: {first}");
    assert!(holidays.counting.large() >= 1.0, "large as it is by now");
}

/// The digits' shadow once stayed black on the wall and went with a cut.
#[test]
fn the_medallion_fades_with_its_shadow() {
    let mut app = lobby(WINDOWS[0], "2026-12-31T23:59:30");
    pass(&mut app, 3.0);
    set(&mut app, "2027-01-01T00:00:00");
    let (mut fading, mut last) = (0, 1.0);
    for _ in 0..1200 {
        pass(&mut app, 0.05);
        let mut digits = app
            .world_mut()
            .query_filtered::<(&TextColor, &TextShadow), With<Number>>();
        let Ok((ink, shadow)) = digits.single(app.world()) else {
            break;
        };
        last = ink.alpha();
        fading += u32::from(last < 0.9);
        assert!(shadow.color.alpha() <= last, "{last}");
    }
    assert_eq!(count::<Number>(&mut app), 0);
    assert!(
        fading > 3 && last < 0.2,
        "{fading} frames, the last at {last}"
    );
}

#[test]
fn the_shaders_compile() {
    let globals = "struct Globals { time: f32, delta_time: f32, frame_count: u32 };";
    let input = "struct UiVertexOutput { @location(0) uv: vec2<f32>, @location(1) border_widths: vec4<f32>, @location(2) border_radius_x: vec4<f32>, @location(3) border_radius_y: vec4<f32>, @location(4) @interpolate(flat) size: vec2<f32>, @builtin(position) position: vec4<f32> };";
    let libraries = [
        ("bevy_ui_render/ui_vertex_output.wesl", input),
        ("bevy_render/globals.wesl", globals),
        (
            "baylee_client/lobby/home/painting.wesl",
            include_str!("../home/painting.wesl"),
        ),
    ];
    for (name, body) in [
        ("tree", include_str!("tree.wesl")),
        ("sky", include_str!("sky.wesl")),
        ("snow", include_str!("snow.wesl")),
        ("wish", include_str!("wish.wesl")),
    ] {
        crate::cardmat::testing::check_wesl(
            &libraries,
            &format!("baylee_client/lobby/season/{name}.wesl"),
            body,
        );
        assert!(!body.contains("fract(sin("), "{name}");
    }
}

/// A dialog is read and answered, and the wish lies over everything: it is
/// never drawn over one, neither one that was open when the show began nor
/// one that opens under it, and it comes back when the dialog is gone.
#[test]
fn the_wish_keeps_off_a_dialog() {
    use crate::shellkit::surfaces::ModalScrim;
    // A small window has the wish at its middle, where a sheet stands.
    for size in [WINDOWS[0], WINDOWS[4]] {
        let mut app = lobby(size, "2027-01-02T10:00:00");
        let dialog = app
            .world_mut()
            .spawn((ModalScrim, Node::default(), Visibility::Visible))
            .id();
        pass(&mut app, 3.0);
        assert_eq!(
            count::<Sky>(&mut app),
            1,
            "{size:?}: the fireworks are behind it"
        );
        assert!(!wished(&mut app), "{size:?}: over a dialog from the start");
        app.world_mut().entity_mut(dialog).despawn();
        pass(&mut app, 2.0);
        assert!(wished(&mut app), "{size:?}: back once it is gone");
        app.world_mut()
            .spawn((ModalScrim, Node::default(), Visibility::Visible));
        pass(&mut app, 2.0);
        assert!(!wished(&mut app), "{size:?}: a dialog opened under it");
    }
}

/// Whoever asked for less motion, or whose device draws at `Low`, gets no
/// fireworks: the four minutes then hold no frame rate up for them.
#[test]
fn a_show_nobody_draws_asks_for_no_frames() {
    let mut app = lobby((1920.0, 1080.0), "2027-01-01T00:00:40");
    // The look has turned by then: the show is all that moves.
    pass(&mut app, 10.0);
    assert_eq!(count::<Sky>(&mut app), 1);
    assert!(app.world().resource::<Holidays>().lively());
    app.world_mut()
        .resource_mut::<crate::prefs::Prefs>()
        .edit()
        .reduce_motion = true;
    pass(&mut app, 1.0);
    assert_eq!(count::<Sky>(&mut app), 0);
    assert!(app.world().resource::<Holidays>().show().is_some());
    assert!(!app.world().resource::<Holidays>().lively());
}

/// The sign-in as somebody finds it at this moment, its picture of the snow
/// there at once.
fn sign_in(now: &str) -> App {
    let mut app = lobby((1920.0, 1080.0), now);
    app.world_mut().resource_mut::<LobbyState>().lobby = default();
    app.update();
    assert!(app.world().resource::<crate::vista::FrontScene>().shown);
    app.world_mut().spawn((
        snow::Glass::bare(8.0),
        ComputedNode {
            size: Vec2::new(120.0, 40.0),
            ..default()
        },
        bevy::ui::UiGlobalTransform::from_xy(100.0, 1040.0),
        InheritedVisibility::VISIBLE,
    ));
    app.world_mut().spawn((
        snow::Glass::ledge(18.0),
        ComputedNode {
            size: Vec2::new(860.0, 500.0),
            ..default()
        },
        bevy::ui::UiGlobalTransform::from_xy(960.0, 600.0),
        InheritedVisibility::VISIBLE,
    ));
    let picture = app
        .world_mut()
        .resource_mut::<Assets<Image>>()
        .add(Image::default());
    app.world_mut().resource_mut::<Falling>().picture = Some(picture);
    app
}

/// What the snow at the sign-in is told.
fn falls(app: &mut App) -> Option<snow::SnowParams> {
    let mut snows = app
        .world_mut()
        .query_filtered::<&MaterialNode<SnowMaterial>, With<Outdoors>>();
    let handle = snows.iter(app.world()).next()?.0.clone();
    let materials = app.world().resource::<Assets<SnowMaterial>>();
    materials.get(&handle).map(|material| material.params)
}

/// Snow falls at the sign-in for as long as a tree stands in the tavern and on
/// no other day, under every panel, and lies on the one that has a ledge.
#[test]
fn it_snows_at_the_sign_in_from_december_to_the_sixth() {
    for (now, snows) in [
        ("2026-11-30T20:00:00", false),
        ("2026-12-01T00:00:10", true),
        ("2026-12-31T20:00:00", true),
        ("2027-01-02T10:00:00", true),
        ("2027-01-06T20:00:00", true),
        ("2027-01-07T00:00:10", false),
    ] {
        let mut app = sign_in(now);
        pass(&mut app, 0.5);
        let begins = falls(&mut app);
        assert_eq!(begins.is_some(), snows, "{now}");
        pass(&mut app, 3.0);
        let Some(params) = falls(&mut app) else {
            assert!(!snows, "{now}");
            continue;
        };
        assert!(begins.is_some_and(|b| b.look.x < 0.5), "{now}: it fades in");
        assert!(params.look.x >= 1.0 && params.look.w > 0.5, "{now}");
        let panel = params.panels[0] * 1080.0;
        assert!((panel - Vec4::new(530.0, 350.0, 860.0, 500.0)).length() < 0.1);
        assert_eq!((params.fades.x, params.fades.y), (1.0, 2.0), "{now}");
        assert!(params.panels[2..].iter().all(|panel| panel.z <= 0.0));
        let mut layers = app
            .world_mut()
            .query_filtered::<&GlobalZIndex, With<Outdoors>>();
        assert!(layers.iter(app.world()).all(|layer| layer.0 < 0), "{now}");
    }
}

/// The snow at the sign-in ends with the day, and with the way into the lobby.
#[test]
fn the_snow_goes_with_the_season_and_with_the_sign_in() {
    let mut app = sign_in("2026-12-31T23:59:55");
    pass(&mut app, 9.0);
    assert!(
        falls(&mut app).is_some_and(|snow| snow.look.x >= 1.0),
        "a new year ends no snow"
    );

    let mut app = sign_in("2027-01-06T23:59:55");
    pass(&mut app, 4.0);
    assert!(falls(&mut app).is_some_and(|snow| snow.look.x >= 1.0));
    pass(&mut app, 5.0);
    assert!(
        falls(&mut app).is_some_and(|snow| snow.look.x > 0.2 && snow.look.x < 0.9),
        "a dissolve, not a cut"
    );
    pass(&mut app, 6.0);
    assert!(falls(&mut app).is_none());

    let mut app = sign_in("2026-12-24T20:00:00");
    pass(&mut app, 3.0);
    let _ = app
        .world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .play_offline();
    pass(&mut app, 0.2);
    assert_eq!(count::<Outdoors>(&mut app), 0);
}

/// Whether a material of this kind is told anything anew in a second.
fn stirs<M: Asset>(app: &mut App) -> bool {
    use bevy::ecs::message::Messages;
    let mut read = app
        .world()
        .resource::<Messages<AssetEvent<M>>>()
        .get_cursor_current();
    (0..10).any(|_| {
        pass(app, STEP);
        let told = app.world().resource::<Messages<AssetEvent<M>>>();
        read.read(told)
            .any(|event| matches!(event, AssetEvent::Modified { .. }))
    })
}

/// Whoever asked for less motion sees one moment of the snow, there at once,
/// and a tree none of whose lights flickers.
#[test]
fn less_motion_makes_the_snow_and_the_glimmer_a_still_picture() {
    let less = |app: &mut App| {
        app.world_mut()
            .resource_mut::<crate::prefs::Prefs>()
            .edit()
            .reduce_motion = true;
    };
    let mut app = sign_in("2026-12-24T20:00:00");
    less(&mut app);
    pass(&mut app, 0.2);
    let snow = falls(&mut app).expect("it lies there");
    assert!(snow.look.x >= 1.0 && snow.look.y <= 0.0, "{snow:?}");
    assert!(!stirs::<SnowMaterial>(&mut app));

    let mut app = lobby((1920.0, 1080.0), "2026-12-24T20:00:00");
    less(&mut app);
    pass(&mut app, 9.0);
    assert!(!stirs::<SnowMaterial>(&mut app));
    assert!(!stirs::<TreeMaterial>(&mut app));
    let world = app.world_mut();
    let mut panes = world.query_filtered::<&MaterialNode<SnowMaterial>, With<Pane>>();
    let pane = panes.single(world).expect("a pane").0.clone();
    let mut trees = world.query::<&MaterialNode<TreeMaterial>>();
    let tree = trees.single(world).expect("a tree").0.clone();
    // The shaders take the moment for the clock then (`look.y`).
    let panes = world.resource::<Assets<SnowMaterial>>();
    assert!(panes.get(&pane).is_some_and(|m| m.params.look.y <= 0.0));
    let trees = world.resource::<Assets<TreeMaterial>>();
    assert!(trees.get(&tree).is_some_and(|m| m.params.look.y <= 0.0));
}

/// `Low` has the tree and neither snow nor frost, also when it is chosen while
/// both are there.
#[test]
fn low_has_no_snow() {
    let low = || {
        let mut in_use = crate::quality::InUse::default();
        in_use.0.effects = baylee_client_core::graphics::Effects::Low;
        in_use
    };
    let mut app = sign_in("2026-12-24T20:00:00");
    app.insert_resource(low());
    pass(&mut app, 3.0);
    assert!(falls(&mut app).is_none());
    assert!(app.world().resource::<Falling>().picture.is_none());

    let mut app = lobby((1920.0, 1080.0), "2026-12-24T20:00:00");
    pass(&mut app, 9.0);
    assert_eq!(count::<Pane>(&mut app), 1);
    app.insert_resource(low());
    pass(&mut app, 4.0);
    assert_eq!(count::<Pane>(&mut app), 0);
    assert_eq!(count::<Tree>(&mut app), 1);
    assert!(!stirs::<TreeMaterial>(&mut app));
}

/// The open guest book lies over the whole table, and no snow lies on it.
#[test]
fn no_frost_is_before_the_guest_book() {
    let mut app = lobby((1920.0, 1080.0), "2026-12-24T20:00:00");
    pass(&mut app, 9.0);
    assert_eq!(count::<Pane>(&mut app), 1);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .read_book(baylee_client_core::lobby::profilebook::Chapter::Overview);
    pass(&mut app, 4.0);
    let drawn = app.world().resource::<home::Heat>().drawn();
    assert_eq!(drawn, baylee_client_core::lobby::home::View::Book);
    assert_eq!(count::<Pane>(&mut app), 0);
}

/// Nor does the countdown hang in its pages. It hung over the names of the decks.
#[test]
fn no_countdown_is_in_the_guest_book() {
    let mut app = lobby((1920.0, 1080.0), "2026-12-31T20:00:00");
    app.world_mut().resource_mut::<Holidays>().frame = true;
    pass(&mut app, 3.0);
    assert_eq!(count::<Hangs>(&mut app), 1);
    let book = |app: &mut App, open: bool| {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        if open {
            state.read_book(baylee_client_core::lobby::profilebook::Chapter::Decks);
        } else {
            state.shut_the_book();
        }
        // It leaves with the room's painting, which lies over the pages by then.
        let mut faint = 1.0_f32;
        for _ in 0..180 {
            pass(app, 1.0 / 60.0);
            let world = app.world_mut();
            let raised = world.resource::<home::Heat>().over_the_page();
            let mut hangs = world.query_filtered::<(&GlobalZIndex, &ImageNode), With<Hangs>>();
            if let (Some(left), Ok((layer, image))) = (raised, hangs.single(world)) {
                assert_eq!(*layer, home::OVER_THE_RAISED);
                assert!(image.color.alpha() <= left + 0.35, "{left}");
                faint = faint.min(image.color.alpha());
            }
        }
        assert!(!open || faint < 0.5, "{faint}");
        count::<Hangs>(app)
    };
    assert_eq!(book(&mut app, true), 0);
    assert_eq!(book(&mut app, false), 1, "and it is back in the tavern");
}

/// Every light of December's tables lies on what was painted there: a flame
/// where it is bright, a ball on glass, a flash on a painted highlight.
#[test]
fn every_light_lies_on_its_painting() {
    use baylee_client_core::season::lights::{Kind, Lights};
    use bevy::asset::RenderAssetUsages;
    use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
    let read = |bytes: &[u8]| {
        Image::from_buffer(
            bytes,
            ImageType::Extension("webp"),
            CompressedImageFormats::NONE,
            false,
            ImageSampler::Default,
            RenderAssetUsages::default(),
        )
        .expect("a picture")
    };
    macro_rules! holiday {
        ($name:literal) => {
            (
                include_str!(concat!(
                    "../../../../../art/baylee/lobby/holiday/",
                    $name,
                    ".json"
                )),
                read(include_bytes!(concat!(
                    "../../../assets/scenes/lobby/holiday/",
                    $name,
                    ".webp"
                ))),
                read(include_bytes!(concat!(
                    "../../../assets/scenes/lobby/holiday/",
                    $name,
                    "-glimmer.webp"
                ))),
            )
        };
    }
    for (table, painting, glimmer) in [holiday!("christmas"), holiday!("christmas-branches")] {
        let size = painting.size_f32();
        assert_eq!(size, glimmer.size_f32());
        let wide = size.x / size.y;
        let lights = Lights::read(table, wide).expect("ours");
        // The most of what `value` reads within this many pixels of a light.
        let most = |of: &Image, at: (f32, f32), reach: i32, value: fn(Srgba) -> f32| {
            let middle = (Vec2::from(at) * size.y).as_ivec2();
            let near =
                (-reach..=reach).flat_map(|y| (-reach..=reach).map(move |x| IVec2::new(x, y)));
            near.filter_map(|off| {
                let at = (middle + off).max(IVec2::ZERO).as_uvec2();
                let colour = of.get_color_at(at.x, at.y).ok()?;
                // The bytes themselves, whatever the format calls them.
                let LinearRgba {
                    red,
                    green,
                    blue,
                    alpha,
                } = colour.into();
                Some(value(Srgba::new(red, green, blue, alpha)))
            })
            .fold(0.0, f32::max)
        };
        for light in &lights.all {
            let there = match light.kind {
                Kind::Candle => {
                    most(&painting, light.at, 2, |c| c.red.min(c.green) * c.alpha) > 0.7
                }
                Kind::Ball | Kind::Star => most(&glimmer, light.at, 3, |c| c.alpha) > 0.3,
                Kind::Spark => most(&glimmer, light.at, 4, |c| c.blue) > 0.4,
                Kind::Lamp => true,
            };
            assert!(there, "{light:?}");
        }
    }
}
