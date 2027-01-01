use super::{Bounds, Card, Layout};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// One step with arrows or a controller.
pub enum Direction {
    /// Above.
    Up,
    /// Below.
    Down,
    /// Previous stack.
    Left,
    /// Next stack.
    Right,
}

impl Layout {
    /// Walk the physical stacks, including continuations of a long column.
    #[must_use]
    pub fn neighbour(&self, from: Card, way: Direction) -> Option<Card> {
        let start = self.places.iter().find(|p| p.card == from)?.rect;
        self.places
            .iter()
            .filter_map(|p| {
                let dx = p.rect.x - start.x;
                let dy = p.rect.y - start.y;
                let score = match way {
                    Direction::Left if dx < -1. => (dx.abs(), dy.abs()),
                    Direction::Right if dx > 1. => (dx, dy.abs()),
                    Direction::Up if dy < -1. => (dx.abs(), dy.abs()),
                    Direction::Down if dy > 1. => (dx.abs(), dy),
                    _ => return None,
                };
                Some((score, p.card))
            })
            .min_by(|(a, _), (b, _)| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)))
            .map(|(_, card)| card)
    }
}

/// The selected rows and a separate keyboard cursor.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    /// Targets of a batch.
    pub cards: Vec<Card>,
    /// Picture the next navigation step starts from.
    pub cursor: Option<Card>,
    anchor: Option<Card>,
}

impl Selection {
    /// Replace, toggle or extend from the previous anchor.
    pub fn press(&mut self, order: &[Card], card: Card, toggle: bool, range: bool) {
        if range
            && let Some(a) = order.iter().position(|c| Some(*c) == self.anchor)
            && let Some(b) = order.iter().position(|c| *c == card)
        {
            self.cards = order[a.min(b)..=a.max(b)].to_vec();
        } else {
            if !toggle {
                self.cards.clear();
            }
            if self.cards.contains(&card) {
                self.cards.retain(|c| *c != card);
            } else {
                self.cards.push(card);
            }
            self.anchor = Some(card);
        }
        self.cursor = Some(card);
    }

    /// Select visible portions touched by a dragged rectangle.
    pub fn enclose(&mut self, layout: &Layout, a: [f32; 2], b: [f32; 2]) {
        self.cards = layout
            .places
            .iter()
            .filter_map(|p| {
                let hit = Bounds {
                    height: p.exposed,
                    ..p.rect
                };
                hit.intersects(a, b).then_some(p.card)
            })
            .collect();
        self.anchor = self.cards.first().copied();
        self.cursor = self.cards.last().copied();
    }

    /// Take the next hit, wrapping at the end.
    pub fn advance(&mut self, hits: &[Card]) -> Option<Card> {
        let i = hits
            .iter()
            .position(|c| Some(*c) == self.cursor)
            .map_or(0, |i| i + 1);
        let hit = hits.get(i).or_else(|| hits.first()).copied()?;
        self.press(hits, hit, false, false);
        Some(hit)
    }
}
