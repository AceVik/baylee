//! Reading with the distribution's own `FFmpeg` libraries: one line of
//! filters for the pictures, another for the sound.
//!
//! The file goes to them as the one this process holds open, so its name is
//! never part of a line, and as the kind that its first bytes say. That kind
//! opens no other file and no address.

use std::{ffi::CStr, fs::File, os::fd::AsRawFd, path::Path};

use super::{Kind, Look, Part, Source, samples};
use crate::{
    Planes, Size,
    encode::Refused,
    file::RATE,
    linux::{
        filter::{Graph, Inside, system},
        missing,
    },
    tone::Light,
};

/// Half pictures of old cameras end here. Everything larger has whole ones.
const MOST_HALVED: u32 = 1088;

impl Kind {
    const fn name(self) -> &'static CStr {
        match self {
            Self::Mp4 => c"mov",
            Self::Matroska => c"matroska",
            Self::Avi => c"avi",
        }
    }
}

/// What the player has to do so that it stands upright.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Turn {
    filter: &'static str,
    /// Whether wide and high change places.
    lies: bool,
}

impl Turn {
    /// By the first two numbers of the first two rows of a file's matrix.
    fn find([a, b, c, d]: [i32; 4]) -> Self {
        let most = |p: i32, q: i32| p.unsigned_abs().max(q.unsigned_abs());
        let lies = most(b, c) > most(a, d);
        let filter = if lies {
            match (b > 0, c > 0) {
                (true, false) => "transpose=clock,",
                (false, true) => "transpose=cclock,",
                (true, true) => "transpose=cclock_flip,",
                (false, false) => "transpose=clock_flip,",
            }
        } else {
            match (a < 0, d < 0) {
                (false, false) => "",
                (true, true) => "hflip,vflip,",
                (true, false) => "hflip,",
                (false, true) => "vflip,",
            }
        };
        Self { filter, lies }
    }
}

/// An open file and what it says about itself.
pub(super) struct Opened {
    file: File,
    kind: Kind,
    pub look: Look,
    /// When it begins by its own clock, in seconds.
    start: f64,
    pictures: i32,
    sound: Option<i32>,
    turn: Turn,
    light: Option<Light>,
    /// What its colours are made of, where it says so itself or not.
    matrix: &'static str,
    /// As it is stored.
    halved: bool,
}

impl Opened {
    pub(super) fn new(path: &Path, kind: Kind) -> Result<Self, Refused> {
        let file = File::open(path).map_err(|e| Refused {
            what: "the file",
            code: e.raw_os_error().unwrap_or(0),
        })?;
        let api = system()?;
        let inside = Inside::open(api, &at(&file), kind.name())?;
        let pictures = inside.stream(0).ok_or(missing("pictures"))?;
        let sound = inside.stream(1);
        let ((start, long), rate) = (inside.time(), inside.rate(pictures));
        drop(inside);
        let mut opened = Self {
            file,
            kind,
            look: Look {
                size: (0, 0),
                ms: (long * 1000.).round() as u32,
                rate: 0.,
                channels: 0,
            },
            start,
            pictures,
            sound,
            turn: Turn {
                filter: "",
                lies: false,
            },
            light: None,
            matrix: "auto",
            halved: false,
        };
        let line = format!("movie={},buffersink@out", opened.from(pictures, 0));
        let mut graph = Graph::open(api, &line)?;
        let rate = rate.or(graph.rate()).filter(|r| *r < 1000.);
        opened.look.rate = rate.unwrap_or(30.) as f32;
        let aspect = graph.aspect().unwrap_or(1.);
        let first = graph.next()?.ok_or(missing("a picture"))?;
        let (wide, high) = first.size();
        if let Some(matrix) = first.matrix() {
            opened.turn = Turn::find(matrix);
        }
        let [.., light, matrix] = first.colour();
        opened.light = match light {
            16 => Some(Light::Pq),
            18 => Some(Light::Hlg),
            _ => None,
        };
        // Who says nothing means what televisions of that size meant.
        if matrix == 2 {
            opened.matrix = if high > 576 { "bt709" } else { "bt601" };
        }
        opened.halved = high <= MOST_HALVED;
        let wide = (f64::from(wide) * aspect).round() as u32;
        opened.look.size = if opened.turn.lies {
            (high, wide)
        } else {
            (wide, high)
        };
        if let Some(sound) = sound {
            let line = format!("amovie={},abuffersink@out", opened.from(sound, 0));
            // Pictures alone are better than nothing.
            if let Ok(graph) = Graph::open(api, &line) {
                opened.look.channels = graph.channels().clamp(0, 2) as u8;
            }
        }
        Ok(opened)
    }

