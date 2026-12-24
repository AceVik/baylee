//! Where an arrow key leads among things that lie anywhere on a page.

use crate::lobby::home::Area;

/// An arrow key.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Heading {
    /// Towards the bookmarks.
    Up,
    /// Towards the foot.
    Down,
    /// Towards the left page.
    Left,
    /// Towards the right page.
    Right,
}

/// The nearest thing from `from` in one direction: the one straight ahead
/// before one aside, however much closer that lies.
#[must_use]
pub fn reach(spots: &[Area], from: usize, heading: Heading) -> Option<usize> {
    let start = spots.get(from)?;
    // Turned so that every heading reads as "down": ahead, then across.
    let turned = |a: &Area| match heading {
        Heading::Down => (a.y0, a.y1, a.x0, a.x1),
        Heading::Up => (-a.y1, -a.y0, a.x0, a.x1),
        Heading::Right => (a.x0, a.x1, a.y0, a.y1),
        Heading::Left => (-a.x1, -a.x0, a.y0, a.y1),
    };
    let (near, far, low, high) = turned(start);
    let middle = f32::midpoint(near, far);
    spots
        .iter()
        .enumerate()
        .filter(|(at, _)| *at != from)
        .filter_map(|(at, spot)| {
            let (n, f, l, h) = turned(spot);
            if n < middle || f <= far {
                return None;
            }
            let ahead = (n - far).max(0.0);
            // Aside: nothing where the two overlap, else the gap, dear.
            let aside = (l - high).max(low - h).max(0.0);
            let skew = (f32::midpoint(l, h) - f32::midpoint(low, high)).abs();
            Some((at, ahead + aside * 3.0 + skew * 0.05))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(at, _)| at)
}
