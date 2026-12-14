//! A single click chooses one private drop. Only the server can remove it.
use super::{HOLD_DELAY, Intent, Point, Pointer, Route, Snapshot, TIMEOUT, Vec2, Vec3, ground};
use baylee_world_protocol::GroundDrop;

impl Pointer<'_, '_> {
    pub(super) fn drop_at(&self, cursor: Vec2, world: &Snapshot) -> Option<GroundDrop> {
        let (camera, pose) = self.camera.single().ok()?;
        world
            .me
            .drops
            .iter()
            .filter(|d| d.zone == world.me.zone)
            .filter_map(|drop| {
                let centre = ground(drop.at) + Vec3::Y * 0.50;
                let point = camera.world_to_viewport(pose, centre).ok()?;
                let edge = camera
                    .world_to_viewport(pose, centre + Vec3::X * 0.45)
                    .ok()?;
                let distance = cursor.distance(point);
                (distance <= point.distance(edge).max(15.)).then_some((distance, *drop))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, drop)| drop)
    }
}

impl Route {
    /// Return None to pass this input to actor or ground picking.
    pub(super) fn collect(
        &mut self,
        world: &Snapshot,
        now: f64,
        click: bool,
        hovered: Option<GroundDrop>,
    ) -> Option<Vec<Intent>> {
        if click {
            self.pickup = hovered.map(|d| d.id);
        }
        let id = self.pickup?;
        let Some(drop) = world
            .me
            .drops
            .iter()
            .find(|d| d.id == id && d.zone == world.me.zone)
            .filter(|_| click || now < self.until)
        else {
            *self = Self::default();
            return Some(vec![]);
        };
        if world.can_reach(drop.at) {
            let mut intents = Vec::new();
            if self.last.is_some_and(|at| at != world.me.at) {
                intents.push(Intent::Steer(Point::default()));
            }
            intents.push(Intent::Pickup(id));
            *self = Self::default();
            return Some(intents);
        }
        if click {
            *self = Self {
                pickup: Some(id),
                last: Some(drop.at),
                until: now + TIMEOUT,
                turn_until: now + HOLD_DELAY,
                ..Self::default()
            };
            return Some(vec![Intent::Move(drop.at)]);
        }
        Some(vec![])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_world_protocol::{Prize, Zone};
    use uuid::Uuid;

    #[test]
    fn approach_one_pickup_once_and_cancel_stale_targets() {
        let mut world = crate::tests::snapshot(Zone::Town);
        let drop = GroundDrop {
            id: Uuid::now_v7(),
            at: Point { x: 0, z: 110 },
            zone: Zone::Town,
            prize: Prize::Card(1),
        };
        world.me.drops.push(drop);
        let mut route = Route::default();
        assert_eq!(
            route.collect(&world, 0., true, Some(drop)),
            Some(vec![Intent::Move(drop.at)])
        );
        assert_eq!(route.collect(&world, 0.2, false, None), Some(vec![]));
        world.me.at.z = 90;
        assert_eq!(
            route.collect(&world, 1., false, None),
            Some(vec![
                Intent::Steer(Point::default()),
                Intent::Pickup(drop.id)
            ])
        );
        assert!(route.collect(&world, 1.1, false, None).is_none());
        world.me.at.z = 40;
        route.collect(&world, 2., true, Some(drop));
        world.me.drops.clear();
        assert_eq!(route.collect(&world, 3., false, None), Some(vec![]));
        assert!(route.pickup.is_none());
    }
}
