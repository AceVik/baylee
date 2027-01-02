//! Where a call stands on the glass, and the hand that moves it: the card and
//! the bar by any part that is no button, the window by its picture, and the
//! window's size by every edge and corner. Twice on the window fills the
//! glass, and twice more brings it back.
use super::{
    Calls, Placed, Size,
    draw::{self, Face, Surface},
    zoom,
};
use crate::{
    shellkit::pointer::{Grabbable, Pullable},
    social::pull::{Hands, Side},
};
use bevy::{
    math::{Rect, Vec2},
    picking::{
        events::{PointerClick, PointerDrag, PointerDragEnd},
        pointer::PointerButton,
    },
    prelude::*,
};

/// The air a call keeps to the edge of the glass where it stands by itself.
pub(super) const MARGIN: f32 = 12.;
/// How near the edge it is drawn to [`MARGIN`].
const SNAP: f32 = 10.;
/// The least a window with a picture measures: its four buttons and a picture
/// in which a face can be told.
pub(super) const LEAST: Vec2 = Vec2::new(288., 180.);

/// What a press and a pull on a node do to the call.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Grip {
    Body,
    Pull(Side),
}

/// `rect` no smaller than `least`, no larger than `glass`, and whole on it.
pub(super) fn within(rect: Rect, least: Vec2, glass: Vec2) -> Rect {
    let size = rect.size().max(least.min(glass)).min(glass);
    let at = rect.min.clamp(Vec2::ZERO, glass - size);
    Rect::from_corners(at, at + size)
}

/// `rect` carried by `by`. Near an edge it is drawn to the margin there.
fn carried(rect: Rect, by: Vec2, glass: Vec2) -> Rect {
    let snap = |at: f32, size: f32, glass: f32| {
        let end = glass - size - MARGIN;
        if (at - MARGIN).abs() <= SNAP {
            MARGIN
        } else if (at - end).abs() <= SNAP {
            end
        } else {
            at
        }
    };
    let (at, size) = (rect.min + by, rect.size());
    let at = Vec2::new(snap(at.x, size.x, glass.x), snap(at.y, size.y, glass.y));
    within(Rect::from_corners(at, at + size), Vec2::ZERO, glass)
}

/// One side or two pulled by `by`, the others standing where they stood.
fn pulled(rect: Rect, side: Side, by: Vec2, least: Vec2, glass: Vec2) -> Rect {
    let mut to = rect;
    let least = least.min(glass);
    match side.x {
        1 => to.max.x = (rect.max.x + by.x).clamp((rect.min.x + least.x).min(glass.x), glass.x),
        -1 => to.min.x = (rect.min.x + by.x).clamp(0., (rect.max.x - least.x).max(0.)),
        _ => {}
    }
    // The pointer's way down is the glass's; a side's `y` runs up.
    match side.y {
        1 => to.min.y = (rect.min.y + by.y).clamp(0., (rect.max.y - least.y).max(0.)),
        -1 => to.max.y = (rect.max.y + by.y).clamp((rect.min.y + least.y).min(glass.y), glass.y),
        _ => {}
    }
    to
}

#[allow(clippy::too_many_arguments)] // a Bevy system: the hand and what it holds
pub(super) fn hold(
    drags: Option<MessageReader<PointerDrag>>,
    ends: Option<MessageReader<PointerDragEnd>>,
    clicks: Option<MessageReader<PointerClick>>,
    hands: Hands<Grip>,
    surfaces: Query<&Face, With<Surface>>,
    scale: Option<Res<UiScale>>,
    zoom: Res<zoom::Zoom>,
    mut calls: ResMut<Calls>,
    mut placed: ResMut<Placed>,
) {
    let (Some(mut drags), Some(mut ends)) = (drags, ends) else {
        return;
    };
    let placed = placed.bypass_change_detection();
    let face = surfaces.iter().next().copied();
    for drag in drags.read().filter(|d| d.button == PointerButton::Primary) {
        let Some(face) = face.filter(|face| *face != Face::Full) else {
            continue;
        };
        let (grip, from) = match placed.pull {
            Some(pull) => pull,
            None => match hands.on(drag.entity) {
                Some(grip) => *placed.pull.insert((grip, placed.drawn)),
                None => continue,
            },
        };
        let by = drag.distance / scale.as_deref().map_or(1., |scale| scale.0);
        let glass = placed.glass;
        let to = match grip {
            Grip::Body => carried(from, by, glass),
            Grip::Pull(side) => pulled(from, side, by, LEAST * zoom.0, glass),
        };
        if face == Face::Window {
            placed.spot().window = Some(to);
        } else {
            placed.spot().small = Some(Vec2::new(to.center().x, to.min.y));
        }
    }
    if ends.read().any(|e| e.button == PointerButton::Primary) {
        placed.pull = None;
    }
    let twice = clicks.into_iter().any(|mut clicks| {
        clicks
            .read()
            .filter(|c| c.count == 2 && c.button == PointerButton::Primary)
            .any(|c| hands.on(c.entity) == Some(Grip::Body))
    });
    if twice {
        match face {
            Some(Face::Window) => calls.size = Size::Full,
            Some(Face::Full) => calls.size = Size::Window,
            Some(Face::Bar) if calls.call.as_ref().is_some_and(draw::pictured) => {
                calls.size = Size::Window;
            }
            _ => {}
        }
        placed.sheet = None;
    }
}

