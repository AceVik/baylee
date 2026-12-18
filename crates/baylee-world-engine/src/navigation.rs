//! Visibility graph over fixed scenery. Compile the expensive static edges
//! once. A click adds two temporary vertices without changing the map.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

use baylee_world_protocol::Point;

use crate::ZoneSpec;

#[derive(Default)]
pub(crate) struct Navigation {
    nodes: Vec<Point>,
    edges: Vec<Vec<(usize, u32)>>,
}

// Millimetres distinguish similarly shaped detours without floating point.
pub(crate) fn cost(a: Point, b: Point) -> u32 {
    (a.distance_squared(b) * 10_000).isqrt() as u32
}

impl Navigation {
    pub(crate) fn new(zone: &ZoneSpec) -> Self {
        let mut nodes = Vec::new();
        for obstacle in &zone.obstacles {
            crate::geometry::corners(*obstacle, &mut nodes);
        }
        nodes.retain(|p| zone.walkable(*p));
        nodes.sort_unstable_by_key(|p| (p.x, p.z));
        nodes.dedup();
        let mut edges = vec![Vec::new(); nodes.len()];
        for (i, &a) in nodes.iter().enumerate() {
            for (j, &b) in nodes[..i].iter().enumerate() {
                if zone.visible(a, b) {
                    let length = cost(a, b);
                    edges[i].push((j, length));
                    edges[j].push((i, length));
                }
            }
        }
        Self { nodes, edges }
    }

    /// Dijkstra with stable node-order tie-breaking. The start and goal
    /// are never read from a previous player's search.
    pub(crate) fn route(&self, zone: &ZoneSpec, from: Point, to: Point) -> Option<VecDeque<Point>> {
        if !zone.walkable(from) || !zone.walkable(to) {
            return None;
        }
        if zone.visible(from, to) {
            return Some(VecDeque::from([to]));
        }
        let mut pending = BinaryHeap::new();
        let mut distance = vec![u32::MAX; self.nodes.len()];
        let mut previous = vec![None; self.nodes.len()];
        for (i, &at) in self.nodes.iter().enumerate() {
            if zone.visible(from, at) {
                distance[i] = cost(from, at);
                pending.push(Reverse((distance[i], i)));
            }
        }
        let mut best = u32::MAX;
        let mut via = None;
        while let Some(Reverse((length, i))) = pending.pop() {
            if length >= best {
                break;
            }
            if length > distance[i] {
                continue;
            }
            let at = self.nodes[i];
            let total = length + cost(at, to);
            if total < best && zone.visible(at, to) {
                best = total;
                via = Some(i);
            }
            for &(j, edge) in &self.edges[i] {
                let next = length + edge;
                if next < distance[j] {
                    distance[j] = next;
                    previous[j] = Some(i);
                    pending.push(Reverse((next, j)));
                }
            }
        }
        let mut last = via?;
        let mut path = VecDeque::from([to]);
        loop {
            path.push_front(self.nodes[last]);
            match previous[last] {
                Some(i) => last = i,
                None => return Some(path),
            }
        }
    }
}
