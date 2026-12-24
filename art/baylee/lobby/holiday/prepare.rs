//! Offline cutter for the holiday pictures of the lobby. Never linked into the
//! game. Needs FFmpeg and cwebp on the path.
//!
//!   rustc --edition 2024 -O prepare.rs -o /tmp/prepare-holiday && /tmp/prepare-holiday
//!
//! Run in this directory; reads `source/`, writes the client's
//! `assets/scenes/lobby/holiday/`.
use std::io::Write;
use std::process::{Command, Stdio};

const OUT: &str = "../../../../crates/baylee-client/assets/scenes/lobby/holiday";

/// A picture as rows of red, green, blue and alpha.
struct Picture {
    size: (usize, usize),
    rgba: Vec<u8>,
}

fn read(path: &str, size: (usize, usize)) -> Picture {
    let scale = format!("scale={}:{}:flags=area,format=rgba", size.0, size.1);
    let done = Command::new("ffmpeg")
        .args(["-nostdin", "-loglevel", "error", "-i", path, "-vf", &scale])
        .args(["-f", "rawvideo", "-"])
        .output()
        .expect("ffmpeg runs");
    assert!(done.status.success(), "{path}");
    assert_eq!(done.stdout.len(), size.0 * size.1 * 4, "{path}");
    Picture {
        size,
        rgba: done.stdout,
    }
}

fn write(picture: &Picture, pixels: &str, path: &str) {
    let size = format!("{}x{}", picture.size.0, picture.size.1);
    let mut run = Command::new("ffmpeg")
        .args(["-loglevel", "error", "-y", "-f", "rawvideo", "-pix_fmt"])
        .args(["rgba", "-s", &size, "-i", "-", "-pix_fmt", pixels])
        .args(["-compression_level", "9", path])
        .stdin(Stdio::piped())
        .spawn()
        .expect("ffmpeg runs");
    let mut to = run.stdin.take().expect("a pipe");
    to.write_all(&picture.rgba).expect("written");
    drop(to);
    assert!(run.wait().expect("done").success(), "{path}");
}

/// Whatever is not whole takes its colour from the nearest that is: the
/// painting was cut off a red ground, and its rim still has some of it.
fn bleed(picture: &mut Picture) {
    let (w, h) = picture.size;
    let mut known: Vec<bool> = picture.rgba.chunks(4).map(|p| p[3] >= 236).collect();
    for _ in 0..24 {
        let mut next = known.clone();
        for y in 0..h {
            for x in 0..w {
                let at = y * w + x;
                if known[at] {
                    continue;
                }
                let (mut sum, mut n) = ([0u32; 3], 0u32);
                for (dx, dy) in [
                    (-1, 0),
                    (1, 0),
                    (0, -1),
                    (0, 1),
                    (-1, -1),
                    (1, 1),
                    (-1, 1),
                    (1, -1),
                ] {
                    let (nx, ny) = (x as i64 + dx, y as i64 + dy);
                    if nx < 0 || ny < 0 || nx >= w as i64 || ny >= h as i64 {
                        continue;
                    }
                    let near = ny as usize * w + nx as usize;
                    if known[near] {
                        for (sum, c) in sum.iter_mut().zip(&picture.rgba[near * 4..]) {
                            *sum += u32::from(*c);
                        }
                        n += 1;
                    }
                }
                if n > 0 {
                    for (c, sum) in sum.iter().enumerate() {
                        picture.rgba[at * 4 + c] = (sum / n) as u8;
                    }
                    next[at] = true;
                }
            }
        }
        known = next;
    }
    for (pixel, known) in picture.rgba.chunks_mut(4).zip(&known) {
        if !known {
            pixel[..3].fill(0);
        }
    }
}

