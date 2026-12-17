//! A unit of foliage is a small branching spray. Painting the fine forks
//! into the mask preserves their shadows without spawning a mesh per leaf.

use super::{Brush, CELL, WIDTH, vec2};

impl Brush<'_> {
    pub(super) fn branch(&mut self, pairs: usize, breadth: f32, lean: f32) {
        let trunk = |t: f32| vec2(64. + lean * 4. * t * (1. - t), 111. * t);
        for i in 0..pairs {
            let t = i as f32 / pairs as f32;
            self.stroke(trunk(t), trunk(t + 1. / pairs as f32), t - 2.8, 0., 154.);
            for sign in [-1., 1.] {
                let p = trunk(t + self.seed.range(0., 0.49) / pairs as f32);
                let reach = self.seed.range(35., 48.) * (1. - 0.37 * t * t);
                let arm = vec2(sign * reach, self.seed.range(17., 30.) * (1. - 0.31 * t));
                let side = arm.perp().normalize() * sign;
                self.stroke(p, p + arm, -1.7, 0., 171.);
                for j in 0..6 {
                    let u = (j as f32 + 1.) * 0.145;
                    let a = p + arm * u;
                    let opening = if j % 2 == 0 { 1. } else { -1. };
                    let blade = arm * self.seed.range(0.17, 0.39)
                        + side * opening * self.seed.range(10., 19.);
                    let width = breadth * self.seed.range(0.77, 1.06);
                    let light = self.seed.range(115., 259.) + 17. * u;
                    self.stroke(a, a + blade, width, opening * 1.9, light);
                }
                self.stroke(
                    p + 0.8 * arm,
                    p + 1.35 * arm,
                    breadth * 0.9,
                    -sign * 2.1,
                    252.,
                );
            }
        }
        self.stroke(trunk(0.89), vec2(62. + lean, 126.), breadth, 3., 250.);
    }

    pub(super) fn spruce(&mut self, pairs: usize, breadth: f32) {
        let trunk = |t: f32| vec2(64. + 2.6 * (t * 6.).sin(), 121. * t);
        for i in 0..pairs {
            let t = i as f32 / pairs as f32;
            self.stroke(trunk(t), trunk(t + 1. / pairs as f32), -2.35 + t, 0., 142.);
            for sign in [-1., 1.] {
                let p = trunk(t + self.seed.range(0., 0.41) / pairs as f32);
                let reach = self.seed.range(37., 51.) * (1. - 0.78 * t * t);
                let arm = vec2(sign * reach, self.seed.range(15., 32.) * (1. - 0.71 * t));
                self.stroke(p, p + arm * 1.12, -2.26, 0., 182.);
                let side = sign * arm.perp().normalize();
                for j in 0..11 {
                    let u = (j as f32 + 1.) * 0.084;
                    let a = p + arm * u;
                    let opening = if j % 2 == 0 { 1. } else { -1. };
                    let tip = a
                        + arm * self.seed.range(0.18, 0.38)
                        + side * opening * self.seed.range(5., 13.);
                    let light = self.seed.range(112., 254.) + u * 25.;
                    self.stroke(a, tip, breadth, sign, light);
                }
            }
        }
    }

    /// The pendulous flower clusters narrow towards their lowest buds.
    pub(super) fn raceme(&mut self) {
        self.stroke(vec2(64., 0.), vec2(64., 123.), -2.7, 3., 137.);
        for i in 0..10 {
            let level = i as f32 * 0.1;
            let root = vec2(64. - level * (1. - level) * 12., 3. + level * 108.);
            for side in [-1., 1.] {
                let width = self.seed.range(33., 54.) * (1. - 0.84 * level);
                let span = vec2(side * width, self.seed.range(5., 18.) - level * 6.);
                self.stroke(root, root + span, -1.97, 0., 169.);
                for j in 0..4 {
                    let a = root + span * ((j as f32 + 1.) * 0.243);
                    let tip = a + vec2(side * self.seed.range(2., 9.), self.seed.range(8., 21.));
                    let light = self.seed.range(173., 239.) + 22. * level;
                    self.stroke(a, tip, 7.3 - level * 3.7, 1.25, light);
                }
            }
        }
    }

    /// Long grain, broken fissures and a pair of knots. The pigment on
    /// the mesh supplies the warm and mossy tones around each trunk.
    pub(super) fn bark(&mut self) {
        for row in 0..CELL {
            let y = row as f32;
            let wave = 2.1 * (y * 0.076).sin() + 1.4 * (y * 0.17).cos();
            for col in 0..CELL {
                let x = col as f32;
                let knot = ((x - 37.).abs() + (y - 61.).abs() * 0.56)
                    .min((x - 95.).abs() + (y - 105.).abs() * 0.48);
                let u = x + wave + (x * 0.11 + y * 0.14).cos() * 1.8;
                let ridge = (0.53 * u + 2.1 * (0.31 * u).sin()).cos();
                let crack = ((u * 1.39 + 0.05 * y).sin() - 0.67).max(0.);
                let whorl = (1. - knot * 0.051).max(0.) * (knot * 1.3).cos();
                let grain = self.seed.range(-11., 11.);
                let tone = 212. + 29. * ridge - 179. * crack + 41. * whorl + grain;
                let i = self.origin + 4 * (row * WIDTH + col);
                self.pixels[i..i + 4].copy_from_slice(&[
                    tone as u8,
                    (tone * 0.98) as u8,
                    (tone * 0.94) as u8,
                    255,
                ]);
            }
        }
    }
}
