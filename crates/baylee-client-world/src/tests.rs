//! Reconciliation and scene transitions without a gateway or an account.
//! Only the opt-in landscape capture needs a GPU.

#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
mod landscapes;

use baylee_world_engine::World as Content;
use baylee_world_protocol::{Actor, Appearance, Character, Event, Snapshot};
use bevy::input::mouse::MouseWheel;
use uuid::Uuid;

use super::*;

pub(super) fn guest(at: Point) -> Actor {
    Actor {
        id: Uuid::now_v7(),
        name: "Guest".into(),
        appearance: Appearance::default(),
        at,
        equipped: Vec::new(),
        busy: false,
    }
}

pub(super) fn snapshot(zone: Zone) -> Snapshot {
    let source = Content::builtin().expect("shipped realm");
    let area = source.zone(zone);
    Snapshot {
        routes: source.atlas(),
        exits: area.exits.clone(),
        obstacles: area.obstacles.clone(),
        scenery: area.scenery.clone(),
        enemy_setup: vec![],
        enemy_rpg: vec![],
        quest_zone: Some(Zone::Town),
        me: Character {
            name: String::new(),
            rpg: baylee_world_protocol::rpg::Rpg::default(),
            decks: Default::default(),
            archived_decks: Default::default(),
            met: vec![],
            tale: vec![],
            id: Uuid::now_v7(),
            revision: 1,
            appearance: Appearance::default(),
            starter: 0,
            zone,
            at: area.spawn,
            gold: 0,
            inventory: vec![],
            equipped: vec![],
            completed: vec![],
            active: None,
            won: false,
            earned: false,
            victories: 0,
            cards: vec![],
            bag: vec![],
            drops: vec![],
            portal: None,
        },
        actors: vec![],
        npcs: area.npcs.clone(),
        exit: area.exit,
        quest: source.quests().first().cloned(),
        party: vec![],
        arenas: vec![],
        invitation: None,
        proposal: None,
        trade: None,
        battling: false,
        paused: false,
    }
}

fn count<T: Component>(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query::<&T>().iter(world).count()
}

fn scene() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, WorldScenePlugin))
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .init_resource::<Assets<Image>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .add_message::<MouseWheel>();
    app
}

