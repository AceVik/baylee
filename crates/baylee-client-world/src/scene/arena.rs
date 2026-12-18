//! Public battle markers belong to one region. No encounter or seat
//! credential is needed to draw a cage or ask the realm to watch.

use std::collections::BTreeMap;

use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{Arena, PARTY_LIMIT, Point, Snapshot};
use bevy::{ecs::system::SystemParam, light::NotShadowCaster, prelude::*};
use uuid::Uuid;

use crate::{
    MotionSettings, Stage, View,
    actors::{Person, ground, guest_position},
};

mod art;
pub(crate) use art::SealPlugin;

const HEIGHT: f32 = 2.76;
const SIDES: u32 = 96;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Key {
    Enemy(u16),
    Players(Uuid),
}

#[derive(Clone, Copy, PartialEq)]
struct Shape {
    centre: Vec3,
    radius: f32,
}

impl Shape {
    fn pose(self) -> Transform {
        Transform::from_translation(self.centre).with_scale(Vec3::new(
            self.radius,
            1.0,
            self.radius,
        ))
    }

    fn hit(self, ray: Ray3d) -> Option<f32> {
        let origin = ray.origin - self.centre;
        let direction = *ray.direction;
        if direction.y.abs() < f32::EPSILON {
            return None;
        }
        // Test the inscribed floor disc and a few cage cross sections.
        // This leaves the space above the tapered sides available to walk.
        art::RIB
            .into_iter()
            .filter_map(|(height, fraction, _)| {
                let depth = (height - origin.y) / direction.y;
                let at = origin + direction * depth;
                (depth >= 0. && at.xz().length_squared() <= (self.radius * fraction).powi(2))
                    .then_some(depth)
            })
            .min_by(f32::total_cmp)
    }
}

struct Field {
    shape: Shape,
    entity: Entity,
    watch: Uuid,
}

struct Participant {
    watch: Uuid,
    at: Vec3,
    face: Option<Vec3>,
}

#[derive(Resource, Default)]
pub(crate) struct Battlefields {
    source: Option<(Entity, u64)>,
    fields: BTreeMap<Key, Field>,
    actors: BTreeMap<Person, Participant>,
}

impl Battlefields {
    pub(crate) fn position(&self, person: Person) -> Option<Vec3> {
        self.actors.get(&person).map(|p| p.at)
    }

    pub(crate) fn facing(&self, person: Person) -> Option<Vec3> {
        self.actors.get(&person)?.face
    }

    pub(crate) fn participant(&self, person: Person) -> Option<Uuid> {
        self.actors.get(&person).map(|p| p.watch)
    }

    pub(crate) fn beneath(&self, ray: Ray3d) -> Option<Uuid> {
        self.fields
            .values()
            .filter_map(|field| Some((field.shape.hit(ray)?, field.watch)))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, watch)| watch)
    }
}

struct Layout {
    key: Key,
    watch: Uuid,
    shape: Shape,
    actors: Vec<(Person, Participant)>,
}

fn row_position(
    view: &Snapshot,
    anchor: Vec3,
    centre: Vec3,
    side: Vec3,
    index: usize,
    total: usize,
) -> Vec3 {
    let offset = index as f32 - (total - 1) as f32 * 0.5;
    let point = |at: Vec3| Point {
        x: (at.x * 10.).round() as i16,
        z: (at.z * 10.).round() as i16,
    };
    let origin = point(anchor);
    [1.0, 0.68, 0.36, 0.0]
        .into_iter()
        .find_map(|width| {
            let at = centre + side * (offset * width * 0.86);
            let tile = point(at);
            (tile.in_bounds()
                && view
                    .obstacles
                    .iter()
                    .all(|block| !block.blocks(origin, tile, 0)))
            .then_some(at)
        })
        .unwrap_or(anchor)
}

fn ranks(
    view: &Snapshot,
    watch: Uuid,
    players: &[(Uuid, Person, Vec3)],
    enemies: &[(Person, Vec3)],
) -> Vec<(Person, Participant)> {
    let player_centre = players.iter().map(|&(_, _, at)| at).sum::<Vec3>() / players.len() as f32;
    let enemy_centre = enemies[0].1;
    let forward = (enemy_centre - player_centre)
        .try_normalize()
        .unwrap_or(Vec3::Z);
    let side = Vec3::Y.cross(forward);
    let middle = (player_centre + enemy_centre) * 0.5;
    let half_gap = 0.62 + 0.04 * (players.len().max(enemies.len()) - 1) as f32;
    let ally_rank = middle - forward * half_gap;
    let enemy_rank = middle + forward * half_gap;
    players
        .iter()
        .enumerate()
        .map(|(index, &(avatar, person, at))| {
            (
                person,
                Participant {
                    watch: avatar,
                    at: row_position(view, at, ally_rank, side, index, players.len()),
                    face: Some(enemy_rank),
                },
            )
        })
        .chain(enemies.iter().enumerate().map(|(index, &(person, _))| {
            (
                person,
                Participant {
                    watch,
                    at: row_position(view, enemy_centre, enemy_rank, side, index, enemies.len()),
                    face: Some(ally_rank),
                },
            )
        }))
        .collect()
}

