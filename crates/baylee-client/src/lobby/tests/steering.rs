//! Every control of every screen by a direction alone (`docs/input.md`): what
//! no step leads to, a controller cannot reach. Laid out with the shipped
//! faces, at a desk and on the two telephones the pictures are taken at.

use std::collections::BTreeSet;

use baylee_client_core::settings_map::Section;
use bevy::camera::RenderTargetInfo;
use bevy::ecs::system::RunSystemOnce;

use super::*;
use crate::shellkit::InputClass;
use crate::shellkit::focus::Stop;
use crate::shellkit::focus::spatial::{Steer, leads};
use baylee_client_core::padfamily::PadFamily;
use baylee_client_core::padmap::Way;

/// A window's size and what its layout is made for.
type Shape = (f32, f32, InputClass);

/// The front door with the interface laid out, in a window of this shape.
fn front_door((wide, high, class): Shape) -> App {
    let mut app = headless();
    app.insert_resource(class);
    app.add_plugins((
        bevy::asset::AssetPlugin::default(),
        bevy::text::TextPlugin,
        bevy::ui::UiPlugin,
        bevy::window::WindowPlugin {
            primary_window: None,
            ..default()
        },
        bevy::input::InputPlugin,
        bevy::picking::DefaultPickingPlugins,
    ))
    .init_asset::<Image>()
    .init_asset::<bevy::image::TextureAtlasLayout>();
    let mut store = app.world_mut().resource_mut::<Assets<Font>>();
    let mut load = |file: &str| {
        let path = format!("{}/assets/fonts/{file}", env!("CARGO_MANIFEST_DIR"));
        store.add(Font::from_bytes(std::fs::read(path).expect(file)))
    };
    let fonts = UiFonts {
        text: load("AlegreyaSans-Regular.ttf"),
        medium: load("AlegreyaSans-Medium.ttf"),
        bold: load("AlegreyaSans-Bold.ttf"),
        icons: load("fa-solid-900.ttf"),
        signs: load("BayleeSigns.ttf"),
        ..default()
    };
    app.insert_resource(fonts);
    let size = Vec2::new(wide, high);
    app.add_systems(PreUpdate, move |mut cameras: Query<&mut Camera>| {
        for mut camera in &mut cameras {
            camera.computed.target_info = Some(RenderTargetInfo {
                physical_size: size.as_uvec2(),
                scale_factor: 1.0,
            });
        }
    });
    sized(&mut app, wide);
    let mut windows = app.world_mut().query::<&mut Window>();
    for mut window in windows.iter_mut(app.world_mut()) {
        window.resolution.set(wide, high);
    }
    app
}

/// The same with somebody signed in.
fn laid_out(window: Shape) -> App {
    let mut app = front_door(window);
    stocked(&mut app);
    settle(&mut app);
    app
}

/// The stops of what is on show that some other one cannot be walked to from.
fn cut_off(app: &mut App) -> Vec<String> {
    for _ in 0..4 {
        app.update();
    }
    let graph = app.world_mut().run_system_once(leads).expect("the steps");
    assert!(graph.len() > 1, "nothing was laid out");
    let named = |at: usize| format!("{}.{}", graph[at].0.id, graph[at].0.item);
    let to = |at: usize| {
        graph[at]
            .1
            .iter()
            .flatten()
            .filter_map(|stop| graph.iter().position(|(other, _)| other == stop))
            .collect::<Vec<_>>()
    };
    let reached = |from: usize, backwards: bool| {
        let mut seen = BTreeSet::from([from]);
        let mut left = vec![from];
        while let Some(at) = left.pop() {
            let next = if backwards {
                (0..graph.len())
                    .filter(|other| to(*other).contains(&at))
                    .collect()
            } else {
                to(at)
            };
            left.extend(next.into_iter().filter(|next| seen.insert(*next)));
        }
        seen
    };
    let (there, back) = (reached(0, false), reached(0, true));
    (0..graph.len())
        .filter(|at| !there.contains(at) || !back.contains(at))
        .map(named)
        .collect()
}

/// Walks one window through the screens and says where a control is cut off.
fn walk_the_screens(window: Shape) {
    let mut cut = Vec::new();
    let mut note = |screen: String, app: &mut App| {
        assert_eq!(*app.world().resource::<InputClass>(), window.2, "{screen}");
        let off = cut_off(app);
        if !off.is_empty() {
            cut.push(format!("{screen}: {}", off.join(" ")));
        }
    };
    note("the front door".into(), &mut front_door(window));
    let mut app = laid_out(window);
    note("play".into(), &mut app);
    press(&mut app, Press::Play(PlayPress::CreateTable));
    note("a new table".into(), &mut app);
    let mut app = laid_out(window);
    to_decks(&mut app);
    note("decks".into(), &mut app);
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    state.build = crate::buildui::BuildUi::opened();
    state.lobby.build_deck();
    state.lobby.builder_mut().add(0, Zone::Main);
    note("the deck builder".into(), &mut app);
    let mut app = laid_out(window);
    press(&mut app, Press::Settings(SettingsPress::OpenSettings));
    for section in Section::ALL {
        press(&mut app, Press::Settings(SettingsPress::Section(section)));
        note(format!("settings {section:?}"), &mut app);
    }
    assert!(cut.is_empty(), "{}", cut.join("\n"));
}

