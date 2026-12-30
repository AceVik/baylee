//! A release keeps the lifted face alive while the page applies its edit.
//! Resolve the row and its count anew: either can have been replaced.
use super::{DeckTab, Page, Target, face::Face, paint::Pose, places::Place};
use bevy::prelude::*;

pub(super) struct Flight {
    pub face: Face,
    pub from: Pose,
    pub home: Vec2,
    pub slot: Option<usize>,
    pub place: Option<Place>,
    pub count: Option<Target>,
    pub accepted: bool,
    pub beating: Option<Entity>,
    pub age: f32,
}

impl Flight {
    fn end(&self, page: &Page, place: Place) -> Vec2 {
        if let Some(row) = page.places.row(place.target, self.slot) {
            return Vec2::new(
                row.min.x + row.height().min(row.width()) * 0.42,
                row.center().y,
            );
        }
        if let Target::Tab(tab) = place.target
            && let Some(area) = page.places.tab(tab).and_then(|e| page.places.rect(e))
        {
            return area.center();
        }
        place.light.center()
    }

    pub fn advance(&mut self, c: &mut Commands, page: &Page, dt: f32) -> bool {
        const GLIDE: f32 = 0.21;
        const BEAT: f32 = 0.24;
        if page.prefs.all().reduce_motion {
            self.clear(c);
            return false;
        }
        let before = self.age;
        self.age += dt.min(0.06);
        let place = self.place.filter(|_| self.accepted);
        if self.age < GLIDE {
            let t = 1. - (1. - self.age / GLIDE).powi(3);
            let end = place.map_or(self.home, |p| self.end(page, p));
            Pose {
                middle: self.from.middle.lerp(end, t),
                angle: self.from.angle * (1. - t),
                scale: self.from.scale * (1. - 0.78 * t),
            }
            .draw(c, &self.face);
            return true;
        }
        if before < GLIDE {
            c.entity(self.face.entity).try_despawn();
        }
        let Some(count) = self.count.filter(|_| place.is_some()) else {
            return false;
        };
        let t = ((self.age - GLIDE) / BEAT).min(1.);
        let next = page.places.count(count);
        if next != self.beating
            && let Some(old) = self.beating
        {
            c.entity(old).try_insert(UiTransform::IDENTITY);
        }
        self.beating = next;
        if let Some(e) = next {
            let scale = if t >= 1. {
                1.
            } else {
                1. + 0.34 * (t * std::f32::consts::PI).sin()
            };
            c.entity(e)
                .try_insert(UiTransform::from_scale(Vec2::splat(scale)));
        }
        t < 1.
    }

    pub fn clear(&self, c: &mut Commands) {
        c.entity(self.face.entity).try_despawn();
        if let Some(e) = self.beating {
            c.entity(e).try_insert(UiTransform::IDENTITY);
        }
    }
}

pub(super) fn count(target: Target, tab: DeckTab) -> Option<Target> {
    match target {
        Target::Pool => Some(Target::Tab(tab)),
        Target::Leader => Some(Target::Tab(DeckTab::Main)),
        Target::Tab(_) | Target::Pick => Some(target),
        _ => None,
    }
}
