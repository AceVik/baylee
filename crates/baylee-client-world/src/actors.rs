//! Reconcile public actors by ID, then interpolate authoritative positions.
//! Other travellers show only their public outfit. The bag and quest
//! progress never leave the owner's projection.

use std::collections::BTreeMap;
use std::f32::consts::TAU;

use baylee_client_kit::{
    fonts::{UiFonts, tf_bold},
    tokens,
};
use baylee_world_client_core::{Phase, WorldClient};
use baylee_world_protocol::{Point, Snapshot};
use bevy::ecs::system::SystemParam;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use uuid::Uuid;

use crate::{
    ActorMotion, Stage, View, WorldCamera, avatar::Avatar, input::Route, scene::arena::Battlefields,
};

mod plates;
mod travel;
use plates::Badge;
pub(super) use travel::{CORRECTION, follow_segment};
use travel::{Travel, facing};

#[derive(Component)]
pub(crate) struct Hero;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Component)]
pub(super) enum Person {
    Me,
    Guest(Uuid),
    Inhabitant(u16),
}

impl Person {
    pub(super) fn at(self, snapshot: &Snapshot) -> Option<Point> {
        match self {
            Self::Me => Some(snapshot.me.at),
            Self::Guest(id) => snapshot.actors.iter().find(|p| p.id == id).map(|p| p.at),
            Self::Inhabitant(id) => snapshot.npcs.iter().find(|p| p.id == id).map(|p| p.at),
        }
    }
}

/// Maps horizontal protocol coordinates in decimetres onto the rendered ground plane.
pub fn ground(p: Point) -> Vec3 {
    Vec3::new(f32::from(p.x), 0.0, f32::from(p.z)) / 10.0
}

/// Players often arrive on the exact same tile. Give nearby guests distinct
/// places around it, ordered by public ID. Blend out over the first metre.
/// Interaction, following, and reach continue to use the real coordinates.
pub(super) fn guest_position(snapshot: &Snapshot, id: Uuid, at: Point) -> Vec3 {
    let mut distance = at.distance_squared(snapshot.me.at);
    let mut ahead = usize::from(distance < 100);
    for other in &snapshot.actors {
        if other.id < id && other.id != snapshot.me.id {
            let d = at.distance_squared(other.at);
            distance = distance.min(d);
            ahead += usize::from(d < 100);
        }
    }
    if ahead == 0 {
        return ground(at);
    }
    let t = 1.0 - (distance as f32).sqrt() / 10.0;
    let amount = t * t * (3.0 - 2.0 * t);
    // Alternate right and left, filling the ring in six equal steps.
    let pair = ((ahead - 1) / 2) % 3;
    let angle = -0.41 + pair as f32 * TAU / 6.0;
    let side = if ahead.is_multiple_of(2) { -1.0 } else { 1.0 };
    let radius = if ahead > 6 { 1.42 } else { 0.94 };
    let (z, x) = angle.sin_cos();
    ground(at) + Vec3::new(x, 0.0, z) * (side * amount * radius)
}

#[derive(Clone, PartialEq)]
struct Plate {
    name: String,
    accent: Color,
    badge: Option<Badge>,
}

#[derive(Component)]
pub(super) struct Label(pub(super) Entity);

impl Plate {
    fn spawn(&self, commands: &mut Commands, owner: Entity, fonts: &UiFonts) -> Entity {
        let id = commands
            .spawn((
                Label(owner),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0.),
                    top: px(0.),
                    padding: UiRect::axes(px(9.0), px(3.0)),
                    align_items: AlignItems::Center,
                    column_gap: px(7.0),
                    border_radius: BorderRadius::all(px(6.0)),
                    border: UiRect::all(px(1.0)),
                    max_width: px(230.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
                UiTransform::default(),
                BackgroundColor(tokens::OPAQUE.with_alpha(0.86)),
                BorderColor::all(
                    self.badge
                        .map_or(Color::srgb(0.69, 0.51, 0.28), Badge::ink)
                        .with_alpha(0.63),
                ),
                GlobalZIndex(1),
                Pickable::IGNORE,
                Visibility::Hidden,
            ))
            .id();
        if let Some(badge) = self.badge {
            badge.draw(commands, id, fonts);
        }
        commands.spawn((
            ChildOf(id),
            Text::new(self.name.clone()),
            TextLayout::no_wrap(),
            tf_bold(fonts, 13.2),
            TextColor(self.accent),
            Pickable::IGNORE,
        ));
        id
    }
}

