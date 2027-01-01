//! Every control of every screen by a direction alone
//! (`docs/client/input.md`): what no step leads to, a controller cannot
//! reach. Laid out with the shipped faces, at a desk and on the two
//! telephones the pictures are taken at.

use std::collections::BTreeSet;

use baylee_client_core::settings_map::Section;
use bevy::camera::RenderTargetInfo;
use bevy::ecs::system::RunSystemOnce;
use bevy::time::TimeUpdateStrategy;

use super::*;
use crate::shellkit::InputClass;
use crate::shellkit::controls::Disabled;
use crate::shellkit::focus::Stop;
use crate::shellkit::focus::spatial::{Steer, leads};
use baylee_client_core::padfamily::PadFamily;
use baylee_client_core::padmap::Way;

/// A window's size and what its layout is made for.
pub(super) type Shape = (f32, f32, InputClass);

/// The front door with the interface laid out, in a window of this shape.
pub(super) fn front_door((wide, high, class): Shape) -> App {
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
    // A quick machine and a busy one see the same picture.
    app.insert_resource(TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_millis(100),
    ));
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
    // The gateways' cards take up to 0.4 s to stand, and move for at most
    // 50 ms of a frame.
    for _ in 0..9 {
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
    let cut: Vec<String> = (0..graph.len())
        .filter(|at| !there.contains(at) || !back.contains(at))
        .map(named)
        .collect();
    if !cut.is_empty() {
        // Said with the failure, or nobody can tell what stood in the way.
        for (at, (stop, _)) in graph.iter().enumerate() {
            let led: Vec<_> = to(at).into_iter().map(named).collect();
            println!("{} leads to {}", named(at), led.join(" "));
            let mut boxes = app
                .world_mut()
                .query::<(&Stop, &ComputedNode, &UiGlobalTransform)>();
            for (_, node, place) in boxes.iter(app.world()).filter(|(s, ..)| *s == stop) {
                println!("    {} at {}", node.size(), place.translation);
            }
        }
    }
    cut
}

