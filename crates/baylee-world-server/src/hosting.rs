//! A worker never resumes its own copy after a lost socket. The realm
//! creates new assignments and restores their exact player checkpoints.

use std::collections::BTreeMap;

use baylee_world_engine::{Simulation, World};
use baylee_world_protocol::{WorkerDown, WorkerUp, Zone};
use uuid::Uuid;

struct Active<'a> {
    epoch: u64,
    simulation: Simulation<'a>,
}

pub(super) struct Hosting<'a> {
    world: &'a World,
    capacity: u8,
    // Keep retired generations too. A delayed duplicate assignment after
    // Revoke must not recreate its old zone.
    latest: BTreeMap<Zone, u64>,
    active: BTreeMap<Zone, Active<'a>>,
}

#[derive(Debug, thiserror::Error, Eq, PartialEq)]
pub(super) enum InvalidOrder {
    #[error("realm exceeded advertised zone capacity")]
    Capacity,
    #[error("rejected invalid realm checkpoint or full roster")]
    Admission,
}

impl<'a> Hosting<'a> {
    pub(super) fn new(world: &'a World, capacity: u8) -> Self {
        Self {
            world,
            capacity,
            latest: BTreeMap::new(),
            active: BTreeMap::new(),
        }
    }

    pub(super) fn apply(&mut self, message: &WorkerDown) -> Result<Option<WorkerUp>, InvalidOrder> {
        match *message {
            WorkerDown::Orders {
                zone,
                epoch,
                ref orders,
            } => {
                if let Some(assignment) = self.owner(zone, epoch) {
                    assignment.orders(orders);
                }
            }
            WorkerDown::Assign { zone, epoch } => {
                if !self.world.regions().contains(&zone) {
                    return Err(InvalidOrder::Admission);
                }
                if self.latest.get(&zone).is_some_and(|&last| last >= epoch) {
                    return Ok(None);
                }
                if !self.active.contains_key(&zone)
                    && self.active.len() >= usize::from(self.capacity)
                {
                    return Err(InvalidOrder::Capacity);
                }
                self.latest.insert(zone, epoch);
                self.active.insert(
                    zone,
                    Active {
                        epoch,
                        simulation: Simulation::new(self.world, zone),
                    },
                );
                tracing::info!(?zone, epoch, "accepted zone");
            }
            WorkerDown::Revoke { zone, epoch } => {
                if self.latest.get(&zone).is_none_or(|&last| last <= epoch) {
                    self.latest.insert(zone, epoch);
                    self.active.remove(&zone);
                    tracing::info!(?zone, epoch, "released zone");
                }
            }
            WorkerDown::Enter {
                zone,
                epoch,
                id,
                at,
                speed_percent,
            } => {
                if let Some(assignment) = self.owner(zone, epoch) {
                    if !assignment.enter_at_speed(id, at, speed_percent) {
                        return Err(InvalidOrder::Admission);
                    }
                    tracing::debug!(?zone, epoch, "restored traveller");
                }
            }
            WorkerDown::Leave { zone, epoch, id } => {
                if let Some(assignment) = self.owner(zone, epoch) {
                    assignment.leave(id);
                    tracing::debug!(?zone, epoch, "removed traveller");
                }
            }
            WorkerDown::Move {
                zone,
                epoch,
                id,
                to,
            } => {
                if let Some(assignment) = self.owner(zone, epoch)
                    && !assignment.move_to(id, to)
                {
                    tracing::debug!(?zone, epoch, "discarded invalid movement intent");
                }
            }
            WorkerDown::Steer {
                zone,
                epoch,
                id,
                direction,
            } => {
                if let Some(assignment) = self.owner(zone, epoch)
                    && !assignment.steer(id, direction)
                {
                    tracing::debug!(?zone, epoch, "discarded invalid steering intent");
                }
            }
            WorkerDown::WalkSpeed {
                zone,
                epoch,
                id,
                speed_percent,
                revision,
            } => return Ok(self.update_walk_speed(zone, epoch, id, speed_percent, revision)),
            WorkerDown::Heartbeat => {}
        }
        Ok(None)
    }

    fn update_walk_speed(
        &mut self,
        zone: Zone,
        epoch: u64,
        id: Uuid,
        speed_percent: u8,
        revision: u64,
    ) -> Option<WorkerUp> {
        let simulation = self.owner(zone, epoch)?;
        simulation
            .set_walk_speed(id, speed_percent)
            .then_some(WorkerUp::WalkSpeedApplied {
                zone,
                epoch,
                id,
                revision,
            })
    }

