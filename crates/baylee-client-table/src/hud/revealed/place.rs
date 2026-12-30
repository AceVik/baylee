//! Leave the hand, pass shelf and projected plates outside the paper.
use super::{Duel, PlayerId, RevealRevision};
use bevy::prelude::*;

pub(super) fn anchors(
    duel: &Duel,
    shown: Option<&crate::table::ShownRig>,
    window: Vec2,
    step: f32,
) -> Vec<(PlayerId, Rect)> {
    let Some((view, rig)) = duel.view.as_ref().zip(shown.and_then(|s| s.rig())) else {
        return Vec::new();
    };
    let lens = crate::table::Lens::new(rig, window);
    view.seats
        .iter()
        .filter_map(|s| {
            let q = crate::hud::plate_beside(duel, &lens, s.player, step)?.quad;
            let min = q.into_iter().fold(Vec2::MAX, Vec2::min).round();
            let max = q.into_iter().fold(Vec2::MIN, Vec2::max).round();
            Some((s.player, Rect::from_corners(min, max)))
        })
        .collect()
}

pub(super) fn floor(rev: &RevealRevision) -> f32 {
    if rev.phone {
        if rev.window.y > 500. {
            super::super::HAND_ZONE_H + 56.
        } else {
            super::super::PHONE_FLOOR.max(96.)
        }
    } else {
        super::super::HAND_ZONE_H + 56.
    }
}

pub(super) fn desk(rev: &RevealRevision, player: PlayerId, wanted: Vec2) -> Rect {
    let phone = rev.phone;
    let margin = if phone {
        4.
    } else if rev.anchors.len() > 2 && rev.window.y < 850. {
        6.
    } else {
        14.
    };
    let space = Rect::from_corners(
        Vec2::splat(margin),
        rev.window - Vec2::new(if phone { 54. } else { margin }, floor(rev)),
    );
    let mut rooms = vec![space];
    for (_, plate) in &rev.anchors {
        let was = std::mem::take(&mut rooms);
        for area in was {
            if area.intersect(*plate).is_empty() {
                rooms.push(area);
                continue;
            }
            for mut part in [0, 1, 2, 3].map(|i| {
                let mut part = area;
                match i {
                    0 => part.max.x = plate.min.x - margin,
                    1 => part.min.x = plate.max.x + margin,
                    2 => part.max.y = plate.min.y - margin,
                    _ => part.min.y = plate.max.y + margin,
                }
                part
            }) {
                if part.width() >= 300. && part.height() >= 166. {
                    part.min = part.min.round();
                    rooms.push(part);
                }
            }
        }
    }
    let seat = rev
        .anchors
        .iter()
        .find(|(p, _)| *p == player)
        .map(|(_, r)| r.center());
    let mut best = space;
    let mut score = f32::MIN;
    for area in rooms {
        let size = area.size().min(wanted);
        let half = size * 0.5;
        let mut center = space.center();
        if rev.folded {
            center.y = space.min.y + half.y;
        } else if let Some(at) = seat {
            center.y += (center.y - at.y).clamp(-100., 100.);
        }
        let origin = (center - half)
            .clamp(area.min, area.min.max(area.max - size))
            .round();
        let available = (size.x / wanted.x) * (size.y / wanted.y)
            - (origin + half - center).length() / space.width() * 0.16;
        if available > score {
            score = available;
            best = Rect::from_corners(origin, origin + size);
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_shelf_and_both_plates_stay_free() {
        for (x, y) in [
            (844., 390.),
            (915., 412.),
            (1366., 768.),
            (1920., 1080.),
            (3840., 2160.),
        ] {
            let rev = RevealRevision {
                window: Vec2::new(x, y),
                phone: y < 500.,
                anchors: vec![
                    (PlayerId::new(1), Rect::new(0., 80., 144., 115.)),
                    (PlayerId::new(0), Rect::new(x - 145., 160., x, 196.)),
                ],
                ..default()
            };
            let r = desk(&rev, PlayerId::new(1), Vec2::new(880., 510.));
            assert!(r.max.y <= y - 90.);
            assert!(rev.anchors.iter().all(|(_, p)| r.intersect(*p).is_empty()));
        }
    }
}