    #[allow(clippy::unnecessary_wraps)] // As the others' are.
    pub(super) fn read(&self, part: Part) -> Result<Box<dyn Source + '_>, Refused> {
        Ok(Box::new(Reader {
            file: self,
            pictures: None,
            sound: None,
            part,
            last: None,
            heard: 0,
        }))
    }

    /// What one of the sources is told: this file, this stream, from here.
    fn from(&self, stream: i32, ms: u32) -> String {
        let name = self.kind.name().to_str().unwrap_or_default();
        let seek = if ms == 0 {
            String::new()
        } else {
            format!(":seek_point={}", f64::from(ms) / 1000.)
        };
        format!(
            "filename={}:format_name={name}:streams={stream}{seek}",
            at(&self.file)
        )
    }

    /// From when to when a part goes by the file's clock.
    fn time(&self, part: Part) -> String {
        let at = |ms: u32| self.start + f64::from(ms) / 1000.;
        let end = part.from.saturating_add(part.ms);
        format!("start={:.6}:end={:.6}", at(part.from), at(end))
    }

    fn pictures(&self, part: Part) -> String {
        let (rate, own) = (self.look.rate(), self.look.rate);
        // Of two or three that are too many the first stays. What the others
        // would cost to scale is saved.
        let fewer = if rate < own {
            format!(
                "select='isnan(prev_selected_t)+gte(t-prev_selected_t,{:.6})',",
                0.9 / rate
            )
        } else {
            String::new()
        };
        let whole = if self.halved {
            "bwdif=mode=send_frame:deint=interlaced,"
        } else {
            ""
        };
        let Size { wide, high } = part.size;
        let (wide, high) = if self.turn.lies {
            (high, wide)
        } else {
            (wide, high)
        };
        // Their own colours are needed once more where the light is changed.
        let to = if self.light.is_some() {
            "bt2020"
        } else {
            "bt709"
        };
        format!(
            "movie={},trim={},{fewer}{whole}scale=w={wide}:h={high}:\
             flags=lanczos+accurate_rnd+full_chroma_int:in_color_matrix={}:\
             out_color_matrix={to}:out_range=limited,{}format=p010le,buffersink@out",
            self.from(self.pictures, part.from),
            self.time(part),
            self.matrix,
            self.turn.filter,
        )
    }

    fn sound(&self, stream: i32, part: Part) -> String {
        let start = self.start + f64::from(part.from) / 1000.;
        // Gaps are filled, also one at the beginning.
        format!(
            "amovie={},atrim={},asetpts=PTS-({start:.6})/TB,\
             aresample={RATE}:async=1:first_pts=0,\
             aformat=sample_fmts=flt:channel_layouts={},abuffersink@out",
            self.from(stream, part.from),
            self.time(part),
            if self.look.channels == 1 {
                "mono"
            } else {
                "stereo"
            },
        )
    }
}

/// Where a file that is open stands for others to open.
fn at(file: &File) -> String {
    format!("/proc/self/fd/{}", file.as_raw_fd())
}

struct Reader<'a> {
    file: &'a Opened,
    pictures: Option<Graph<'static>>,
    sound: Option<Graph<'static>>,
    part: Part,
    last: Option<u32>,
    heard: usize,
}

impl Source for Reader<'_> {
    fn picture(&mut self, into: &mut Planes) -> Result<Option<u32>, Refused> {
        if into.size() != self.part.size {
            return Err(missing("a picture of this size"));
        }
        let graph = if let Some(graph) = &mut self.pictures {
            graph
        } else {
            let line = self.file.pictures(self.part);
            self.pictures.insert(Graph::open(system()?, &line)?)
        };
        loop {
            let Some(shot) = graph.next()? else {
                return Ok(None);
            };
            let Some(at) = shot.seconds() else { continue };
            let at = (at - self.file.start) * 1000. - f64::from(self.part.from);
            let at = at.round().max(0.) as u32;
            // Two pictures in one millisecond, or one from after the part.
            if at >= self.part.ms || self.last.is_some_and(|last| at <= last) {
                continue;
            }
            let Size { wide, high } = self.part.size;
            if shot.size() != (wide, high) {
                return Err(missing("a picture of this size"));
            }
            let (wide, high) = (wide as usize, high as usize);
            let (bright, colour) = into.samples_mut().split_at_mut(wide * high);
            for (plane, lines) in [bright, colour].into_iter().enumerate() {
                for (at, line) in lines.chunks_exact_mut(wide).enumerate() {
                    let from = shot.line(plane, at, wide);
                    line.copy_from_slice(from.ok_or(missing("a whole picture"))?);
                }
            }
            if let Some(light) = self.file.light {
                light.map(into);
            }
            self.last = Some(at);
            return Ok(Some(at));
        }
    }

    fn sound(&mut self, into: &mut Vec<f32>) -> Result<bool, Refused> {
        let Some(stream) = self.file.sound.filter(|_| self.file.look.channels > 0) else {
            return Ok(false);
        };
        let channels = usize::from(self.file.look.channels);
        let graph = if let Some(graph) = &mut self.sound {
            graph
        } else {
            let line = self.file.sound(stream, self.part);
            self.sound.insert(Graph::open(system()?, &line)?)
        };
        let Some(piece) = graph.next()? else {
            return Ok(false);
        };
        let fresh = piece.samples(channels);
        let most = (samples(self.part.ms) - self.heard) * channels;
        let fresh = &fresh[..fresh.len().min(most)];
        // A file may say anything, and an encoder wants sound.
        into.extend(fresh.iter().map(|s| if s.is_finite() { *s } else { 0. }));
        self.heard += fresh.len() / channels;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_camera_can_be_held_in_eight_ways() {
        const ONE: i32 = 1 << 16;
        for (matrix, filter, lies) in [
            ([ONE, 0, 0, ONE], "", false),
            ([0, ONE, -ONE, 0], "transpose=clock,", true),
            ([-ONE, 0, 0, -ONE], "hflip,vflip,", false),
            ([0, -ONE, ONE, 0], "transpose=cclock,", true),
            ([-ONE, 0, 0, ONE], "hflip,", false),
            ([ONE, 0, 0, -ONE], "vflip,", false),
            ([0, ONE, ONE, 0], "transpose=cclock_flip,", true),
            ([0, -ONE, -ONE, 0], "transpose=clock_flip,", true),
            // Nothing that says anything.
            ([0; 4], "", false),
        ] {
            assert_eq!(Turn::find(matrix), Turn { filter, lies });
        }
    }
}