    fn owner(&mut self, zone: Zone, epoch: u64) -> Option<&mut Simulation<'a>> {
        self.active
            .get_mut(&zone)
            .filter(|active| active.epoch == epoch)
            .map(|active| &mut active.simulation)
    }

    pub(super) fn tick(&mut self) -> Vec<WorkerUp> {
        self.active
            .iter_mut()
            .filter_map(|(&zone, active)| {
                let frame = active.simulation.tick();
                if frame.actors.is_empty() && frame.npcs.is_empty() {
                    return None;
                }
                tracing::trace!(
                    ?zone,
                    epoch = active.epoch,
                    actors = frame.actors.len(),
                    npcs = frame.npcs.len(),
                    "zone step"
                );
                Some(WorkerUp::Frame {
                    zone,
                    epoch: active.epoch,
                    actors: frame.actors,
                    npcs: frame.npcs,
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_world_protocol::{Point, WorkerDown::*};

    #[test]
    fn retired_assignments_cannot_move_or_resurrect() {
        let world = World::builtin().unwrap();
        let mut host = Hosting::new(&world, 1);
        let zone = Zone::Town;
        let id = Uuid::now_v7();
        let at = world.zone(zone).spawn;
        let to = Point { x: 0, z: 90 };
        let assign = |epoch| Assign { zone, epoch };
        let enter = |epoch| Enter {
            zone,
            epoch,
            id,
            at,
            speed_percent: 0,
        };
        let walk = |epoch| Move {
            zone,
            epoch,
            id,
            to,
        };
        let revoke = |epoch| Revoke { zone, epoch };
        for event in [assign(1), enter(1), walk(1), assign(1)] {
            host.apply(&event).unwrap();
        }
        assert_eq!(host.tick().len(), 1);
        for event in [revoke(1), assign(1), enter(1), walk(1)] {
            host.apply(&event).unwrap();
        }
        assert!(host.active.is_empty());
        assert!(host.tick().is_empty());
        for event in [assign(3), enter(3), assign(2), revoke(1), walk(2)] {
            host.apply(&event).unwrap();
        }
        assert!(host.tick().is_empty());
        host.apply(&walk(3)).unwrap();
        host.apply(&Leave { zone, epoch: 2, id }).unwrap();
        assert!(matches!(host.tick().as_slice(),
            [WorkerUp::Frame { epoch: 3, actors, .. }] if actors[0].at == Point { x: 0, z: 45 }
        ));
        // Even a promotion without an intervening revoke starts empty.
        host.apply(&assign(4)).unwrap();
        host.apply(&walk(4)).unwrap();
        assert!(host.tick().is_empty());
    }

    #[test]
    fn an_expired_owner_cannot_steer_or_stop_a_current_walker() {
        let world = World::builtin().unwrap();
        let mut host = Hosting::new(&world, 1);
        let zone = Zone::Town;
        let id = Uuid::now_v7();
        let at = world.zone(zone).spawn;
        let steer = |epoch, z| Steer {
            zone,
            epoch,
            id,
            direction: Point { x: 0, z },
        };
        for event in [
            Assign { zone, epoch: 2 },
            Enter {
                zone,
                epoch: 2,
                id,
                at,
                speed_percent: 0,
            },
            steer(1, 100),
            steer(2, i16::MIN),
        ] {
            host.apply(&event).unwrap();
        }
        assert!(host.tick().is_empty());
        host.apply(&steer(2, 100)).unwrap();
        host.apply(&steer(1, 0)).unwrap();
        assert!(matches!(host.tick().as_slice(),
            [WorkerUp::Frame { epoch: 2, actors, .. }] if actors[0].at == Point { x: 0, z: 45 }
        ));
        host.apply(&steer(2, 0)).unwrap();
        assert!(host.tick().is_empty());
    }

    #[test]
    fn speed_updates_acknowledge_the_live_generation_without_stopping_the_route() {
        let world = World::builtin().unwrap();
        let mut host = Hosting::new(&world, 1);
        let zone = Zone::Town;
        let id = Uuid::now_v7();
        let at = world.zone(zone).spawn;
        for event in [
            Assign { zone, epoch: 2 },
            Enter {
                zone,
                epoch: 2,
                id,
                at,
                speed_percent: 20,
            },
            Move {
                zone,
                epoch: 2,
                id,
                to: Point { x: 0, z: 90 },
            },
        ] {
            host.apply(&event).unwrap();
        }
        let slow = |epoch| WalkSpeed {
            zone,
            epoch,
            id,
            speed_percent: 0,
            revision: 3,
        };
        assert_eq!(host.apply(&slow(1)).unwrap(), None);
        assert!(matches!(host.tick().as_slice(),
            [WorkerUp::Frame { actors, .. }] if actors[0].at == Point { x: 0, z: 46 }
        ));
        assert_eq!(
            host.apply(&slow(2)).unwrap(),
            Some(WorkerUp::WalkSpeedApplied {
                zone,
                epoch: 2,
                id,
                revision: 3
            }),
        );
        assert!(matches!(host.tick().as_slice(),
            [WorkerUp::Frame { actors, .. }] if actors[0].at == Point { x: 0, z: 51 }
        ));
    }

    #[test]
    fn npc_orders_apply_only_to_the_live_generation() {
        let world = World::builtin().unwrap();
        let mut host = Hosting::new(&world, 1);
        let zone = Zone::Forest;
        let id = Uuid::now_v7();
        let pursue = |epoch| Orders {
            zone,
            epoch,
            orders: vec![baylee_world_protocol::NpcOrder::Pursue {
                enemy: 19,
                target: id,
            }],
        };
        for event in [
            Assign { zone, epoch: 2 },
            Enter {
                zone,
                epoch: 2,
                id,
                at: Point { x: -20, z: 33 },
                speed_percent: 0,
            },
            pursue(1),
        ] {
            host.apply(&event).unwrap();
        }
        assert!(host.tick().is_empty());
        host.apply(&pursue(2)).unwrap();
        assert!(matches!(host.tick().as_slice(),
            [WorkerUp::Frame { epoch: 2, npcs, .. }] if npcs[0].id == 19
        ));
        host.apply(&Assign { zone, epoch: 3 }).unwrap();
        assert!(host.tick().is_empty());
    }

    #[test]
    fn one_worker_can_advance_all_regions_in_the_same_tick() {
        let world = World::builtin().unwrap();
        let mut host = Hosting::new(&world, u8::try_from(Zone::ALL.len()).unwrap());
        let mut expected = BTreeMap::new();
        for (epoch, zone) in (1_u64..).zip(Zone::ALL) {
            let id = Uuid::now_v7();
            let at = world.zone(zone).spawn;
            expected.insert(
                zone,
                (
                    epoch,
                    id,
                    Point {
                        x: at.x,
                        z: at.z - 5,
                    },
                ),
            );
            for message in [
                Assign { zone, epoch },
                Enter {
                    zone,
                    epoch,
                    id,
                    at,
                    speed_percent: 0,
                },
                Steer {
                    zone,
                    epoch,
                    id,
                    direction: Point { x: 0, z: -100 },
                },
            ] {
                host.apply(&message).unwrap();
            }
        }
        for message in host.tick() {
            let WorkerUp::Frame {
                zone,
                epoch,
                actors,
                ..
            } = message
            else {
                panic!("missing frame")
            };
            assert_eq!(actors.len(), 1);
            assert_eq!(
                expected.remove(&zone),
                Some((epoch, actors[0].id, actors[0].at))
            );
        }
        assert!(expected.is_empty());
    }

    #[test]
    fn restoring_a_wide_checkpoint_requires_a_wide_region_in_the_loaded_pack() {
        let current = World::builtin().unwrap();
        let legacy = World::from_json(include_bytes!(
            "../../baylee-world-engine/content/sonnenhain.json"
        ))
        .unwrap();
        let at = Point { x: 0, z: -310 };
        let enter = |world: &World, zone| {
            let mut host = Hosting::new(world, 1);
            host.apply(&Assign { zone, epoch: 1 })?;
            host.apply(&Enter {
                zone,
                epoch: 1,
                id: Uuid::now_v7(),
                at,
                speed_percent: 0,
            })
        };
        assert_eq!(enter(&current, Zone::Forest), Ok(None));
        for (world, zone) in [
            (&legacy, Zone::Forest),
            (&legacy, Zone::Summit),
            (&current, Zone::Town),
            (&current, Zone::Dungeon),
        ] {
            assert_eq!(enter(world, zone), Err(InvalidOrder::Admission));
        }
    }

    #[test]
    fn refuse_overcommit_and_invalid_checkpoints() {
        let world = World::builtin().unwrap();
        let mut host = Hosting::new(&world, 1);
        let zone = Zone::Town;
        host.apply(&Assign { zone, epoch: 1 }).unwrap();
        let next = Assign {
            zone: Zone::Forest,
            epoch: 2,
        };
        assert_eq!(host.apply(&next), Err(InvalidOrder::Capacity));
        let invalid = Enter {
            zone,
            epoch: 1,
            id: Uuid::now_v7(),
            at: Point { x: 0, z: 0 },
            speed_percent: 0,
        };
        assert_eq!(host.apply(&invalid), Err(InvalidOrder::Admission));
        host.apply(&Revoke { zone, epoch: 1 }).unwrap();
        host.apply(&next).unwrap();
    }
}