/// A flame before the room and not before needles was cut out with the glow
/// painted round it, which ends there in a hard edge. The glow goes, and the
/// client's own takes its place.
fn bare_flames(picture: &mut Picture, lights: &[Light]) {
    let (w, h) = picture.size;
    for flame in lights.iter().filter(|light| light.kind == "candle") {
        let (cx, cy) = (flame.at.0.round() as i32, flame.at.1.round() as i32);
        let near = |reach: i32, foot: i32| {
            (cy - 22..=cy + foot).flat_map(move |y| (cx - reach..=cx + reach).map(move |x| (x, y)))
        };
        let index = |x: i32, y: i32| {
            (x >= 0 && y >= 0 && x < w as i32 && y < h as i32)
                .then(|| (y as usize * w + x as usize) * 4)
        };
        let open = near(12, 0)
            .filter(|&(x, y)| index(x, y).is_none_or(|i| picture.rgba[i + 3] < 128))
            .count();
        if open < 60 {
            continue;
        }
        let clear: Vec<(i32, i32)> = near(29, 20)
            .filter(|&(x, y)| index(x, y).is_none_or(|i| picture.rgba[i + 3] < 32))
            .collect();
        for (x, y) in near(18, 9) {
            let Some(i) = index(x, y) else { continue };
            let [r, g, _, _] = [0, 1, 2, 3].map(|c| f32::from(picture.rgba[i + c]));
            // What is green or dark is a branch, not glow, and so is what lies
            // deep in the tree.
            let open = |&(ox, oy): &(i32, i32)| (ox - x).pow(2) + (oy - y).pow(2) < 121;
            if r < 120.0 || r < 1.08 * g && r < 215.0 || !clear.iter().any(open) {
                continue;
            }
            let (dx, dy) = ((x - cx) as f32 / 3.6, (y - cy) as f32 / 9.5);
            let much = ((dx.hypot(dy) - 0.85) / 1.0).clamp(0.0, 1.0);
            let alpha = f32::from(picture.rgba[i + 3]) * (1.0 - much * much * (3.0 - 2.0 * much));
            picture.rgba[i + 3] = alpha.round() as u8;
        }
    }
}

/// Cuts snow painted before black off its ground. What the black reaches is a
/// powdery rim, half there, or a dry stalk; all else is snow and whole.
fn thaw(picture: &mut Picture) {
    let (w, h) = picture.size;
    let value = |pixel: &[u8]| f32::from(pixel[0].max(pixel[1]).max(pixel[2])) / 255.0;
    let mut open = vec![false; w * h];
    let mut next: Vec<usize> = (0..w).collect();
    while let Some(i) = next.pop() {
        if open[i] || value(&picture.rgba[i * 4..]) > 0.80 {
            continue;
        }
        open[i] = true;
        let (x, y) = (i % w, i / w);
        next.extend((x > 0).then(|| i - 1));
        next.extend((x + 1 < w).then(|| i + 1));
        next.extend((y > 0).then(|| i - w));
        next.extend((y + 1 < h).then(|| i + w));
    }
    for (pixel, open) in picture.rgba.chunks_mut(4).zip(open) {
        if !open {
            pixel[3] = 255;
            continue;
        }
        let v = value(pixel);
        // A stalk is brown and covers before it is bright.
        let whole = if f32::from(pixel[0]) > 1.12 * f32::from(pixel[2]) {
            0.34
        } else {
            0.86
        };
        let there = ((v - 0.05) / (whole - 0.05)).clamp(0.0, 1.0);
        let clean = 1.0 / (v / whole).clamp(0.05, 1.0);
        for c in &mut pixel[..3] {
            *c = (f32::from(*c) * clean).min(255.0) as u8;
        }
        pixel[3] = (there * 255.0).round() as u8;
    }
}

/// The snow that lies at the sign-in: the bank along the lower edge, and
/// under it the cap a panel has, whose foot is the picture's last row.
fn snow() -> Picture {
    let mut bank = read("source/snow-bank.png", (2048, 349));
    let mut cap = read("source/snow-cap.png", (2048, 128));
    for picture in [&mut bank, &mut cap] {
        thaw(picture);
        // Off a black ground its rim is dark, and it takes its colour from
        // the snow beside it. What lies further off is dust.
        bleed(picture);
        for pixel in picture.rgba.chunks_mut(4) {
            if pixel[..3] == [0; 3] {
                pixel[3] = 0;
            }
        }
    }
    // The cap ends where its straight underside does.
    let rows = CAP.1 - CAP.0;
    let mut rgba = vec![0; 2048 * SNOW * 4];
    rgba[..349 * 2048 * 4].copy_from_slice(&bank.rgba);
    rgba[CAP.0 * 2048 * 4..].copy_from_slice(&cap.rgba[..rows * 2048 * 4]);
    Picture {
        size: (2048, SNOW),
        rgba,
    }
}

/// How high that picture is, and the rows the cap has in it (`snow.wesl`
/// reads both parts by the same numbers).
const SNOW: usize = 480;
const CAP: (usize, usize) = (366, 480);

