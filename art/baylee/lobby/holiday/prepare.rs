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
        write(&picture, "rgba", work);
        let done = Command::new("cwebp")
            .args(["-quiet", "-q", "90", "-alpha_q", "100", "-m", "6", "-exact"])
            .args([work, "-o", &format!("{OUT}/{name}.webp")])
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