/// The form stands over whatever leaves the column at its left, and a version is
/// as long as it is.
#[test]
fn a_long_version_leaves_about_beside_the_form() {
    let mut app = front_door((1048.0, 484.0, InputClass::Touch));
    settle(&mut app);
    let version = press_target(&mut app, Press::Front(FrontPress::OpenChangelog));
    let mut texts = app.world_mut().query::<(&ChildOf, &mut Text)>();
    let (_, mut said) = texts
        .iter_mut(app.world_mut())
        .find(|(of, text)| of.parent() == version && text.0 == baylee_build::VERSION)
        .expect("the version");
    // A build out of a checkout has a number of its own beside the version.
    said.0 = if baylee_build::BUILD_NUMBER.is_empty() {
        "10.12.14-beta.o12 #123456".into()
    } else {
        "10.12.14-beta.o12".into()
    };
    settle(&mut app);
    // The legal line opens the same page, so the button is asked for by its mark.
    let mut pills = app
        .world_mut()
        .query_filtered::<Entity, With<super::super::front::door::InfoPill>>();
    let about = pills.single(app.world()).expect("About");
    let submit = press_target(&mut app, Press::Front(FrontPress::Submit));
    let across = |at: Entity| {
        let half = app.world().get::<ComputedNode>(at).unwrap().size().x / 2.0;
        let middle = app.world().get::<UiGlobalTransform>(at).unwrap();
        (middle.translation.x - half, middle.translation.x + half)
    };
    let form = across(submit).0;
    for (what, at) in [("version", version), ("About", about)] {
        let (from, to) = across(at);
        assert!(
            from >= 0.0 && to <= form,
            "{what}: {from} to {to}, form at {form}"
        );
    }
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
    let mut app = front_door(window);
    for many in [0, 1, 2, 9] {
        super::gateways::choosing(&mut app, many);
        note(format!("{many} gateways"), &mut app);
        if many > 0 {
            press(&mut app, Press::Front(FrontPress::AddPanel(true)));
            note(format!("{many} gateways, one to add"), &mut app);
            press(&mut app, Press::Front(FrontPress::AddPanel(false)));
        }
        let menu = super::super::menus::ShellMenu::Gateway(0);
        app.world_mut().resource_mut::<LobbyState>().menu = (many > 0).then_some(menu);
        note(format!("{many} gateways, a menu"), &mut app);
        app.world_mut().resource_mut::<LobbyState>().menu = None;
    }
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
    app.world_mut().write_message(PadSign::Keys(1));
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

#[test]
fn deck_board_keeps_a_card_and_the_tray_in_reach() {
    use crate::buildui::board::Action;
    for window in [
        (1600., 900., InputClass::Pointer),
        (844., 390., InputClass::Touch),
        (915., 412., InputClass::Touch),
    ] {
        let mut app = laid_out(window);
        to_decks(&mut app);
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.build = crate::buildui::BuildUi::opened();
        state.lobby.build_deck();
        state.lobby.builder_mut().add(0, Zone::Main);
        settle(&mut app);
        press(&mut app, Action::View(true).press());
        let mut original = None;
        for tray in [false, true] {
            if tray {
                press(&mut app, Action::Tray.press());
            }
            let off = cut_off(&mut app);
            let mut query =
                app.world_mut()
                    .query::<(Entity, &Press, &ComputedNode, &bevy::ui::UiGlobalTransform)>();
            let mut pool = false;
            let mut picture = None;
            for (id, press, node, at) in query.iter(app.world()) {
                let Press::Build(action) = press else {
                    continue;
                };
                match action {
                    BuildPress::Board(Action::Select(_)) => picture = Some(id),
                    BuildPress::AddFromPool(..) if node.size().y > 0. => {
                        pool = true;
                        continue;
                    }
                    BuildPress::Board(
                        Action::View(_) | Action::Tray | Action::Side | Action::History(_),
                    ) => {}
                    _ => continue,
                }
                assert!(
                    node.size().min_element() >= 28.
                        && (0.0..window.0).contains(&at.translation.x)
                        && (0.0..window.1).contains(&at.translation.y),
                    "{window:?} {press:?} {:?} at {:?}",
                    node.size(),
                    at.translation
                );
            }
            assert_eq!(pool, tray, "{window:?}");
            let id = picture.expect("card laid out");
            assert_eq!(*original.get_or_insert(id), id, "a resize retains the card");
            assert!(off.is_empty(), "{window:?} {off:?}");
        }
    }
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
    let here = |app: &App| here(app).map(|stop| stop.id);
    assert_eq!(here(&app), Some("deck"));
    app.world_mut().write_message(Steer::Step(Way::Down));
    app.update();
    pad_key(&mut app, KeyCode::ArrowDown, Key::ArrowDown);
    settle(&mut app);
    assert_eq!(here(&app), Some("check"));
}

/// With a controller the ring passes over the choices of a new table, and the
/// button that accepts chooses the one it stands on, and does not open it.
#[test]
fn a_controller_passes_over_a_choice_and_accept_takes_it() {
    use baylee_client_core::lobby::play::Kind;

    let mut app = laid_out((1280.0, 720.0, InputClass::Pointer));
    press(&mut app, Press::Play(PlayPress::CreateTable));
    settle(&mut app);
    let kind = |app: &App| {
        let state = app.world().resource::<LobbyState>();
        state.play.sheet.as_ref().map(|(draft, _)| draft.kind)
    };
    let first = place(&mut app, "kinds", 0).expect("the first type");
    ring(&mut app, first);
    pad_key(&mut app, KeyCode::ArrowRight, Key::ArrowRight);
    let second = place(&mut app, "kinds", 1);
    assert_eq!(
        app.world()
            .resource::<bevy::input_focus::InputFocus>()
            .get(),
        second,
        "the ring went on"
    );
    assert_eq!(kind(&app), Some(Kind::FreeForAll), "nothing chosen");
    pad_key(&mut app, KeyCode::Enter, Key::Enter);
    assert_eq!(kind(&app), Some(Kind::Teams), "accept chose it");
}

/// What has the focus.
fn here(app: &App) -> Option<Stop> {
    let focus = app.world().resource::<bevy::input_focus::InputFocus>();
    focus
        .get()
        .and_then(|at| app.world().get::<Stop>(at))
        .copied()
}

/// Types a key as the window sends it, with others held.
pub(super) fn typed(app: &mut App, code: KeyCode, logical: Key, held: &[(KeyCode, Key)]) {
    let state = bevy::input::ButtonState::Released;
    let all = || held.iter().cloned().chain([(code, logical.clone())]);
    for (code, key) in all() {
        app.world_mut().write_message(pressed(code, key));
    }
    app.update();
    for (code, key) in all() {
        app.world_mut().write_message(KeyboardInput {
            state,
            ..pressed(code, key)
        });
    }
    app.update();
}

/// Presses the arrows up and down on every control of a screen and says where
/// the focus left for another control.
fn led_astray(app: &mut App, screen: &str) -> Vec<String> {
    settle(app);
    let graph = app.world_mut().run_system_once(leads).expect("the steps");
    assert!(graph.len() > 1, "{screen}: nothing was laid out");
    let mut astray = Vec::new();
    for (stop, _) in graph {
        for (code, key) in [
            (KeyCode::ArrowDown, Key::ArrowDown),
            (KeyCode::ArrowUp, Key::ArrowUp),
        ] {
            let Some(at) = place(app, stop.id, stop.item) else {
                continue;
            };
            // An arrow before may have chosen what turns this one off, as the
            // album's first page does its "back". No ring stands there.
            if app.world().entity(at).contains::<Disabled>() {
                continue;
            }
            ring(app, at);
            typed(app, code, key, &[]);
            let now = here(app).map(|stop| stop.id);
            if now.is_some_and(|now| now != stop.id) {
                astray.push(format!("{screen}: {code:?} {} -> {now:?}", stop.id));
            }
        }
    }
    astray
}

/// Only a controller walks by the side a control lies on. Whoever plays with a
/// mouse and a keyboard notices nothing of it: an arrow key scrolls the terms,
/// moves a slider and picks from a list, and the focus stays where it was, so
/// that `Enter` presses what it pressed before.
#[test]
fn an_arrow_key_leads_the_focus_nowhere_new() {
    let desk = (1280.0, 720.0, InputClass::Pointer);
    let long = "A paragraph of the terms.\n\n".repeat(80);
    let mut app = super::front_terms::stale_in(front_door(desk), false, &long);
    let mut astray = led_astray(&mut app, "the terms");
    // The walk ends on whichever control the client keeps last.
    let accept = place(&mut app, "accept", 0).expect("the terms' own button");
    ring(&mut app, accept);
    typed(&mut app, KeyCode::Enter, Key::Enter, &[]);
    let sheet = super::front_terms::sheet(&app);
    assert!(
        matches!(&sheet, baylee_client_core::terms::Sheet::Reading(r) if !r.sending),
        "{sheet:?}"
    );
    let mut app = laid_out(desk);
    app.insert_resource(crate::settings::ClientSettings::default());
    typed(&mut app, KeyCode::F8, Key::F8, &[]);
    super::report::form_is_up(&mut app);
    astray.extend(led_astray(&mut app, "the report"));
    let mut app = laid_out(desk);
    press(&mut app, Press::Settings(SettingsPress::OpenSettings));
    for section in Section::ALL {
        press(&mut app, Press::Settings(SettingsPress::Section(section)));
        astray.extend(led_astray(&mut app, &format!("settings {section:?}")));
    }
    let mut app = laid_out(desk);
    let album = crate::lobby::memorial::MemorialPress::Open;
    press(&mut app, Press::Memorial(album));
    astray.extend(led_astray(&mut app, "the album"));
    assert!(astray.is_empty(), "{}", astray.join("\n"));
}

/// The settings are left by a controller's button and by no new key: `Alt+←`
/// is the deck builder's.
#[test]
fn a_controller_leaves_the_settings_and_no_key_does() {
    use crate::pad::PadAsks;
    use baylee_client_core::padmap::Ask;
    let mut app = laid_out((1280.0, 720.0, InputClass::Pointer));
    app.insert_resource(PadAsks::default());
    press(&mut app, Press::Settings(SettingsPress::OpenSettings));
    let open = |app: &App| app.world().resource::<LobbyState>().settings_open();
    settle(&mut app);
    assert!(open(&app));
    let alt = [(KeyCode::AltLeft, Key::Alt)];
    typed(&mut app, KeyCode::ArrowLeft, Key::ArrowLeft, &alt);
    settle(&mut app);
    assert!(open(&app), "a key left them");
    app.world_mut().resource_mut::<PadAsks>().shell = vec![Ask::Leave];
    app.update();
    app.world_mut().resource_mut::<PadAsks>().shell.clear();
    settle(&mut app);
    assert!(!open(&app), "the button did not");
}

/// The front door says on its gear which button opens the settings, and the
/// first time a controller opens them they show what is a controller's. After
/// that they stand where they were left, and for a mouse always.
#[test]
fn a_controller_finds_its_own_settings_first() {
    use crate::pad::PadAsks;
    use crate::shellkit::hands::Hands;
    use crate::shellkit::prompt::Prompt;
    use baylee_client_core::padfamily::PadFamily;
    use baylee_client_core::padmap::Ask;
    use baylee_client_core::settings_map::Section;
    use baylee_client_core::shellkeys::ShellAction;
    let mut app = front_door((1280.0, 720.0, InputClass::Pointer));
    settle(&mut app);
    app.insert_resource(PadAsks::default());
    let on_the_gear = |app: &mut App| {
        let mut gears = app.world_mut().query::<(Entity, &Stop)>();
        let gear = gears
            .iter(app.world())
            .find_map(|(at, stop)| (stop.id == "settings").then_some(at))
            .expect("the gear");
        let mut hints = app
            .world_mut()
            .query_filtered::<(&Node, &ChildOf), With<Prompt>>();
        hints
            .iter(app.world())
            .find_map(|(node, of)| (of.parent() == gear).then_some(node.display))
            .expect("its button")
    };
    assert_eq!(on_the_gear(&mut app), Display::None, "a mouse is in hand");
    app.insert_resource(Hands::Pad(PadFamily::Neutral));
    settle(&mut app);
    assert_eq!(on_the_gear(&mut app), Display::Flex);
    let open = |app: &mut App, by_pad: bool| {
        if by_pad {
            let ask = Ask::Act(ShellAction::OpenSettings);
            app.world_mut().resource_mut::<PadAsks>().shell = vec![ask];
        }
        app.world_mut()
            .write_message(crate::shellkit::keys::ShellFired(ShellAction::OpenSettings));
        app.update();
        app.world_mut().resource_mut::<PadAsks>().shell.clear();
        settle(app);
        let state = app.world().resource::<LobbyState>();
        assert!(state.settings_open());
        let section = state.settings_section();
        press(app, Press::Settings(SettingsPress::CloseSettings));
        settle(app);
        section
    };
    assert_eq!(open(&mut app, false), Section::Graphics);
    assert_eq!(open(&mut app, true), Section::Controls);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .set_settings_section(Section::Audio);
    assert_eq!(open(&mut app, true), Section::Audio);
}