/// One light of a tree's table: what it is, its middle and its radius in
/// pixels of the picture.
struct Light {
    kind: String,
    at: (f32, f32),
    r: f32,
}

/// Reads `<name>.json`, which holds nothing but numbers and names.
fn table(name: &str, size: (usize, usize)) -> Vec<Light> {
    let text = std::fs::read_to_string(format!("{name}.json")).expect("the table");
    let field = |row: &str, name: &str| {
        let from = row.find(&format!("\"{name}\"")).expect("the field") + name.len() + 3;
        let value = row[from..].split([',', '\n', '}']).next().expect("a value");
        value.trim().trim_matches('"').to_string()
    };
    let number = |row: &str, name: &str| field(row, name).parse::<f32>().expect("a number") / 100.0;
    let rows = text.split("\"lights\"").nth(1).expect("the lights");
    rows.split('{')
        .skip(1)
        .map(|row| Light {
            kind: field(row, "kind"),
            at: (
                number(row, "x") * size.0 as f32,
                number(row, "y") * size.1 as f32,
            ),
            r: number(row, "r") * size.0 as f32,
        })
        .collect()
}

/// What of the painting takes the light, and how strongly.
#[derive(Clone, Copy, PartialEq)]
enum Thing {
    Needles,
    Ribbon,
    Star,
    Ball,
    Brass,
    Orange,
    Straw,
}

impl Thing {
    /// How strongly a highlight wanders over it.
    fn gloss(self) -> f32 {
        match self {
            Self::Needles => 0.0,
            Self::Ribbon | Self::Star => 1.0,
            Self::Ball => 0.7,
            Self::Brass => 0.9,
            Self::Orange => 0.6,
            Self::Straw => 0.45,
        }
    }

    /// How bright its glints are, and how far apart at least.
    fn glints(self) -> (f32, f32) {
        match self {
            Self::Needles => (0.0, 0.0),
            Self::Ribbon => (0.85, 17.0),
            Self::Star => (1.0, 13.0),
            Self::Ball => (1.0, 16.0),
            Self::Brass => (0.8, 12.0),
            Self::Orange => (0.6, 15.0),
            Self::Straw => (0.55, 17.0),
        }
    }
}