fn layout(view: &Snapshot, arena: &Arena) -> Option<Layout> {
    let players: Vec<_> = arena
        .players
        .iter()
        .take(PARTY_LIMIT)
        .filter_map(|&id| {
            let (person, at) = if id == view.me.id {
                (Person::Me, ground(view.me.at))
            } else {
                let actor = view.actors.iter().find(|actor| actor.id == id)?;
                (Person::Guest(id), guest_position(view, id, actor.at))
            };
            Some((id, person, at))
        })
        .collect();
    let &(watch, _, _) = players.first()?;
    let enemies: Vec<_> = arena
        .enemy
        .into_iter()
        .chain(arena.reinforcements.iter().copied())
        .take(PARTY_LIMIT)
        .filter_map(|id| {
            let person = Person::Inhabitant(id);
            Some((person, ground(person.at(view)?)))
        })
        .collect();
    let actors: Vec<_> = if enemies.is_empty() {
        players
            .iter()
            .enumerate()
            .map(|(index, &(avatar, person, at))| {
                let other = usize::from(index == 0);
                (
                    person,
                    Participant {
                        watch: avatar,
                        at: if let [(_, _, a), (_, _, b)] = players.as_slice() {
                            let axis = (*b - *a).try_normalize().unwrap_or(Vec3::X);
                            let target =
                                (*a + *b) * 0.5 + axis * if index == 0 { -0.62 } else { 0.62 };
                            row_position(view, at, target, Vec3::ZERO, 0, 1)
                        } else {
                            at
                        },
                        face: players.get(other).map(|&(_, _, at)| at),
                    },
                )
            })
            .collect()
    } else {
        ranks(view, watch, &players, &enemies)
    };
    let positions = || actors.iter().map(|(_, p)| p.at);
    let (min, max) = positions().fold(
        (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
        |(min, max), at| (min.min(at), max.max(at)),
    );
    let centre = (min + max) * 0.5;
    let radius = positions().map(|at| centre.distance(at)).fold(0., f32::max);
    Some(Layout {
        key: arena.enemy.map_or(Key::Players(watch), Key::Enemy),
        watch,
        shape: Shape {
            centre,
            radius: (radius + 0.67).max(1.29),
        },
        actors,
    })
}

#[derive(Component)]
pub(crate) struct Orbit {
    speed: f32,
    phase: f32,
}

impl Orbit {
    fn pose(&self, seconds: f64, reduced: bool) -> Transform {
        let spin = if reduced {
            0.
        } else {
            (seconds * f64::from(self.speed)).rem_euclid(std::f64::consts::TAU) as f32
        };
        let angle = self.phase + spin;
        Transform::from_rotation(Quat::from_rotation_y(angle))
    }
}

#[derive(SystemParam)]
pub(crate) struct Drawing<'w, 's> {
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<art::Ember>>,
    shared: Local<'s, Option<art::Art>>,
}

fn spawn(commands: &mut Commands, parent: Entity, drawing: &mut Drawing, plan: &Layout) -> Entity {
    let art = drawing
        .shared
        .get_or_insert_with(|| art::Art::new(&mut drawing.meshes, &mut drawing.materials));
    let entity = commands
        .spawn((
            Name::new("Adventure · battle ward"),
            ChildOf(parent),
            plan.shape.pose(),
            Visibility::default(),
        ))
        .id();
    let phase = f32::from(plan.watch.as_bytes()[15]) * 0.026;
    for (mesh, speed) in art.layers.iter().zip([0., -0.46, 1.14]) {
        let mut layer = commands.spawn((
            ChildOf(entity),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(art.light.clone()),
            Transform::IDENTITY,
            Pickable::IGNORE,
            NotShadowCaster,
        ));
        if speed != 0. {
            layer.insert(Orbit { speed, phase });
        }
    }
    entity
}

pub(crate) fn sync(
    mut commands: Commands,
    stage: Res<Stage>,
    client: Option<Res<WorldClient>>,
    mut battlefields: ResMut<Battlefields>,
    mut drawing: Drawing,
) {
    let current = client.as_ref().and_then(|client| {
        let view = client.view.as_deref()?;
        (stage.view == View::Explore(view.me.zone, view.exit))
            .then_some(((stage.root?, client.revision), view))
    });
    let source = current.map(|(source, _)| source);
    if source == battlefields.source {
        return;
    }
    let mut previous = std::mem::take(&mut battlefields.fields);
    if source.map(|(root, _)| root) != battlefields.source.map(|(root, _)| root) {
        for field in std::mem::take(&mut previous).into_values() {
            commands.entity(field.entity).try_despawn();
        }
    }
    battlefields.source = source;
    battlefields.actors.clear();
    if let Some(((root, _), view)) = current {
        for plan in view.arenas.iter().filter_map(|arena| layout(view, arena)) {
            let entity = if let Some(old) = previous.remove(&plan.key) {
                if plan.shape != old.shape {
                    commands.entity(old.entity).insert(plan.shape.pose());
                }
                old.entity
            } else {
                spawn(&mut commands, root, &mut drawing, &plan)
            };
            battlefields.fields.insert(
                plan.key,
                Field {
                    shape: plan.shape,
                    entity,
                    watch: plan.watch,
                },
            );
            battlefields.actors.extend(plan.actors);
        }
    }
    for field in previous.into_values() {
        commands.entity(field.entity).try_despawn();
    }
}

pub(crate) fn animate(
    time: Res<Time>,
    motion: Res<MotionSettings>,
    mut layers: Query<(&Orbit, &mut Transform, &MeshMaterial3d<art::Ember>)>,
    mut materials: ResMut<Assets<art::Ember>>,
) {
    // Wrapping both orbits at whole turns keeps long sessions numerically
    // stable without a discontinuity in either rotation.
    for (orbit, mut pose, material) in &mut layers {
        let running = u32::from(!motion.reduced);
        if materials
            .get(&material.0)
            .is_some_and(|m| m.running != running)
            && let Some(mut m) = materials.get_mut(&material.0)
        {
            m.running = running;
        }
        pose.set_if_neq(orbit.pose(time.elapsed_secs_f64(), motion.reduced));
    }
}

#[cfg(test)]
mod tests;
