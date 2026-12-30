//! Hit testing and paint read the same clipped rectangles. A compact page
//! lends its toolbar to the missing destinations until the hand opens.
use super::{DeckTab, Grip, Page, Target, grasp};
use crate::lobby::{Phrase, Zone};
use bevy::{
    prelude::*,
    ui::{CalculatedClip, UiGlobalTransform},
};

#[derive(Component)]
pub(crate) struct Dock;
/// The search foot still accepts a release. Keep its key hints clear.
#[derive(Component)]
pub(crate) struct LightOn(pub Entity);
#[derive(Component)]
pub(crate) struct Row(pub usize, pub Zone);
#[derive(Component)]
pub(crate) struct Latest;
#[derive(Component)]
pub(crate) struct PoolCount;

#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Places<'w, 's> {
    nodes: Query<
        'w,
        's,
        (
            &'static ComputedNode,
            &'static UiGlobalTransform,
            Option<&'static CalculatedClip>,
        ),
    >,
    targets: Query<
        'w,
        's,
        (
            Entity,
            &'static Target,
            Option<&'static InheritedVisibility>,
        ),
    >,
    docks: Query<'w, 's, Entity, With<Dock>>,
    lights: Query<'w, 's, &'static LightOn>,
    rows: Query<'w, 's, (Entity, &'static Row)>,
    results: Query<'w, 's, (Entity, &'static super::Press), With<crate::buildui::PoolRowAt>>,
    last: Query<'w, 's, Entity, With<Latest>>,
    pool_count: Query<'w, 's, Entity, With<PoolCount>>,
    roles: Query<'w, 's, &'static crate::shellkit::Role>,
    children: Query<'w, 's, &'static Children>,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Place {
    pub target: Target,
    pub area: Rect,
    pub light: Rect,
    pub strip: bool,
    pub reason: Option<Phrase>,
}

#[derive(Default, PartialEq)]
pub(super) struct Board {
    pub places: Vec<Place>,
    pub dock: Option<Entity>,
    pub hot: Option<usize>,
    pub mark: Option<Rect>,
}

impl Board {
    pub fn hit(&self) -> Option<Place> {
        self.hot.map(|i| self.places[i])
    }

    fn strip(&mut self, missing: &[Target], area: Rect, at: Vec2, dt: f32, offset: &mut f32) {
        let n = f32::from(u16::try_from(missing.len()).unwrap_or(u16::MAX));
        let pitch = (area.width() / n).clamp(124., 198.);
        let width = (pitch * n).min(area.width());
        let left = area.center().x - width * 0.5;
        let high = area.height().min(58.);
        let y = area.center().y - high * 0.5;
        let delta = if area.contains(at) {
            grasp::edge_scroll(at.x - left, width, dt)
        } else {
            0.
        };
        *offset = (*offset + delta).clamp(0., (pitch * n - width).max(0.));
        for (&target, i) in missing.iter().zip(0..u16::MAX) {
            let x = left + pitch * f32::from(i) - *offset;
            let x0 = (x + 3.).max(left);
            let x1 = (x + pitch - 3.).min(left + width);
            if x1 - x0 > 10. {
                self.places.push(Place {
                    target,
                    area: Rect::new(x0, y, x1, y + high),
                    light: Rect::new(x0, y, x1, y + high),
                    strip: true,
                    reason: None,
                });
            }
        }
    }
}

impl Places<'_, '_> {
    pub fn rect(&self, e: Entity) -> Option<Rect> {
        let (node, transform, clip) = self.nodes.get(e).ok()?;
        let mut r = Rect::from_center_size(transform.translation, node.size());
        if let Some(bounds) = clip.and_then(crate::shellkit::clip_bounds) {
            r = r.intersect(bounds);
        }
        let s = node.inverse_scale_factor();
        (!r.is_empty()).then(|| Rect::from_corners(r.min * s, r.max * s))
    }

    pub fn tab(&self, tab: DeckTab) -> Option<Entity> {
        self.targets.iter().find_map(|(e, t, visible)| {
            (*t == Target::Tab(tab) && visible.is_none_or(|v| v.get()) && self.rect(e).is_some())
                .then_some(e)
        })
    }

    pub fn count(&self, target: Target) -> Option<Entity> {
        match target {
            Target::Pick => self.pool_count.iter().next(),
            Target::Tab(tab) => self
                .children
                .iter_descendants(self.tab(tab)?)
                .find(|&e| self.roles.get(e) == Ok(&crate::shellkit::Role::Count)),
            _ => None,
        }
    }

    /// The destination survives a retained list replacing its rows on edit.
    pub fn row(&self, target: Target, slot: Option<usize>) -> Option<Rect> {
        if target == Target::Pick {
            return self.last.iter().find_map(|e| self.rect(e));
        }
        let slot = slot?;
        if target == Target::Pool {
            let press = super::Press::Build(crate::lobby::BuildPress::Inspect(slot));
            return self
                .results
                .iter()
                .find_map(|(e, p)| (*p == press).then(|| self.rect(e)).flatten());
        }
        let zone = match target {
            Target::Tab(DeckTab::Main) => Zone::Main,
            Target::Tab(DeckTab::Side) => Zone::Side,
            _ => return None,
        };
        self.rows
            .iter()
            .find_map(|(e, r)| (r.0 == slot && r.1 == zone).then(|| self.rect(e)).flatten())
    }

    pub fn board(
        &self,
        page: &Page,
        grip: &Grip,
        size: Vec2,
        at: Vec2,
        dt: f32,
        offset: &mut f32,
    ) -> Board {
        let mut board = Board::default();
        let screen = Rect::from_corners(Vec2::ZERO, size);
        for (e, &target, visible) in &self.targets {
            if visible.is_some_and(|v| !v.get()) {
                continue;
            }
            let Some(target) = grip.resolve(&page.state, target) else {
                continue;
            };
            let Some(r) = self.rect(e) else { continue };
            let area = r.intersect(screen);
            if area.width() >= 12. && area.height() >= 12. {
                let light = self
                    .lights
                    .get(e)
                    .ok()
                    .and_then(|l| self.rect(l.0))
                    .map_or(area, |r| r.intersect(area));
                board.places.push(Place {
                    target,
                    area,
                    light,
                    strip: false,
                    reason: None,
                });
            }
        }
        let missing: Vec<_> = grip
            .places
            .iter()
            .copied()
            .filter(|t| {
                !matches!(t, Target::Pick | Target::Seat(_))
                    && !board.places.iter().any(|p| p.target == *t)
            })
            .collect();
        if !missing.is_empty()
            && let Some((e, area)) = self.docks.iter().find_map(|e| Some((e, self.rect(e)?)))
        {
            board.dock = Some(e);
            board.strip(&missing, area.intersect(screen), at, dt, offset);
        }
        for place in &mut board.places {
            place.reason = grip.actions(&page.state, place.target).err();
        }
        board.hot = board
            .places
            .iter()
            .enumerate()
            .filter(|(_, p)| p.area.contains(at))
            .min_by(|(_, a), (_, b)| {
                b.strip
                    .cmp(&a.strip)
                    .then(a.area.width().total_cmp(&b.area.width()))
            })
            .map(|(i, _)| i);
        if let Some(place) = board.hit().filter(|p| p.reason.is_none()) {
            board.mark = self.row(place.target, grip.slot(&page.state));
        }
        board
    }
}