struct Entry {
    entity: Entity,
    avatar: Avatar,
    plate: Option<(Entity, Plate)>,
}

/// A non-node 3D hierarchy cannot parent Bevy UI roots. This map explicitly
/// owns both halves and frees the world-space labels on each zone exit.
#[derive(Resource, Default)]
pub struct Cast {
    drawn: BTreeMap<Person, Entry>,
    version: Option<(Entity, u64, bool)>,
}

/// The current displayed positions in metres, after movement interpolation.
/// Intended for overlays in `PostUpdate`. Interactions and range checks still
/// resolve IDs against the server snapshot.
#[derive(SystemParam)]
pub struct WorldPositions<'w, 's> {
    cast: Option<Res<'w, Cast>>,
    roots: Query<'w, 's, &'static Transform>,
}

impl WorldPositions<'_, '_> {
    fn at(&self, who: Person) -> Option<Vec3> {
        let entity = self.cast.as_ref()?.drawn.get(&who)?.entity;
        Some(self.roots.get(entity).ok()?.translation)
    }

    /// The local player.
    pub fn hero(&self) -> Option<Vec3> {
        self.at(Person::Me)
    }

    /// Another player, including the visual separation at shared spawns.
    pub fn guest(&self, id: Uuid) -> Option<Vec3> {
        self.at(Person::Guest(id))
    }

    /// A visible inhabitant or patrolling enemy.
    pub fn resident(&self, id: u16) -> Option<Vec3> {
        self.at(Person::Inhabitant(id))
    }
}

struct Actor {
    avatar: Avatar,
    at: Vec3,
    plate: Option<Plate>,
    yaw: f32,
}

impl Cast {
    fn update(
        &mut self,
        commands: &mut Commands,
        fonts: &UiFonts,
        root: Entity,
        key: Person,
        desired: Actor,
    ) {
        let actor = self.drawn.entry(key).or_insert_with(|| {
            let pose = Transform::from_translation(desired.at)
                .with_rotation(Quat::from_rotation_y(desired.yaw));
            let mut node = commands.spawn((
                ChildOf(root),
                pose,
                Visibility::default(),
                desired.avatar,
                key,
                ActorMotion::default(),
                Travel::new(desired.at),
            ));
            if key == Person::Me {
                node.insert(Hero);
            }
            Entry {
                entity: node.id(),
                avatar: desired.avatar,
                plate: None,
            }
        });
        if actor.avatar != desired.avatar {
            actor.avatar = desired.avatar;
            commands.entity(actor.entity).insert(desired.avatar);
        }
        if actor.plate.as_ref().map(|(_, p)| p) != desired.plate.as_ref() {
            if let Some((old, _)) = actor.plate.take() {
                commands.entity(old).try_despawn();
            }
            actor.plate = desired
                .plate
                .map(|plate| (plate.spawn(commands, actor.entity, fonts), plate));
        }
    }

    pub(super) fn clear(&mut self, commands: &mut Commands) {
        for entry in self.drawn.values() {
            if let Some((id, _)) = entry.plate {
                commands.entity(id).try_despawn();
            }
        }
        self.drawn.clear();
        self.version = None;
    }
}

fn label(world: &Snapshot, npc: &baylee_world_protocol::Npc, german: bool) -> Plate {
    let name = if german { &npc.name.de } else { &npc.name.en };
    let badge = Badge::for_npc(world, npc);
    Plate {
        name: name.clone(),
        accent: badge.map_or(plates::IVORY, Badge::ink),
        badge,
    }
}

