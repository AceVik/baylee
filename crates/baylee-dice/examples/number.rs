//! Finds a numbering for a die: opposite faces add up to one more than the
//! sides, and the numbers round every corner add up to as nearly the same as
//! can be. Prints it in the order of `Solid::faces`, for `marks.rs`.
//!
//! `cargo run --release -p baylee-dice --example number`

// Faces and draws, counted.
#![allow(clippy::cast_precision_loss)]

use baylee_dice::{Shape, Solid};

/// `SplitMix64`: a search wants many numbers and no secret.
struct Draws(u64);

impl Draws {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, limit: usize) -> usize {
        (self.next() % limit as u64) as usize
    }
}

fn main() {
    for shape in [Shape::D8, Shape::D10, Shape::D12, Shape::D20] {
        let solid = Solid::new(shape);
        let sides = solid.faces.len();
        let opposite: Vec<usize> = solid
            .faces
            .iter()
            .map(|face| {
                (0..sides)
                    .find(|&other| solid.faces[other].normal.dot(face.normal) < -0.999)
                    .expect("a face across")
            })
            .collect();
        let round: Vec<Vec<usize>> = (0..solid.corners.len() as u8)
            .map(|corner| {
                (0..sides)
                    .filter(|&face| solid.faces[face].corners.contains(&corner))
                    .collect()
            })
            .collect();
        let pairs: Vec<usize> = (0..sides).filter(|&face| face < opposite[face]).collect();
        // How far the corners are apart, and how alike neighbours are.
        let price = |number: &[u8]| {
            let corners: f64 = round
                .iter()
                .map(|faces| {
                    let sum: f64 = faces.iter().map(|&f| f64::from(number[f])).sum();
                    let fair = faces.len() as f64 * (sides as f64 + 1.0) / 2.0;
                    (sum - fair).powi(2)
                })
                .sum();
            let close: f64 = solid
                .edges
                .iter()
                .map(|edge| {
                    let [a, b] = edge.faces.map(|face| f64::from(number[usize::from(face)]));
                    1.0 / (a - b).abs()
                })
                .sum();
            corners + close * 0.5
        };
        let mut draws = Draws(sides as u64);
        let mut best: (f64, Vec<u8>) = (f64::INFINITY, Vec::new());
        for _ in 0..60 {
            // Which pair of numbers lies on which pair of faces, and which
            // of the two is on the first.
            let mut number = vec![0_u8; sides];
            for (k, &face) in pairs.iter().enumerate() {
                number[face] = k as u8 + 1;
                number[opposite[face]] = (sides - k) as u8;
            }
            let mut now = price(&number);
            for step in 0..60_000 {
                let mut next = number.clone();
                let a = pairs[draws.below(pairs.len())];
                let b = pairs[draws.below(pairs.len())];
                if a == b {
                    next.swap(a, opposite[a]);
                } else {
                    next.swap(a, b);
                    next.swap(opposite[a], opposite[b]);
                }
                let then = price(&next);
                let heat = 12.0 * (1.0 - f64::from(step) / 60_000.0).powi(2) + 1e-3;
                let luck = (draws.next() >> 11) as f64 / (1_u64 << 53) as f64;
                if then < now || luck < ((now - then) / heat).exp() {
                    (number, now) = (next, then);
                }
                if now < best.0 {
                    best = (now, number.clone());
                }
            }
        }
        let sums: Vec<u32> = round
            .iter()
            .map(|faces| faces.iter().map(|&f| u32::from(best.1[f])).sum())
            .collect();
        println!("{shape:?} {:.3} {:?}\n  corners {sums:?}", best.0, best.1);
    }
}
