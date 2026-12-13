//! Reconcile public actors by ID, then interpolate authoritative positions.
//! Only the owner's projection supplies equipment and quest progress.

use std::collections::BTreeMap;
use std::f32::consts::TAU;

use baylee_client_kit::fonts::{UiFonts, tf_bold};
use baylee_world_client_core::{Phase, WorldClient};
use baylee_world_protocol::{NpcRole, Point, Snapshot};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use uuid::Uuid;

use crate::{ActorMotion, Stage, View, WorldCamera, avatar::Avatar};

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
fn guest_position(snapshot: &Snapshot, id: Uuid, at: Point) -> Vec3 {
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
                    padding: UiRect::axes(px(10.0), px(2.0)),
                    border_radius: BorderRadius::all(px(14.0)),
                    max_width: px(230.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
                UiTransform::from_translation(Val2::percent(-50.0, -100.0)),
                BackgroundColor(Color::srgba(0.029, 0.062, 0.081, 0.81)),
                GlobalZIndex(1),
                Pickable::IGNORE,
                Visibility::Hidden,
            ))
            .id();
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
pub(super) struct Cast {
    drawn: BTreeMap<Person, Entry>,
    version: Option<(Entity, u64, bool)>,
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
    let mission = world.quest.as_ref().is_some_and(|q| {
        if world.me.active == Some(q.id) {
            q.to == npc.id && (!q.win || world.me.won)
        } else {
            q.from == npc.id
        }
    });
    let accent = match npc.role {
        _ if mission => Color::srgb_u8(255, 213, 106),
        NpcRole::Enemy => Color::srgb_u8(255, 154, 127),
        NpcRole::Merchant => Color::srgb_u8(91, 231, 211),
        _ => Color::srgb_u8(255, 235, 196),
    };
    Plate {
        name: if mission {
            format!("!  {name}")
        } else {
            name.clone()
        },
        accent,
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
                avatar: Avatar::player(guest.appearance),
                at: guest_position(world, guest.id, guest.at),
                yaw: 0.0,
                plate: Some(Plate {
                    name: guest.name.clone(),
                    accent,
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
                avatar: Avatar::npc(npc.appearance, npc.role),
                at: ground(npc.at),
                yaw: if npc.at.x < 0 { 0.86 } else { -0.5 },
                plate: Some(label(world, npc, client.german)),
            },
        );
    }
}

pub(super) fn ground_marks(
    mut commands: Commands,
    new_actors: Query<(Entity, &Person), Added<Person>>,
    stage: Res<Stage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if new_actors.is_empty() {
        return;
    }
    let contact = meshes.add(crate::scene::footprint(false));
    let material = materials.add(StandardMaterial {
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    for (actor, who) in &new_actors {
        let hero = *who == Person::Me && matches!(stage.view, View::Explore(..));
        let mesh = if hero {
            meshes.add(crate::scene::footprint(true))
        } else {
            contact.clone()
        };
        let y = if stage.view == View::Create {
            0.003
        } else {
            0.029
        };
        commands.spawn((
            ChildOf(actor),
            Mesh3d(mesh),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(0.0, y, 0.0),
            NotShadowCaster,
            Pickable::IGNORE,
        ));
    }
}

fn walk(pose: &mut Transform, gait: &mut ActorMotion, target: Vec3, dt: f32) {
    let delta = target - pose.translation;
    let distance = delta.length();
    // Above 2.5 seconds of missed movement, prefer a correction to walking
    // through all the intervening buildings. Normal samples arrive at 10 Hz.
    if !(0.002..=12.5).contains(&distance) {
        pose.translation = target;
        gait.speed = 0.0;
        return;
    }
    let weight = 1.0 - (-15.0 * dt).exp();
    pose.translation += delta * weight;
    let yaw = Quat::from_rotation_y(delta.x.atan2(delta.z));
    pose.rotation = pose.rotation.slerp(yaw, weight);
    let stride = distance * weight;
    gait.speed = (stride / dt.max(0.001)).min(5.5);
    gait.phase = (gait.phase + stride * (TAU / 1.8)) % TAU;
}

pub(super) fn glide(
    time: Res<Time>,
    client: Option<Res<WorldClient>>,
    mut actors: Query<(&Person, &mut Transform, &mut ActorMotion)>,
) {
    let Some(client) = client else { return };
    for (id, mut pose, mut gait) in &mut actors {
        if client.phase == Phase::Editor {
            let yaw = Quat::from_rotation_y(client.preview_yaw);
            if pose.rotation != yaw {
                pose.rotation = yaw;
            }
        } else if let Some(view) = client.view.as_deref()
            && let Some(at) = id.at(view)
        {
            let target = match id {
                Person::Guest(guest) => guest_position(view, *guest, at),
                _ => ground(at),
            };
            if pose.translation != target || gait.speed > 0.0 {
                walk(&mut pose, &mut gait, target, time.delta_secs());
            }
        }
    }
}

pub(super) fn labels(
    camera: Query<(&Camera, &Transform), With<WorldCamera>>,
    actors: Query<&Transform, With<Person>>,
    mut tags: Query<(&Label, &ComputedNode, &mut Node, &mut Visibility)>,
    mut occupied: Local<Vec<Rect>>,
    ui: Option<Res<UiScale>>,
) {
    let Ok((camera, pose)) = camera.single() else {
        return;
    };
    let world = GlobalTransform::from(*pose);
    let scale = ui.map_or(1.0, |s| s.0.max(f32::EPSILON));
    let Some(size) = camera.logical_viewport_size() else {
        return;
    };
    occupied.clear();
    for (label, measured, mut node, mut show) in &mut tags {
        let Some(p) = actors
            .get(label.0)
            .ok()
            .and_then(|a| {
                camera
                    .world_to_viewport(&world, a.translation + Vec3::Y * 2.22)
                    .ok()
            })
            .filter(|p| p.cmpge(Vec2::ZERO).all() && p.cmple(size).all())
        else {
            show.set_if_neq(Visibility::Hidden);
            continue;
        };
        let extent = measured.size() * measured.inverse_scale_factor();
        let mut anchor = (p / scale).round();
        let mut rect = Rect::from_center_size(anchor - Vec2::Y * extent.y * 0.5, extent);
        while let Some(collision) = occupied.iter().find(|r| !r.intersect(rect).is_empty()) {
            anchor.y = collision.min.y - 3.0;
            rect = Rect::from_center_size(anchor - Vec2::Y * extent.y * 0.5, extent);
        }
        if rect.min.y < 0.0 {
            show.set_if_neq(Visibility::Hidden);
            continue;
        }
        occupied.push(rect);
        show.set_if_neq(Visibility::Visible);
        let left = px(anchor.x);
        let top = px(anchor.y);
        if node.left != left || node.top != top {
            node.left = left;
            node.top = top;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
            for _ in 0..n {
                walk(&mut pose, &mut gait, target, 0.1 / n as f32);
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