/// What of a tree shines by itself and what glitters in that light, found in
/// its painting. Red is the halo of every painted fairy light, blue the small
/// star of every highlight on glass, ribbon, brass, straw and the star at the
/// top, green a number of its own for each of them, by which each has its own
/// time, and alpha how glossy the painting is here. `foot` is the row below
/// which presents lie.
fn glimmer(picture: &Picture, lights: &[Light], foot: usize, scale: f32) -> Picture {
    let (w, h) = picture.size;
    let at = |x: i32, y: i32| -> [f32; 4] {
        if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
            return [0.0; 4];
        }
        let from = (y as usize * w + x as usize) * 4;
        std::array::from_fn(|c| f32::from(picture.rgba[from + c]) / 255.0)
    };
    let bright = |x: i32, y: i32| {
        let [r, g, b, a] = at(x, y);
        (0.2126 * r + 0.7152 * g + 0.0722 * b) * a
    };
    let off = |x: i32, y: i32, light: &Light| {
        (
            (x as f32 - light.at.0) / scale,
            (y as f32 - light.at.1) / scale,
        )
    };
    let of = |kind: &'static str| lights.iter().filter(move |light| light.kind == kind);
    // How far down a candle is seen: a ball may hang before its wax.
    let seen_to = |light: &Light| {
        let before = of("ball").filter(|ball| {
            let (dx, dy) = off(ball.at.0 as i32, ball.at.1 as i32, light);
            dx.abs() < 13.0 && dy > 0.0 && dy < 46.0
        });
        before
            .map(|ball| (ball.at.1 - ball.r * 0.75 - light.at.1) / scale)
            .fold(f32::MAX, f32::min)
    };
    // A candle: its flame, its wax and the brass it stands in.
    let candle = |x: i32, y: i32| {
        of("candle").any(|light| {
            let (dx, dy) = off(x, y, light);
            dx.abs() < 13.0 && dy > -24.0 && dy < seen_to(light).min(46.0)
        })
    };
    let thing = |x: i32, y: i32| -> Thing {
        let [r, g, b, a] = at(x, y);
        if a < 0.9 || y as usize >= foot || candle(x, y) {
            return Thing::Needles;
        }
        if of("star").any(|light| off(x, y, light).0.hypot(off(x, y, light).1) < 64.0) {
            return if y as f32 > 122.0 * scale {
                Thing::Needles
            } else {
                Thing::Star
            };
        }
        let r_in = |light: &Light| (x as f32 - light.at.0).hypot(y as f32 - light.at.1) / light.r;
        if of("ball").any(|light| r_in(light) < 1.0) {
            return Thing::Ball;
        }
        let holder = of("candle").any(|light| {
            let (dx, dy) = off(x, y, light);
            dx.abs() < 21.0 && dy >= 40.0 && dy < seen_to(light).min(64.0)
        });
        if holder && r > 0.34 && r > 1.25 * g && g > 1.3 * b {
            return Thing::Brass;
        }
        if r > 0.40 && r > 2.1 * g {
            return Thing::Ribbon;
        }
        if r > 0.62 && g > 0.42 * r && g < 0.70 * r && b < 0.34 * r {
            return Thing::Orange;
        }
        if r > 0.50 && g > 0.58 * r && g < 0.82 * r && b > 0.30 * r && b < 0.66 * r {
            return Thing::Straw;
        }
        Thing::Needles
    };
    let things: Vec<Thing> = (0..w * h)
        .map(|i| thing((i % w) as i32, (i / w) as i32))
        .collect();
    let same = |x: i32, y: i32, reach: i32| {
        let what = things[y as usize * w + x as usize];
        let mut n = 0;
        for dy in -reach..=reach {
            for dx in -reach..=reach {
                let (x, y) = (x + dx, y + dy);
                if x >= 0 && y >= 0 && x < w as i32 && y < h as i32 {
                    n += i32::from(things[y as usize * w + x as usize] == what);
                }
            }
        }
        n as f32 / ((2 * reach + 1) * (2 * reach + 1)) as f32
    };
    let around = |x: i32, y: i32, reach: f32| {
        (0..16).map(move |i| {
            let turn = i as f32 / 16.0 * std::f32::consts::TAU;
            let (dy, dx) = turn.sin_cos();
            bright(
                x + (dx * reach).round() as i32,
                y + (dy * reach).round() as i32,
            )
        })
    };
    let top = |x: i32, y: i32, reach: i32| {
        let here = bright(x, y);
        (-reach..=reach).all(|dy| {
            (-reach..=reach).all(|dx| {
                let other = bright(x + dx, y + dy);
                other < here || other == here && (dy, dx) >= (0, 0)
            })
        })
    };
    // Every source with its place, whether it is a lamp, and its strength.
    let mut found: Vec<((i32, i32), bool, f32, f32)> = Vec::new();
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let ([r, _, b, a], here) = (at(x, y), bright(x, y));
            if a < 0.98 || candle(x, y) || here < 0.18 {
                continue;
            }
            let what = things[y as usize * w + x as usize];
            // A fairy light stands alone: it is dark all round it.
            if scale == 1.0
                && here > 0.54
                && b > 0.40 * r
                && (y as usize) < foot
                && !matches!(what, Thing::Ball | Thing::Star | Thing::Brass)
                && top(x, y, 4)
                && around(x, y, 5.0).fold(0.0, f32::max) < 0.74 * here
            {
                found.push(((x, y), true, 1.0, here + 2.0));
                continue;
            }
            let (strong, _) = what.glints();
            let edge = around(x, y, 6.0 * scale).sum::<f32>() / 16.0;
            let lone = matches!(what, Thing::Ribbon | Thing::Star | Thing::Ball);
            let needs = if lone { 0.03 } else { 0.09 };
            if strong > 0.0
                && top(x, y, (4.0 * scale) as i32)
                && here - edge > needs
                && same(x, y, 2) > if lone { 0.6 } else { 0.48 }
            {
                found.push(((x, y), false, strong, here - edge));
            }
        }
    }
    // The strongest first, and none too near another of its kind.
    found.sort_by(|a, b| b.3.total_cmp(&a.3));
    let mut kept: Vec<((i32, i32), bool, f32)> = Vec::new();
    for &((x, y), lamp, strong, _) in &found {
        let what = things[y as usize * w + x as usize];
        let least = if lamp { 7.0 } else { what.glints().1 * scale };
        let far = |to: &((i32, i32), bool, f32)| {
            let d = ((to.0.0 - x) as f32).hypot((to.0.1 - y) as f32);
            d >= if to.1 == lamp { least } else { 8.0 }
        };
        // Glass has two highlights at most, where the painter put them.
        let glass = what == Thing::Ball
            && kept
                .iter()
                .filter(|to| !to.1)
                .filter(|to| {
                    of("ball").any(|ball| {
                        let holds = |(x, y): (i32, i32)| {
                            (x as f32 - ball.at.0).hypot(y as f32 - ball.at.1) < ball.r
                        };
                        holds(to.0) && holds((x, y))
                    })
                })
                .count()
                >= 2;
        if kept.iter().all(far) && !glass {
            kept.push(((x, y), lamp, strong));
        }
    }
    let lamps = kept.iter().filter(|(_, lamp, _)| *lamp).count();
    println!("{lamps} fairy lights and {} highlights", kept.len() - lamps);
    let mut rgba = vec![0u8; w * h * 4];
    for (i, pixel) in rgba.chunks_mut(4).enumerate() {
        let (x, y) = ((i % w) as i32, (i / w) as i32);
        let nearest = kept
            .iter()
            .enumerate()
            .map(|(n, one)| (((one.0.0 - x) as f32).hypot((one.0.1 - y) as f32), n))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((d, n)) = nearest.filter(|(d, _)| *d < 16.0 * scale) {
            let (place, lamp, strong) = kept[n];
            let edge = (1.0 - d / (13.0 * scale)).clamp(0.0, 1.0);
            let (dx, dy) = (
                ((x - place.0) as f32 / scale).abs(),
                ((y - place.1) as f32 / scale).abs(),
            );
            let light = if lamp {
                (0.78 * (-d * d / 5.0).exp() + 0.30 / (1.0 + d * d / 9.0)) * edge * edge
            } else {
                let rays = (-dx / 2.6 - dy * dy / 0.55).exp() + (-dy / 2.6 - dx * dx / 0.55).exp();
                let core = (-(dx * dx + dy * dy) / 2.2).exp();
                (0.62 * core + 0.40 * rays) * edge * strong
            };
            pixel[if lamp { 0 } else { 2 }] = (light.min(1.0) * 255.0).round() as u8;
            // The step of the golden section keeps any two neighbours apart.
            pixel[1] = ((n as f32 * 0.618_034).fract() * 255.0).round() as u8;
        }
        // Softened by its neighbours, so that a highlight ends in no line.
        let mut gloss = 0.0;
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (x, y) = (
                    (x + dx).clamp(0, w as i32 - 1),
                    (y + dy).clamp(0, h as i32 - 1),
                );
                gloss += things[y as usize * w + x as usize].gloss() / 9.0;
            }
        }
        pixel[3] = (gloss * 255.0).round() as u8;
    }
    Picture { size: (w, h), rgba }
}