/// Tells the pointer what is in the hand (`crate::cursor`).
pub(super) fn show_the_hold(
    placed: Res<Placed>,
    mut bodies: Query<(&Grip, &mut Grabbable)>,
    mut edges: Query<(&Grip, &mut Pullable)>,
) {
    let taken = placed.pull.map(|(grip, _)| grip);
    for (grip, mut body) in &mut bodies {
        body.set_if_neq(Grabbable {
            held: taken == Some(*grip),
        });
    }
    for (grip, mut edge) in &mut edges {
        let now = Pullable {
            held: taken == Some(*grip),
            ..*edge
        };
        edge.set_if_neq(now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GLASS: Vec2 = Vec2::new(1280., 720.);

    fn window() -> Rect {
        Rect::new(400., 100., 880., 370.)
    }

    fn side(x: i8, y: i8) -> Side {
        Side { x, y }
    }

    #[test]
    fn a_call_is_always_whole_on_the_glass() {
        for by in [
            Vec2::splat(-9000.),
            Vec2::splat(9000.),
            Vec2::new(-9000., 9000.),
        ] {
            let to = carried(window(), by, GLASS);
            assert_eq!(to.size(), window().size());
            assert!(
                to.min.cmpge(Vec2::ZERO).all() && to.max.cmple(GLASS).all(),
                "{to:?}"
            );
        }
        // A window from a large screen on a small one, and one that is larger
        // than the glass.
        let small = Vec2::new(300., 170.);
        assert_eq!(
            within(window(), LEAST, small),
            Rect::from_corners(Vec2::ZERO, small)
        );
        // No larger than it was and no smaller than it may be.
        let tiny = Rect::new(20., 20., 30., 30.);
        assert_eq!(within(tiny, LEAST, GLASS).size(), LEAST);
    }

    #[test]
    fn near_an_edge_it_is_drawn_to_the_margin() {
        let to = carried(window(), Vec2::new(-394., 0.), GLASS);
        assert!((to.min.x - MARGIN).abs() < 0.01 && (to.min.y - 100.).abs() < 0.01);
        let to = carried(window(), Vec2::new(395., 345.), GLASS);
        assert!(
            (GLASS - to.max - MARGIN).abs().max_element() < 0.01,
            "{to:?}"
        );
    }

    #[test]
    fn every_edge_and_corner_pulls_its_own_sides_alone() {
        for x in -1..=1_i8 {
            for y in -1..=1_i8 {
                let by = Vec2::new(20., 30.);
                let to = pulled(window(), side(x, y), by, LEAST, GLASS);
                let was = window();
                assert_eq!((to.min.x - was.min.x).abs() > 0.1, x == -1);
                assert_eq!((to.max.x - was.max.x).abs() > 0.1, x == 1);
                assert_eq!((to.min.y - was.min.y).abs() > 0.1, y == 1);
                assert_eq!((to.max.y - was.max.y).abs() > 0.1, y == -1);
            }
        }
    }

    #[test]
    fn pulling_ends_at_the_least_size_and_at_the_edge_of_the_glass() {
        for (x, y) in [(1, 1), (-1, 1), (1, -1), (-1, -1)] {
            let (sx, sy) = (f32::from(x), -f32::from(y));
            let out = pulled(
                window(),
                side(x, y),
                Vec2::new(sx, sy) * 9000.,
                LEAST,
                GLASS,
            );
            assert!(
                out.min.cmpge(Vec2::ZERO).all() && out.max.cmple(GLASS).all(),
                "{out:?}"
            );
            let small = pulled(
                window(),
                side(x, y),
                Vec2::new(-sx, -sy) * 9000.,
                LEAST,
                GLASS,
            );
            assert!(
                (small.size() - LEAST).abs().max_element() < 0.01,
                "{small:?}"
            );
            // The corner across does not move.
            let across = |r: Rect| {
                Vec2::new(
                    if x == 1 { r.min.x } else { r.max.x },
                    if y == 1 { r.max.y } else { r.min.y },
                )
            };
            assert_eq!(across(small), across(window()));
            assert_eq!(across(out), across(window()));
        }
    }
}
