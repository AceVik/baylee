//! Where a scene stands on the screen: its corners, the camera of the duel's
//! table, and how many pixels it covers.

use crate::scenes::{Scene, Shape};

/// A vertex, already projected: everything a fragment of ours asks for.
#[derive(Clone, Copy, Debug, Default)]
pub struct Corner {
    /// Where it is on the screen.
    pub clip: [f32; 4],
    /// Where it is in the world.
    pub world: [f32; 4],
    /// Outwards; a die's in its own space.
    pub normal: [f32; 3],
    /// Where it is in its picture.
    pub uv: [f32; 2],
    /// A die's: its place in the die's own space.
    pub place: [f32; 3],
    /// A die's: the distance to the nearest edge and the mark's cell.
    pub rim_cell: [f32; 2],
    /// A die's: the camera in its own space.
    pub eye: [f32; 3],
    /// A die's: its own X and Y in the world.
    pub turn: [[f32; 3]; 2],
}

pub const FLOATS: u64 = 27;

impl Corner {
    /// Its numbers, as a vertex buffer has them.
    pub fn push(&self, out: &mut Vec<u8>) {
        let all = self
            .clip
            .iter()
            .chain(&self.world)
            .chain(&self.normal)
            .chain(&self.uv)
            .chain(&self.place)
            .chain(&self.rim_cell)
            .chain(&self.eye)
            .chain(self.turn.as_flattened());
        for value in all {
            out.extend_from_slice(&value.to_le_bytes());
        }
    }
}

mod math {
    //! The little of a camera the table needs.

    pub type V3 = [f32; 3];

    pub fn sub(a: V3, b: V3) -> V3 {
        [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
    }

    pub fn dot(a: V3, b: V3) -> f32 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }

    pub fn cross(a: V3, b: V3) -> V3 {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    }

    pub fn unit(a: V3) -> V3 {
        let length = dot(a, a).sqrt();
        a.map(|v| v / length)
    }
}

/// The duel's camera (`table::camera`): how far it leans, how wide it sees.
const LEAN: f32 = 0.62;
const FOV: f32 = 0.42;

/// A camera over a table `span` across, framed as a duel is.
pub struct Camera {
    pub eye: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    back: [f32; 3],
    aspect: f32,
}

impl Camera {
    pub fn over(span: [f32; 2], screen: [f32; 2]) -> Self {
        let aspect = screen[0] / screen[1];
        let tan = (FOV * 0.5).tan();
        // The slab's far edge a little under the window's top, its near edge
        // over the hand, and no side cut by more than its rail.
        let ground = |q: f32| {
            let c = 1.0 / (1.0 + LEAN * LEAN).sqrt();
            q * tan / (c * (1.0 - q * LEAN * tan))
        };
        let (top, bottom) = (0.93, -0.72);
        let deep = (span[1] - 1.1) / (ground(top) - ground(bottom));
        let wide = (span[0] - 1.1) * 0.5 / (tan * aspect);
        let distance = deep.max(wide);
        let along = (span[1] - 1.1) * 0.5 - distance * ground(top);
        let scale = distance / (1.0 + LEAN * LEAN).sqrt();
        // `to_world` is (x, height, -y).
        let look = [0.0, 0.0, -along];
        let eye = [0.0, scale, -along + scale * LEAN];
        let back = math::unit(math::sub(eye, look));
        let right = math::unit(math::cross([0.0, 0.0, -1.0], back).map(|v| -v));
        let right = if right[0] < 0.0 {
            right.map(|v| -v)
        } else {
            right
        };
        let up = math::cross(back, right);
        Self {
            eye,
            right,
            up,
            back,
            aspect,
        }
    }

    pub fn project(&self, world: [f32; 3]) -> [f32; 4] {
        let (near, far) = (0.1, 1000.0);
        let at = math::sub(world, self.eye);
        let (x, y, z) = (
            math::dot(at, self.right),
            math::dot(at, self.up),
            math::dot(at, self.back),
        );
        let f = 1.0 / (FOV * 0.5).tan();
        [
            x * f / self.aspect,
            y * f,
            (z * near + near * far) / (far - near),
            -z,
        ]
    }
}