pub(super) fn reconcile(
    mut commands: Commands,
    stage: Res<Stage>,
    mut cast: ResMut<Cast>,
    client: Option<Res<WorldClient>>,
    fonts: Option<Res<UiFonts>>,
) {
    let (Some(root), Some(client)) = (stage.root, client) else {
        return;
    };
    let defaults = UiFonts::default();
    let fonts = fonts.as_deref().unwrap_or(&defaults);
    if stage.view == View::Create {
        if client.phase == Phase::Editor {
            cast.update(
                &mut commands,
                fonts,
                root,
                Person::Me,
                Actor {
                    avatar: Avatar::player(client.appearance),
                    at: Vec3::ZERO,
                    plate: None,
                    yaw: client.preview_yaw,
                },
            );
        } else if let Some(editor) = cast.drawn.remove(&Person::Me) {
            commands.entity(editor.entity).try_despawn();
        }
        return;
    }
    let Some(world) = client.view.as_deref() else {
        return;
    };
    let version = (root, client.revision, client.german);
    if cast.version == Some(version) {
        return;
    }
    cast.version = Some(version);
    cast.drawn.retain(|person, current| {
        if person.at(world).is_some() {
            return true;
        }
        commands.entity(current.entity).try_despawn();
        if let Some((id, _)) = current.plate {
            commands.entity(id).try_despawn();
        }
        false
    });
    cast.update(
        &mut commands,
        fonts,
        root,
        Person::Me,
        Actor {
            avatar: Avatar::player(world.me.appearance).equipped(&world.me.equipped),
            at: ground(world.me.at),
            plate: None,
            yaw: 0.38,
        },
    );

    for guest in &world.actors {
        if guest.id == world.me.id {
            continue;
        }
        let grouped = world.party.iter().any(|member| member.id == guest.id);
        let accent = if grouped {
            Color::srgb_u8(99, 245, 180)
        } else {
            Color::srgb_u8(146, 216, 255)
        };
        cast.update(
            &mut commands,
            fonts,
            root,
            Person::Guest(guest.id),
            Actor {
                avatar: Avatar::player(guest.appearance).equipped(&guest.equipped),
                at: guest_position(world, guest.id, guest.at),
                yaw: 0.0,
                plate: Some(Plate {
                    name: guest.name.clone(),
                    accent,
                    badge: None,
                }),
            },
        );
    }
    for npc in &world.npcs {
        cast.update(
            &mut commands,
            fonts,
            root,
            Person::Inhabitant(npc.id),
            Actor {
                avatar: Avatar::resident(npc),
                at: ground(npc.at),
                yaw: if npc.at.x < 0 { 0.86 } else { -0.5 },
                plate: Some(label(world, npc, client.german)),
            },
        );
    }
}

#[derive(Component)]
pub(super) struct GroundMark(Entity);

type ChangedFigures<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Person,
        &'static Avatar,
        Option<&'static GroundMark>,
    ),
    Changed<Avatar>,
>;

