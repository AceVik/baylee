//! Words that lie in an object's plane.
//!
//! A carrier is a box, turned and sheared about its middle. The interface
//! can turn and stretch a node and not shear it, but any such matrix is a
//! turn, a stretch and another turn: two nested nodes draw it exactly.

/// A carrier's turn and its two shears, in degrees, applied in the order
/// turn, shear along x, shear along y. Positive turns run clockwise.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Tilt {
    /// The turn.
    pub turn: f32,
    /// The shear along x.
    pub along_x: f32,
    /// The shear along y.
    pub along_y: f32,
}

impl Tilt {
    /// The matrix, by rows, in a picture whose y runs down.
    #[must_use]
    pub fn matrix(&self) -> [[f32; 2]; 2] {
        let (s, c) = self.turn.to_radians().sin_cos();
        let (kx, ky) = (
            self.along_x.to_radians().tan(),
            self.along_y.to_radians().tan(),
        );
        // turn · [1 kx; 0 1] · [1 0; ky 1]
        let sheared = [[1.0 + kx * ky, kx], [ky, 1.0]];
        times([[c, -s], [s, c]], sheared)
    }

    /// The same matrix as two nested nodes.
    #[must_use]
    pub fn plane(&self) -> Plane {
        Plane::of(self.matrix())
    }

    /// The four corners of a box of this size about `middle` once it is
    /// tilted, in order around it.
    #[must_use]
    pub fn corners(&self, middle: (f32, f32), size: (f32, f32)) -> [(f32, f32); 4] {
        let [[xx, xy], [yx, yy]] = self.matrix();
        [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].map(|(x, y)| {
            let (x, y) = (x * size.0, y * size.1);
            (middle.0 + xx * x + xy * y, middle.1 + yx * x + yy * y)
        })
    }
}

/// A tilt as two nested nodes: the outer one stretches and turns by `outer`,
/// the inner one turns by `inner` inside it. Turns in radians.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Plane {
    /// The outer node's turn.
    pub outer: f32,
    /// The outer node's stretch, applied before its turn.
    pub stretch: (f32, f32),
    /// The inner node's turn.
    pub inner: f32,
}

impl Plane {
    /// Any matrix as two nested nodes.
    #[must_use]
    pub fn of([[xx, xy], [yx, yy]]: [[f32; 2]; 2]) -> Self {
        // The part that turns and the part that mirrors, each as a vector.
        let turning = (f32::midpoint(xx, yy), f32::midpoint(yx, -xy));
        let mirroring = (f32::midpoint(xx, -yy), f32::midpoint(yx, xy));
        let (even, uneven) = (turning.0.hypot(turning.1), mirroring.0.hypot(mirroring.1));
        let against = turning.1.atan2(turning.0);
        if uneven < 1e-6 {
            return Self {
                outer: against,
                stretch: (even, even),
                inner: 0.0,
            };
        }
        let with = mirroring.1.atan2(mirroring.0);
        Self {
            outer: f32::midpoint(against, with),
            stretch: (even + uneven, even - uneven),
            inner: (against - with) * 0.5,
        }
    }

    /// The matrix the two nodes draw together.
    #[must_use]
    pub fn matrix(&self) -> [[f32; 2]; 2] {
        let turn = |a: f32| {
            let (s, c) = a.sin_cos();
            [[c, -s], [s, c]]
        };
        let stretch = [[self.stretch.0, 0.0], [0.0, self.stretch.1]];
        times(times(turn(self.outer), stretch), turn(self.inner))
    }
}

fn times(m: [[f32; 2]; 2], n: [[f32; 2]; 2]) -> [[f32; 2]; 2] {
    let at = |r: usize, c: usize| m[r][0] * n[0][c] + m[r][1] * n[1][c];
    [[at(0, 0), at(0, 1)], [at(1, 0), at(1, 1)]]
}

/// The type size words are set in: `start`, taken down in half pixels until
/// they fit, and never under `least`. The second value is whether they fit.
///
/// `extent` is how much room the words take per pixel of type size: across
/// the longest line, and down all of them.
#[must_use]
pub fn size_that_fits(start: f32, least: f32, extent: (f32, f32), room: (f32, f32)) -> (f32, bool) {
    let fits = |size: f32| extent.0 * size <= room.0 + 0.01 && extent.1 * size <= room.1 + 0.01;
    let mut size = start;
    while !fits(size) && size > least {
        size = (size - 0.5).max(least);
    }
    (size, fits(size))
}
