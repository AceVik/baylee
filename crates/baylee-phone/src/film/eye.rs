//! Where the own pictures come from.

use std::sync::Arc;
use std::time::{Duration, Instant};

pub use baylee_camera::{Refused, Turned, Wish};
pub use baylee_video::live::colours::{Colours, Matrix};
pub use baylee_video::live::send::{Lines, Seen};

/// One picture, for as long as somebody looks at it. What [`Seen::at`] says
/// does not count: `taken` does.
pub struct Shot<'a> {
    /// Its pixels.
    pub seen: Seen<'a>,
    /// When it was taken.
    pub taken: Instant,
    /// How it has to be turned.
    pub turned: Turned,
}

/// A camera that runs, until it is dropped.
pub trait Eye: Send {
    /// Waits up to `most` for the next picture, and shows it if one came.
    fn look(&mut self, most: Duration, to: &mut dyn FnMut(&Shot<'_>));
    /// Larger pictures, or smaller ones.
    fn wish(&mut self, wish: Wish);
    /// How many pictures a second it means to give.
    fn pace(&self) -> u32;
    /// Why no more come, if it is so.
    fn ended(&self) -> Option<Refused>;
}

/// Opens the camera of this name, or the one that looks at whoever sits there.
/// It may take its time.
pub type Open = Arc<dyn Fn(Option<&str>, Wish) -> Result<Box<dyn Eye>, Refused> + Send + Sync>;

/// A camera of this machine. One that was chosen and is not there is not
/// replaced by another: that may look where nobody wants to be seen.
///
/// # Errors
///
/// Why there will be no pictures.
pub fn camera(id: Option<&str>, wish: Wish) -> Result<Box<dyn Eye>, Refused> {
    let first = || {
        let all = baylee_camera::list();
        let front = |camera: &&baylee_camera::Camera| camera.facing == baylee_camera::Facing::Front;
        let found = all.iter().find(front).or(all.first());
        found.map(|camera| camera.id.clone())
    };
    let id = id.map(str::to_owned).or_else(first);
    let stream = baylee_camera::open(&id.ok_or(Refused::Missing)?, wish)?;
    Ok(Box::new(Real(stream)))
}

struct Real(baylee_camera::Stream);

fn lines(plane: baylee_camera::Plane<'_>) -> Lines<'_> {
    Lines {
        bytes: plane.bytes,
        stride: plane.stride,
    }
}

impl Eye for Real {
    fn look(&mut self, most: Duration, to: &mut dyn FnMut(&Shot<'_>)) {
        let Some(picture) = self.0.next(most) else {
            return;
        };
        to(&Shot {
            seen: Seen {
                size: (picture.wide, picture.high),
                bright: lines(picture.bright()),
                colour: lines(picture.colour()),
                colours: Colours {
                    matrix: match picture.colours.matrix {
                        baylee_camera::Matrix::Bt601 => Matrix::Bt601,
                        baylee_camera::Matrix::Bt709 => Matrix::Bt709,
                        baylee_camera::Matrix::Bt2020 => Matrix::Bt2020,
                    },
                    full: picture.colours.full,
                },
                at: 0,
            },
            taken: picture.at,
            turned: picture.turned,
        });
    }

    fn wish(&mut self, wish: Wish) {
        self.0.wish(wish);
    }

    fn pace(&self) -> u32 {
        self.0.mode().pace.round() as u32
    }

    fn ended(&self) -> Option<Refused> {
        self.0.ended()
    }
}

/// A camera that is none: somebody made up sits before a wall, and a hand of a
/// clock goes round. For tests, and for a real call between clients that
/// nobody sits at. `hue` tells one of them from another.
pub struct Made {
    size: (u32, u32),
    hue: u8,
    still: Vec<u8>,
    nv12: Vec<u8>,
    due: Instant,
    count: u32,
}

/// Pictures a second of one that is made up.
const PACE: u32 = 30;

impl Made {
    /// One whose pictures have 1080 lines at most, or as many as are wished.
    #[must_use]
    pub fn open(hue: u8) -> Open {
        Arc::new(move |_, wish| {
            let mut made = Self {
                size: (0, 0),
                hue,
                still: Vec::new(),
                nv12: Vec::new(),
                due: Instant::now(),
                count: 0,
            };
            made.wish(wish);
            Ok(Box::new(made))
        })
    }

    /// What does not move: a wall with light from one side, and who sits there.
    fn paint(&mut self) {
        let (wide, high) = (self.size.0 as usize, self.size.1 as usize);
        self.still.clear();
        let unit = high as f32;
        let at = |x: usize, y: usize| ((x as f32 - wide as f32 / 2.) / unit, y as f32 / unit);
        let within = |(x, y): (f32, f32), middle: f32, wide: f32, high: f32| {
            (x / wide).powi(2) + ((y - middle) / high).powi(2) < 1.
        };
        let face = |at| within(at, 0.42, 0.12, 0.16);
        let body = |at| within(at, 1.03, 0.34, 0.38);
        for y in 0..high {
            for x in 0..wide {
                let here = at(x, y);
                // A little grain, as every camera has.
                let grain = ((x * 7 + y * 13 + x * y) % 5) as f32 - 2.;
                let light = if face(here) {
                    168.
                } else if body(here) {
                    92. + 12. * (here.0 * 60.).sin()
                } else {
                    150. - 60. * here.1 - 40. * here.0
                };
                self.still.push((light + grain).clamp(16., 235.) as u8);
            }
        }
        let hue = f32::from(self.hue) / 256. * std::f32::consts::TAU;
        for y in 0..high / 2 {
            for x in 0..wide / 2 {
                let here = at(x * 2, y * 2);
                let (blue, red) = if face(here) {
                    (108., 152.)
                } else if body(here) {
                    (128. + 44. * hue.cos(), 128. + 44. * hue.sin())
                } else {
                    (128. + 10. * hue.sin(), 128. - 8. * hue.cos())
                };
                self.still.extend([blue as u8, red as u8]);
            }
        }
    }

    /// The hand, which goes round once in four seconds.
    fn draw(&mut self) {
        let (wide, high) = (self.size.0 as usize, self.size.1 as usize);
        self.nv12.clone_from(&self.still);
        let turn = (self.count % (4 * PACE)) as f32 / (4 * PACE) as f32 * std::f32::consts::TAU;
        let (long, thick) = (high as f32 * 0.11, (high / 120).max(1));
        let middle = (wide as f32 * 0.86, high as f32 * 0.2);
        for step in 0..high / 9 {
            let out = step as f32 / (high / 9) as f32 * long;
            let (x, y) = (
                (middle.0 + out * turn.sin()) as usize,
                (middle.1 - out * turn.cos()) as usize,
            );
            for y in y..(y + thick).min(high) {
                let line = &mut self.nv12[y * wide..][..wide];
                line[x.min(wide)..(x + thick).min(wide)].fill(230);
            }
        }
    }
}

impl Eye for Made {
    fn look(&mut self, most: Duration, to: &mut dyn FnMut(&Shot<'_>)) {
        let now = Instant::now();
        let waits = self.due.saturating_duration_since(now);
        std::thread::sleep(waits.min(most));
        if waits > most {
            return;
        }
        self.due = self.due.max(now) + Duration::from_secs(1) / PACE;
        self.draw();
        self.count += 1;
        let (wide, high) = self.size;
        let (bright, colour) = self.nv12.split_at(wide as usize * high as usize);
        let lines = |bytes| Lines {
            bytes,
            stride: wide as usize,
        };
        to(&Shot {
            seen: Seen {
                size: self.size,
                bright: lines(bright),
                colour: lines(colour),
                colours: Colours::SENT,
                at: 0,
            },
            taken: Instant::now(),
            turned: Turned::No,
        });
    }

    fn wish(&mut self, wish: Wish) {
        let high = wish.side.clamp(180, 2160) / 2 * 2;
        let size = (high * 16 / 9 / 2 * 2, high);
        if size != self.size {
            self.size = size;
            self.paint();
        }
    }

    fn pace(&self) -> u32 {
        PACE
    }

    fn ended(&self) -> Option<Refused> {
        None
    }
}