#[test]
fn editor_zone_and_table_take_turns_holding_the_camera() {
    use bevy::anti_alias::contrast_adaptive_sharpening::ContrastAdaptiveSharpening;
    use bevy::camera::RenderTarget;

    let active_camera = |app: &mut App| {
        let world = app.world_mut();
        world
            .query_filtered::<Entity, With<WorldCamera>>()
            .single(world)
            .unwrap()
    };
    let mut app = scene();
    app.update();
    assert_eq!(count::<WorldCamera>(&mut app), 0);
    app.insert_resource(WorldClient {
        phase: Phase::Editor,
        ..default()
    });
    app.update();
    assert_eq!(count::<WorldCamera>(&mut app), 1);
    assert_eq!(count::<actors::Hero>(&mut app), 1);
    let mut previous = active_camera(&mut app);
    let assert_retired = |app: &App, id: Entity| {
        let camera = app.world().entity(id);
        assert!(camera.contains::<camera::Retired>());
        assert!(!camera.contains::<WorldCamera>());
        assert!(!camera.contains::<ChildOf>() && !camera.contains::<Children>());
        assert!(!camera.get::<Camera>().unwrap().is_active);
        assert!(!camera.get::<ContrastAdaptiveSharpening>().unwrap().enabled);
        assert!(matches!(
            camera.get::<RenderTarget>(),
            Some(RenderTarget::None { .. })
        ));
    };
    let overlay = app.world_mut().spawn(UiTargetCamera(previous)).id();
    let lobby = app.world_mut().spawn_empty().id();
    let other = app.world_mut().spawn(UiTargetCamera(lobby)).id();
    for zone in [Zone::Town, Zone::Forest] {
        let view = snapshot(zone);
        let npcs = view.npcs.len();
        app.world_mut()
            .resource_mut::<WorldClient>()
            .apply(Event::View(Box::new(view)));
        app.update();
        assert_eq!(count::<actors::Hero>(&mut app), 1);
        assert_eq!(count::<actors::Person>(&mut app), 1 + npcs);
        assert_eq!(count::<actors::Label>(&mut app), npcs);
        assert_eq!(count::<WorldCamera>(&mut app), 1);
        assert_retired(&app, previous);
        assert_eq!(count::<camera::Retired>(&mut app), 1);
        previous = active_camera(&mut app);
        assert!(app.world().get::<Camera>(previous).unwrap().is_active);
        assert!(
            app.world()
                .get::<ContrastAdaptiveSharpening>(previous)
                .unwrap()
                .enabled
        );
        assert_eq!(
            app.world().get::<UiTargetCamera>(overlay).unwrap().0,
            previous
        );
        assert_eq!(app.world().get::<UiTargetCamera>(other).unwrap().0, lobby);
    }
    app.world_mut().resource_mut::<WorldClient>().phase = Phase::Duel;
    app.update();
    assert_eq!(count::<actors::Label>(&mut app), 0);
    assert!(app.world().get::<UiTargetCamera>(overlay).is_none());
    assert_eq!(app.world().get::<UiTargetCamera>(other).unwrap().0, lobby);
    assert_eq!(count::<Mesh3d>(&mut app), 0);
    assert_eq!(count::<WorldCamera>(&mut app), 0);
    assert_eq!(count::<DirectionalLight>(&mut app), 0);
    assert_eq!(count::<PointLight>(&mut app), 0);
    assert_retired(&app, previous);
    app.update();
    assert_eq!(count::<camera::Retired>(&mut app), 0);
    assert!(app.world().get_entity(previous).is_err());
    app.world_mut().resource_mut::<WorldClient>().phase = Phase::Editor;
    app.update();
    app.world_mut().remove_resource::<WorldClient>();
    app.update();
    assert_eq!(count::<actors::Hero>(&mut app), 0);
    assert_eq!(count::<WorldCamera>(&mut app), 0);
    app.update();
    assert_eq!(count::<camera::Retired>(&mut app), 0);
}

fn test_surface(app: &mut App) -> Entity {
    use bevy::window::{PrimaryWindow, WindowResolution};
    let mut window = Window {
        resolution: WindowResolution::new(1600, 1200).with_scale_factor_override(2.0),
        ..default()
    };
    window.focused = false;
    app.world_mut().spawn((window, PrimaryWindow)).id()
}

#[test]
fn nameplate_tracks_the_camera_projection_on_the_same_zoom_frame() {
    use bevy::camera::{CameraUpdateSystems, RenderTargetInfo};

    // Stand in for Bevy's renderer in the headless scene.
    fn project(mut camera: Query<(&mut Camera, &mut Projection), With<WorldCamera>>) {
        let (mut camera, mut projection) = camera.single_mut().unwrap();
        projection.update(800., 600.);
        camera.computed.clip_from_view = projection.get_clip_from_view();
        camera.computed.target_info = Some(RenderTargetInfo {
            physical_size: UVec2::new(800, 600),
            scale_factor: 1.,
        });
    }

    let mut app = scene();
    let mut town = snapshot(Zone::Town);
    town.npcs.clear();
    town.me.at = Point::default();
    town.actors.push(guest(Point { x: 20, z: 0 }));
    app.insert_resource(WorldClient {
        phase: Phase::Exploring,
        view: Some(Box::new(town)),
        reduce_motion: true,
        ..default()
    })
    .add_systems(PostUpdate, project.in_set(CameraUpdateSystems));
    app.update();
    let world = app.world_mut();
    let mut nodes = world.query_filtered::<&mut ComputedNode, With<actors::Label>>();
    let extent = Vec2::new(72., 24.);
    nodes.single_mut(world).unwrap().size = extent;
    let mut cameras = world.query_filtered::<(&Camera, &GlobalTransform), With<WorldCamera>>();
    let mut plates = world.query::<(&actors::Label, &UiTransform, &Visibility)>();

    for zoom in [10., 22.] {
        app.world_mut().resource_mut::<Stage>().requested_zoom = zoom;
        app.update();
        let world = app.world();
        assert!((world.resource::<Stage>().zoom - zoom).abs() < 1e-5);
        let (camera, lens) = cameras.single(world).unwrap();
        let (label, pose, show) = plates.single(world).unwrap();
        let actor = world.entity(label.0);
        let at = actor.get::<Transform>().unwrap().translation;
        let height = actor.get::<avatar::Avatar>().unwrap().label_height();
        let pixel = camera
            .world_to_viewport(lens, at + Vec3::Y * height)
            .unwrap();
        assert_eq!(*show, Visibility::Visible);
        let Val2 {
            x: Val::Px(x),
            y: Val::Px(y),
        } = pose.translation
        else {
            panic!("expected a pixel anchor");
        };
        let anchor = Vec2::new(x + extent.x * 0.5, y + extent.y);
        assert!(anchor.distance(pixel) < 0.01, "{anchor:?} vs {pixel:?}");
    }
}

