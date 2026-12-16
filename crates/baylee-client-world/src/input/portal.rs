//! Selecting the private opening means approach and use once. Holding the
//! pointer on the ground keeps normal steering, even through its silhouette.
use super::{HOLD_DELAY, Intent, Pointer, Route, Snapshot, TIMEOUT, Vec2, Vec3, ground};

impl Pointer<'_, '_> {
    pub(super) fn portal_at(&self, cursor: Vec2, world: &Snapshot) -> bool {
        let Some(place) = world.me.portal else {
            return false;
        };
        let Ok((camera, pose)) = self.camera.single() else {
            return false;
        };
        let base = ground(place.town);
        let project = |offset| camera.world_to_viewport(pose, base + offset).ok();
        let (Some(top), Some(bottom), Some(edge)) = (
            project(Vec3::Y * 1.86),
            project(Vec3::Y * 0.22),
            project(Vec3::Y * 0.22 + Vec3::X * 0.65),
        ) else {
            return false;
        };
        let axis = top - bottom;
        let t = (cursor - bottom).dot(axis) / axis.length_squared().max(1.);
        cursor.distance(bottom + axis * t.clamp(0., 1.)) <= edge.distance(bottom).max(10.)
    }
}

impl Route {
    pub(super) fn through_portal(
        &mut self,
        world: &Snapshot,
        now: f64,
        click: bool,
        hit: bool,
    ) -> Option<Vec<Intent>> {
        if click {
            self.portal = world.me.portal.filter(|_| hit);
        }
        let place = self.portal?;
        if world.me.portal != Some(place) || (!click && now >= self.until) {
            *self = Self::default();
            return Some(vec![]);
        }
        if world.can_reach_portal(place.town) {
            *self = Self::default();
            return Some(vec![Intent::TownPortal]);
        }
        if click {
            *self = Self {
                portal: Some(place),
                last: Some(place.town),
                until: now + TIMEOUT,
                turn_until: now + HOLD_DELAY,
                ..Self::default()
            };
            return Some(vec![Intent::Move(place.town)]);
        }
        Some(vec![])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_world_protocol::{Point, ReturnPortal, Zone};

    #[test]
    fn approach_then_return_once_and_never_through_an_expired_gate() {
        let mut world = crate::tests::snapshot(Zone::Town);
        let town = world.me.at;
        world.me.portal = Some(ReturnPortal {
            origin: Zone::Forest,
            at: Point::default(),
            town,
        });
        world.me.at.z += 45;
        let mut route = Route::default();
        assert_eq!(
            route.through_portal(&world, 0., true, true),
            Some(vec![Intent::Move(town)])
        );
        route.suspend(false);
        assert_eq!(route.portal, world.me.portal);
        assert_eq!(
            route.through_portal(&world, 0.5, false, false),
            Some(vec![])
        );
        world.me.at = town;
        assert_eq!(
            route.through_portal(&world, 1., false, false),
            Some(vec![Intent::TownPortal])
        );
        assert!(route.through_portal(&world, 1.1, false, false).is_none());
        world.me.at.z += 45;
        route.through_portal(&world, 2., true, true);
        world.me.portal = None;
        assert_eq!(
            route.through_portal(&world, 2.1, false, false),
            Some(vec![])
        );
        assert!(route.portal.is_none());
    }
}