/// The triangles of a scene, and the pixels they cover.
pub fn shape(scene: &Scene, size: [u32; 2]) -> (Vec<Corner>, f64) {
    let screen = size.map(|side| side as f32);
    let area = f64::from(size[0]) * f64::from(size[1]);
    let quad = |corners: [Corner; 4]| {
        let [a, b, c, d] = corners;
        vec![a, b, c, c, b, d]
    };
    match &scene.shape {
        Shape::Die(corners) => {
            let covered = corners
                .as_chunks::<3>()
                .0
                .iter()
                .map(|triangle| covered(&triangle.map(|c| c.clip), &[0, 1, 2], area))
                .sum();
            (corners.clone(), covered)
        }
        Shape::Panel => {
            let corner = |u: f32, v: f32| Corner {
                clip: [u * 2.0 - 1.0, 1.0 - v * 2.0, 0.5, 1.0],
                world: [u, 0.0, v, 1.0],
                normal: [0.0, 1.0, 0.0],
                uv: [u, v],
                ..Corner::default()
            };
            let corners = [
                corner(0.0, 0.0),
                corner(1.0, 0.0),
                corner(0.0, 1.0),
                corner(1.0, 1.0),
            ];
            (quad(corners), area)
        }
        Shape::Lying(middle, half) => {
            let camera = Camera::over([38.0, 24.0], screen);
            let corner = |u: f32, v: f32| {
                let x = middle[0] + (u * 2.0 - 1.0) * half[0];
                let y = middle[1] + (1.0 - v * 2.0) * half[1];
                let world = [x, 0.01, -y];
                Corner {
                    clip: camera.project(world),
                    world: [world[0], world[1], world[2], 1.0],
                    normal: [0.0, 1.0, 0.0],
                    uv: [u, v],
                    ..Corner::default()
                }
            };
            let corners = [
                corner(0.0, 0.0),
                corner(1.0, 0.0),
                corner(0.0, 1.0),
                corner(1.0, 1.0),
            ];
            let covered = covered(&corners.map(|c| c.clip), &[0, 1, 3, 2], area);
            (quad(corners), covered)
        }
        Shape::Slab(span) => {
            let camera = Camera::over(*span, screen);
            let half = span.map(|side| side * 0.5);
            let corner = span[1] * 0.065;
            let mut rim = Vec::new();
            for (number, (sx, sy)) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
                .into_iter()
                .enumerate()
            {
                for part in 0..=8u8 {
                    let turn =
                        (number as f32 + f32::from(part) / 8.0) * std::f32::consts::FRAC_PI_2;
                    rim.push([
                        sx * (half[0] - corner) + corner * turn.cos(),
                        sy * (half[1] - corner) + corner * turn.sin(),
                    ]);
                }
            }
            let at = |p: [f32; 2]| {
                let world = [p[0], 0.0, -p[1]];
                Corner {
                    clip: camera.project(world),
                    world: [world[0], world[1], world[2], 1.0],
                    normal: [0.0, 1.0, 0.0],
                    uv: [p[0] / span[0] + 0.5, 0.5 - p[1] / span[1]],
                    ..Corner::default()
                }
            };
            let ring: Vec<Corner> = rim.iter().map(|p| at(*p)).collect();
            let clips: Vec<[f32; 4]> = ring.iter().map(|c| c.clip).collect();
            let order: Vec<usize> = (0..clips.len()).collect();
            let covered = covered(&clips, &order, area);
            let mut corners = Vec::new();
            for number in 0..ring.len() {
                corners.push(at([0.0, 0.0]));
                corners.push(ring[number]);
                corners.push(ring[(number + 1) % ring.len()]);
            }
            (corners, covered)
        }
    }
}

/// The share of the screen a projected outline covers, in pixels: its
/// polygon, cut off at the screen's edges.
fn covered(clips: &[[f32; 4]], order: &[usize], area: f64) -> f64 {
    let mut outline: Vec<[f64; 2]> = order
        .iter()
        .map(|at| {
            let clip = clips[*at];
            [f64::from(clip[0] / clip[3]), f64::from(clip[1] / clip[3])]
        })
        .collect();
    for (axis, sign) in [(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0)] {
        let mut kept = Vec::new();
        for number in 0..outline.len() {
            let (a, b) = (outline[number], outline[(number + 1) % outline.len()]);
            let (in_a, in_b) = (a[axis] * sign <= 1.0, b[axis] * sign <= 1.0);
            if in_a {
                kept.push(a);
            }
            if in_a != in_b {
                let t = (sign - a[axis]) / (b[axis] - a[axis]);
                kept.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
            }
        }
        outline = kept;
    }
    let twice: f64 = (0..outline.len())
        .map(|number| {
            let (a, b) = (outline[number], outline[(number + 1) % outline.len()]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum();
    twice.abs() * 0.5 / 4.0 * area
}