#[test]
fn every_control_can_be_walked_to_at_a_desk() {
    walk_the_screens((1280.0, 720.0, InputClass::Pointer));
}

/// A window of a telephone's size on a desk is laid out for a mouse.
#[test]
fn every_control_can_be_walked_to_in_a_small_window() {
    walk_the_screens((844.0, 390.0, InputClass::Pointer));
}

#[test]
fn every_control_can_be_walked_to_on_a_long_phone() {
    walk_the_screens((915.0, 412.0, InputClass::Touch));
}

#[test]
fn every_control_can_be_walked_to_on_a_phone() {
    walk_the_screens((844.0, 390.0, InputClass::Touch));
}

#[test]
fn every_control_can_be_walked_to_on_a_tablet() {
    walk_the_screens((1180.0, 820.0, InputClass::Touch));
}

/// A key of the shell that a controller's button presses, with the word that it
/// is in hand, as `pad::shell` sends both.
fn pad_key(app: &mut App, code: KeyCode, logical: Key) {
    use crate::shellkit::hands::PadSign;
    let down = pressed(code, logical);
    let up = KeyboardInput {
        state: bevy::input::ButtonState::Released,
        ..down.clone()
    };
    app.world_mut().write_message(down);
    app.world_mut()
        .write_message(PadSign::Used(PadFamily::Neutral));
    app.update();
    app.world_mut().write_message(up);
    app.update();
}

/// The control of this name on show.
fn place(app: &mut App, id: &str, item: u16) -> Option<Entity> {
    let mut stops = app.world_mut().query::<(Entity, &Stop)>();
    stops
        .iter(app.world())
        .find(|(_, stop)| stop.id == id && stop.item == item)
        .map(|(entity, _)| entity)
}

/// Puts the ring there, seen as after a step: the builder's cursor follows no
/// other.
fn ring(app: &mut App, on: Entity) {
    app.insert_resource(bevy::input_focus::InputFocusVisible(true));
    app.world_mut()
        .resource_mut::<bevy::input_focus::InputFocus>()
        .set(on, bevy::input_focus::FocusCause::Navigated);
    app.update();
}

/// The deck's rows are one stop with a cursor in it. Past the last of them lies
/// what is wrong with the deck.
#[test]
fn a_controller_goes_on_from_the_last_row_of_a_deck() {
    let mut app = laid_out((1280.0, 720.0, InputClass::Pointer));
    to_decks(&mut app);
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    state.build = crate::buildui::BuildUi::opened();
    state.lobby.build_deck();
    state.lobby.builder_mut().add(0, Zone::Main);
    settle(&mut app);
    let rows = place(&mut app, "deck", 0).expect("the deck's rows");
    ring(&mut app, rows);
    let here = |app: &App| {
        let focus = app.world().resource::<bevy::input_focus::InputFocus>();
        let stop = focus.get().and_then(|at| app.world().get::<Stop>(at));
        stop.map(|stop| stop.id)
    };
    assert_eq!(here(&app), Some("deck"));
    let down = Way::Down;
    app.world_mut().write_message(Steer {
        way: down,
        pad: true,
    });
    app.update();
    pad_key(&mut app, KeyCode::ArrowDown, Key::ArrowDown);
    settle(&mut app);
    assert_eq!(here(&app), Some("check"));
}

/// With a controller the ring passes over the choices of a new table, and the
/// button that accepts chooses the one it stands on, and does not open it.
#[test]
fn a_controller_passes_over_a_choice_and_accept_takes_it() {
    use baylee_client_core::lobby::play::Template;

    let mut app = laid_out((1280.0, 720.0, InputClass::Pointer));
    press(&mut app, Press::Play(PlayPress::CreateTable));
    settle(&mut app);
    let template = |app: &App| {
        let state = app.world().resource::<LobbyState>();
        state.play.sheet.as_ref().map(|(draft, _)| draft.template)
    };
    let first = place(&mut app, "templates", 0).expect("the first template");
    ring(&mut app, first);
    pad_key(&mut app, KeyCode::ArrowRight, Key::ArrowRight);
    let second = place(&mut app, "templates", 1);
    assert_eq!(
        app.world()
            .resource::<bevy::input_focus::InputFocus>()
            .get(),
        second,
        "the ring went on"
    );
    assert_eq!(template(&app), Some(Template::Commander), "nothing chosen");
    pad_key(&mut app, KeyCode::Enter, Key::Enter);
    assert_eq!(template(&app), Some(Template::Duel), "accept chose it");
}