pub(super) fn ground_marks(
    mut commands: Commands,
    changed: ChangedFigures,
    mut marks: Query<&mut Transform, With<Mesh3d>>,
    stage: Res<Stage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut stamp = None;
    let mut ink = None;
    for (actor, who, avatar, mark) in &changed {
        let radius = avatar.footprint();
        let scale = vec3(radius, 1., radius);
        if let Some(mark) = mark
            && let Ok(mut transform) = marks.get_mut(mark.0)
        {
            transform.scale = scale;
            continue;
        }
        let hero = *who == Person::Me && matches!(stage.view, View::Explore(..));
        let mesh = if hero {
            meshes.add(crate::scene::footprint(true))
        } else {
            stamp
                .get_or_insert_with(|| meshes.add(crate::scene::footprint(false)))
                .clone()
        };
        let material = ink.get_or_insert_with(|| {
            materials.add(StandardMaterial {
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                ..default()
            })
        });
        let y = if stage.view == View::Create {
            0.003
        } else {
            0.029
        };
        let mark = commands
            .spawn((
                ChildOf(actor),
                Mesh3d(mesh),
                MeshMaterial3d(material.clone()),
                Transform::from_xyz(0.0, y, 0.0).with_scale(scale),
                NotShadowCaster,
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(actor).insert(GroundMark(mark));
    }
}

fn look_at(
    id: Person,
    world: &Snapshot,
    speaker: Option<u16>,
    preview: Option<Point>,
) -> Option<Point> {
    match (id, speaker) {
        (Person::Me, Some(npc)) => Person::Inhabitant(npc).at(world),
        (Person::Inhabitant(npc), Some(other)) if npc == other => Some(world.me.at),
        (Person::Me, None) => preview,
        _ => None,
    }
}

type WalkingActors<'w, 's> = Query<
    'w,
    's,
    (
        &'static Person,
        &'static Avatar,
        &'static mut Transform,
        &'static mut ActorMotion,
        &'static mut Travel,
    ),
>;

pub(super) fn glide(
    time: Res<Time>,
    client: Option<Res<WorldClient>>,
    battlefields: Option<Res<Battlefields>>,
    routes: Query<&Route>,
    mut actors: WalkingActors,
) {
    let Some(client) = client else { return };
    let preview = routes
        .single()
        .ok()
        .and_then(|route| route.preview(time.elapsed_secs_f64()));
    for (id, avatar, mut pose, mut gait, mut travel) in &mut actors {
        if client.phase == Phase::Editor {
            let yaw = Quat::from_rotation_y(client.preview_yaw);
            if pose.rotation != yaw {
                pose.rotation = yaw;
            }
        } else if let Some(view) = client.view.as_deref()
            && let Some(at) = id.at(view)
        {
            let battlefields = battlefields.as_deref();
            let target = battlefields
                .and_then(|fields| fields.position(*id))
                .unwrap_or_else(|| match id {
                    Person::Guest(guest) => guest_position(view, *guest, at),
                    _ => ground(at),
                });
            if pose.translation != target || gait.speed > 0.0 || travel.is_pending(target) {
                travel.walk(
                    &mut pose,
                    &mut gait,
                    target,
                    time.delta_secs(),
                    avatar.stature(),
                );
            }
            if gait.speed <= 0.18
                && let Some(at) = battlefields
                    .and_then(|fields| fields.facing(*id))
                    .or_else(|| look_at(*id, view, client.dialogue, preview).map(ground))
            {
                let yaw = facing(pose.rotation, at - pose.translation, time.delta_secs());
                if yaw != pose.rotation {
                    pose.rotation = yaw;
                }
            }
        }
    }
}

pub(super) fn labels(
    camera: Query<(Entity, &Camera, &Transform), With<WorldCamera>>,
    actors: Query<(&Transform, &Avatar), With<Person>>,
    overlays: Query<(&UiTargetCamera, &GlobalZIndex, &Children)>,
    panels: Query<(&ComputedNode, &UiGlobalTransform, &InheritedVisibility)>,
    mut tags: Query<(&Label, &ComputedNode, &mut UiTransform, &mut Visibility)>,
    mut occupied: Local<Vec<Rect>>,
    ui: Option<Res<UiScale>>,
) {
    let Ok((lens, camera, pose)) = camera.single() else {
        return;
    };
    let world = GlobalTransform::from(*pose);
    let scale = ui.map_or(1.0, |s| s.0.max(f32::EPSILON));
    let Some(size) = camera.logical_viewport_size() else {
        return;
    };
    occupied.clear();
    // Reserve the HUD's measured edge docks. Their actual bounds adapt to
    // language, window size, and text scale. Keep labels out of the buttons.
    for (target, z, children) in &overlays {
        if target.0 != lens || z.0 <= 1 {
            continue;
        }
        for child in children {
            let Ok((node, at, visible)) = panels.get(*child) else {
                continue;
            };
            if visible.get() && node.size().min_element() > 0.0 {
                let factor = node.inverse_scale_factor();
                occupied.push(Rect::from_center_size(
                    at.translation * factor,
                    node.size() * factor + Vec2::splat(4.0),
                ));
            }
        }
    }
    for (label, measured, mut pose, mut show) in &mut tags {
        let Some(p) = actors
            .get(label.0)
            .ok()
            .and_then(|(a, avatar)| {
                camera
                    .world_to_viewport(&world, a.translation + Vec3::Y * avatar.label_height())
                    .ok()
            })
            .filter(|p| p.cmpge(Vec2::ZERO).all() && p.cmple(size).all())
        else {
            show.set_if_neq(Visibility::Hidden);
            continue;
        };
        let extent = measured.size() * measured.inverse_scale_factor();
        let Some(anchor) = plates::place(p / scale, extent, size / scale, &mut occupied) else {
            show.set_if_neq(Visibility::Hidden);
            continue;
        };
        show.set_if_neq(Visibility::Visible);
        // Move at subpixel precision without dirtying the layout of every
        // label on every camera frame. The anchor is bottom-centre.
        pose.set_if_neq(UiTransform::from_translation(Val2::px(
            anchor.x - extent.x * 0.5,
            anchor.y - extent.y,
        )));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_world_protocol::{Appearance, Event, Gender, Item, Zone};

    fn stage(view: &Snapshot) -> App {
        let mut app = App::new();
        let root = app.world_mut().spawn_empty().id();
        app.insert_resource(Stage {
            root: Some(root),
            view: View::Explore(view.me.zone, view.exit),
            ..default()
        })
        .init_resource::<Cast>()
        .init_resource::<WorldClient>()
        .add_systems(Update, reconcile);
        app
    }

    #[test]
    fn charts_can_read_each_rendered_position_between_worker_updates() {
        use baylee_world_protocol::{NpcPosition, Position};
        use bevy::ecs::system::RunSystemOnce;

        let mut town = crate::tests::snapshot(Zone::Town);
        let hero = town.me.id;
        let guest = Uuid::now_v7();
        let npc = town.npcs[0].id;
        let origin = Point::default();
        let remote = Point { x: 50, z: 0 };
        town.me.at = origin;
        town.actors.push(baylee_world_protocol::Actor {
            id: guest,
            appearance: default(),
            name: "Romy".into(),
            equipped: vec![],
            at: remote,
            busy: false,
        });
        town.npcs[0].at = origin;
        let mut app = stage(&town);
        app.insert_resource(Time::<()>::default())
            .add_systems(Update, glide.after(reconcile));
        app.world_mut()
            .resource_mut::<WorldClient>()
            .apply(Event::View(Box::new(town)));
        app.update();
        app.world_mut()
            .resource_mut::<WorldClient>()
            .apply(Event::Motion {
                zone: Zone::Town,
                actors: vec![
                    Position {
                        id: hero,
                        at: Point { x: 5, z: 0 },
                    },
                    Position {
                        id: guest,
                        at: Point { x: 55, z: 0 },
                    },
                ],
                npcs: vec![NpcPosition {
                    id: npc,
                    at: Point { x: 2, z: 0 },
                }],
            });
        let mut previous = [0., 5., 0.];
        for _ in 0..5 {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(std::time::Duration::from_millis(16));
            app.update();
            let next = app
                .world_mut()
                .run_system_once(move |positions: WorldPositions| {
                    [
                        positions.hero().unwrap().x,
                        positions.guest(guest).unwrap().x,
                        positions.resident(npc).unwrap().x,
                    ]
                })
                .unwrap();
            for i in 0..3 {
                assert!(previous[i] < next[i] && next[i] < [0.5, 5.5, 0.2][i]);
            }
            previous = next;
        }
    }

    #[test]
    fn dungeon_foes_wear_their_authored_costumes() {
        let view = crate::tests::snapshot(Zone::Dungeon);
        let mut app = stage(&view);
        app.world_mut()
            .resource_mut::<WorldClient>()
            .apply(Event::View(Box::new(view.clone())));
        app.update();
        for (id, item) in [(23, Item::Pauldrons), (24, Item::Crown)] {
            let npc = view.npcs.iter().find(|npc| npc.id == id).unwrap();
            let cast = app.world().resource::<Cast>();
            let entity = cast.drawn[&Person::Inhabitant(id)].entity;
            let rendered = *app.world().get::<Avatar>(entity).unwrap();
            assert!(
                rendered
                    == Avatar::npc(npc.appearance, npc.role)
                        .costumed(npc.costume)
                        .equipped(&[item])
            );
        }
    }

    #[test]
    fn resizing_the_actor_fits_the_same_contact_shadow() {
        let mut app = App::new();
        app.init_resource::<Stage>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_systems(Update, ground_marks);
        let entity = app
            .world_mut()
            .spawn((Person::Me, Avatar::player(default())))
            .id();
        app.update();
        let mark = app.world().get::<GroundMark>(entity).unwrap().0;
        let tall = Avatar::player(Appearance {
            height: Appearance::MAX_HEIGHT,
            fullness: Appearance::MAX_FULLNESS,
            ..default()
        });
        app.world_mut().entity_mut(entity).insert(tall);
        app.update();
        assert_eq!(app.world().get::<GroundMark>(entity).unwrap().0, mark);
        let shape = app.world().get::<Transform>(mark).unwrap();
        assert!(shape.scale.x > tall.stature());
        assert_eq!(shape.scale, vec3(tall.footprint(), 1., tall.footprint()));
    }

    #[test]
    fn public_equipment_changes_redress_the_same_guest() {
        let mut view = crate::tests::snapshot(Zone::Town);
        view.npcs.clear();
        let id = Uuid::now_v7();
        let appearance = Appearance {
            gender: Gender::Feminine,
            physique: 2,
            face: 3,
            ..default()
        };
        view.actors.push(baylee_world_protocol::Actor {
            id,
            appearance,
            name: "Romy".into(),
            equipped: vec![Item::Hood, Item::Pauldrons],
            at: view.me.at,
            busy: false,
        });
        let mut app = stage(&view);
        let mut first = None;
        for equipped in [
            vec![Item::Hood, Item::Pauldrons],
            vec![Item::Crown, Item::Mantle],
            vec![],
        ] {
            view.actors[0].equipped.clone_from(&equipped);
            app.world_mut()
                .resource_mut::<WorldClient>()
                .apply(Event::View(Box::new(view.clone())));
            app.update();
            let current = &app.world().resource::<Cast>().drawn[&Person::Guest(id)];
            assert_eq!(current.entity, *first.get_or_insert(current.entity));
            let rendered = *app.world().get::<Avatar>(current.entity).unwrap();
            assert!(rendered == Avatar::player(appearance).equipped(&equipped));
        }
    }

    #[test]
    fn a_party_arriving_at_spawn_is_visible_regardless_of_roster_order() {
        let mut world = crate::tests::snapshot(baylee_world_protocol::Zone::Town);
        let at = world.me.at;
        for _ in 0..3 {
            world.actors.push(baylee_world_protocol::Actor {
                id: Uuid::now_v7(),
                name: "Guest".into(),
                at,
                busy: false,
                appearance: default(),
                equipped: vec![],
            });
        }
        let mut places = vec![ground(at)];
        for guest in &world.actors {
            let p = guest_position(&world, guest.id, at);
            assert!(places.iter().all(|other| p.distance(*other) > 0.85));
            places.push(p);
        }
        world.actors.reverse();
        let guest = &world.actors[0];
        assert_eq!(places[3], guest_position(&world, guest.id, at));
        assert_eq!(
            ground(world.exit),
            guest_position(&world, guest.id, world.exit)
        );
    }
    #[test]
    fn fast_and_slow_displays_walk_the_same_distance_without_overshoot() {
        let target = ground(Point { x: 8, z: -6 });
        let sample = |n: u32| {
            let mut pose = Transform::default();
            let mut gait = ActorMotion::default();
            let mut travel = Travel::new(Vec3::ZERO);
            for _ in 0..n {
                travel.walk(&mut pose, &mut gait, target, 0.1 / n as f32, 1.);
            }
            assert!(pose.translation.length() < 1.0);
            (pose.translation, gait.phase)
        };
        let slow = sample(3);
        let fast = sample(12);
        assert!(slow.0.distance(fast.0) < 0.0001);
        assert!((slow.1 - fast.1).abs() < 0.0001);
    }
}