/// The people of the painting, white on black, out of the polygons no rectangle
/// of ours may meet: the fireworks burst behind them.
fn people(size: (usize, usize)) -> Picture {
    let svg = std::fs::read_to_string("../figure-mask.svg").expect("the mask");
    let polygons: Vec<Vec<(f32, f32)>> = svg
        .split("points=\"")
        .skip(1)
        .map(|rest| {
            let points = rest.split('"').next().expect("closed");
            let number = |text: &str| text.parse::<f32>().expect("a number") / 100.0;
            points
                .split_whitespace()
                .map(|point| point.split_once(',').expect("a pair"))
                .map(|(x, y)| (number(x), number(y)))
                .collect()
        })
        .collect();
    let within = |x: f32, y: f32| {
        polygons.iter().any(|polygon| {
            let mut inside = false;
            for (i, a) in polygon.iter().enumerate() {
                let b = polygon[(i + 1) % polygon.len()];
                if (a.1 > y) != (b.1 > y) && x < (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0 {
                    inside = !inside;
                }
            }
            inside
        })
    };
    let mut white: Vec<f32> = (0..size.0 * size.1)
        .map(|i| {
            let (x, y) = ((i % size.0) as f32 + 0.5, (i / size.0) as f32 + 0.5);
            f32::from(within(x / size.0 as f32, y / size.1 as f32))
        })
        .collect();
    // The dancers' shape holds their whole turn: its edge crosses bare wall,
    // where a burst must not end in a line.
    for _ in 0..3 {
        for (step, line) in [(1, size.0), (size.0, size.1)] {
            let from = white.clone();
            for (i, to) in white.iter_mut().enumerate() {
                let place = i / step % line;
                let near = place.saturating_sub(SOFT)..(place + SOFT + 1).min(line);
                let count = near.len() as f32;
                *to = near.map(|n| from[i - place * step + n * step]).sum::<f32>() / count;
            }
        }
    }
    let rgba = white
        .iter()
        .flat_map(|white| {
            let white = (white * 255.0).round() as u8;
            [white, white, white, 255]
        })
        .collect();
    Picture { size, rgba }
}

/// How far the people's edge is softened, in pixels of their mask.
const SOFT: usize = 4;

fn main() {
    std::fs::create_dir_all(OUT).expect("the client's folder");
    let work = std::env::temp_dir().join("prepare-holiday.png");
    let work = work.to_str().expect("utf-8");
    for (name, size) in [
        ("christmas", (663, 1381)),
        ("new-year", (663, 1381)),
        ("christmas-branches", (992, 897)),
        ("new-year-branches", (992, 897)),
        ("countdown", (720, 720)),
    ] {
        let mut picture = read(&format!("source/{name}.png"), size);
        bleed(&mut picture);
        if name == "christmas" {
            bare_flames(&mut picture, &table(name, size));
        }
        write(&picture, "rgba", work);
        let done = Command::new("cwebp")
            .args(["-quiet", "-q", "90", "-alpha_q", "100", "-m", "6", "-exact"])
            .args([work, "-o", &format!("{OUT}/{name}.webp")])
            .status()
            .expect("cwebp runs");
        assert!(done.success(), "{name}");
    }
    // What shines on the tree of December. Its numbers are no colours, so
    // nothing of them may be lost.
    for (name, size, foot, scale) in [
        ("christmas", (663, 1381), 1120, 1.0),
        ("christmas-branches", (992, 897), 897, 2.2),
    ] {
        let picture = read(&format!("source/{name}.png"), size);
        let shines = glimmer(&picture, &table(name, size), foot, scale);
        write(&shines, "rgba", work);
        let done = Command::new("cwebp")
            .args(["-quiet", "-lossless", "-z", "9", "-exact"])
            .args([work, "-o", &format!("{OUT}/{name}-glimmer.webp")])
            .status()
            .expect("cwebp runs");
        assert!(done.success(), "{name}");
    }
    // The glow is light and the shadow is cover: one small picture holds both,
    // the light in its colours and the cover in its alpha.
    let size = (330, 420);
    let mut around = read("source/glow.png", size);
    let shadow = read("source/shadow.png", size);
    for (pixel, shadow) in around.rgba.chunks_mut(4).zip(shadow.rgba.chunks(4)) {
        for c in 0..3 {
            pixel[c] = (u32::from(pixel[c]) * u32::from(pixel[3]) / 255) as u8;
        }
        pixel[3] = shadow[3];
    }
    write(&around, "rgba", &format!("{OUT}/around.png"));
    // The snow and the frost.
    write(&snow(), "rgba", work);
    let mut frost = read("source/frost.png", (1360, 768));
    // The dark between the needles is clear glass.
    for value in &mut frost.rgba {
        *value = ((f32::from(*value) - 16.0) / 239.0 * 255.0).clamp(0.0, 255.0) as u8;
    }
    let dim = std::env::temp_dir().join("prepare-frost.png");
    let dim = dim.to_str().expect("utf-8");
    write(&frost, "gray", dim);
    for (from, name) in [(work, "snow"), (dim, "frost")] {
        let done = Command::new("cwebp")
            .args(["-quiet", "-q", "86", "-alpha_q", "90", "-m", "6", "-exact"])
            .args([from, "-o", &format!("{OUT}/{name}.webp")])
            .status()
            .expect("cwebp runs");
        assert!(done.success(), "{name}");
    }
    write(&people((680, 384)), "gray", &format!("{OUT}/people.png"));
    for name in ["front-home", "front-close"] {
        let from = format!("source/{name}.png");
        let done = Command::new("ffmpeg")
            .args(["-nostdin", "-loglevel", "error", "-y", "-i", &from])
            .args(["-vf", "format=gray", "-compression_level", "9"])
            .arg(format!("{OUT}/{name}.png"))
            .status()
            .expect("ffmpeg runs");
        assert!(done.success(), "{name}");
    }
}