#[test]
fn projected_clicks_go_to_the_hud_then_the_inhabitant_or_terrain() {
    use baylee_world_protocol::{Command as Intent, NpcRole, Point};
    use bevy::camera::RenderTargetInfo;
    let mut app = scene();
    let mut town = snapshot(Zone::Town);
    let guide = town
        .npcs
        .iter()
        .find(|npc| npc.role == NpcRole::Guide)
        .unwrap();
    let person = ground(guide.at) + Vec3::Y;
    let guide_id = guide.id;
    let target = Point { x: 0, z: 68 };
    let guest = guest(Point { x: 25, z: 44 });
    let guest_pixel_aim = ground(guest.at) + Vec3::Y;
    let guest_id = guest.id;
    town.actors.push(guest);
    app.insert_resource(WorldClient {
        phase: Phase::Exploring,
        view: Some(Box::new(town)),
        ..default()
    });
    let surface = test_surface(&mut app);
    app.update();
    let (screen, ground_pixel, guest_pixel) = {
        let w = app.world_mut();
        let mut query = w
            .query_filtered::<(&mut Camera, &GlobalTransform, &mut Projection), With<WorldCamera>>(
            );
        let (mut camera, global, mut projection) = query.single_mut(w).unwrap();
        projection.update(800.0, 600.0);
        camera.computed.clip_from_view = projection.get_clip_from_view();
        camera.computed.target_info = Some(RenderTargetInfo {
            physical_size: UVec2::new(1600, 1200),
            scale_factor: 2.0,
        });
        let project = |p| camera.world_to_viewport(global, p).unwrap();
        (
            project(person),
            project(ground(target)),
            project(guest_pixel_aim),
        )
    };
    for (pos, blocked, expected, social) in [
        (screen, true, None, None),
        (screen, false, Some(Intent::Talk(guide_id)), None),
        (guest_pixel, true, None, None),
        (guest_pixel, false, None, Some(guest_id)),
        (
            ground_pixel,
            false,
            Some(Intent::Move(target)),
            Some(guest_id),
        ),
    ] {
        let w = app.world_mut();
        w.get_mut::<Window>(surface)
            .unwrap()
            .set_cursor_position(Some(pos));
        w.resource_mut::<WorldClient>().blocked = blocked;
        w.resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        let mut client = app.world_mut().resource_mut::<WorldClient>();
        assert_eq!(client.outbox.pop_front(), expected);
        assert!(client.outbox.is_empty());
        assert_eq!(client.social, social);
        assert!(client.following.is_none());
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .reset_all();
    }
    {
        let w = app.world_mut();
        let mut client = w.resource_mut::<WorldClient>();
        client.social = None;
        client
            .view
            .as_mut()
            .unwrap()
            .arenas
            .push(baylee_world_protocol::Arena {
                players: vec![guest_id],
                enemy: None,
                reinforcements: vec![],
            });
        client.revision += 1;
        w.get_mut::<Window>(surface)
            .unwrap()
            .set_cursor_position(Some(guest_pixel));
        w.resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
    }
    app.update();
    let mut client = app.world_mut().resource_mut::<WorldClient>();
    assert_eq!(client.outbox.pop_front(), Some(Intent::Watch(guest_id)));
    assert!(client.outbox.is_empty() && client.social.is_none());
}
