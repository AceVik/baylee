//! One camera's file, and what its driver says about it.

use std::{
    fs::{File, OpenOptions},
    os::unix::fs::OpenOptionsExt,
    path::Path,
};

use super::{
    refused,
    v4l2::{
        CAN_CAPTURE, CAN_CAPTURE_PLANES, CAN_STREAM, Capability, Coding, EACH, ENUM_FMT,
        ENUM_FRAMEINTERVALS, ENUM_FRAMESIZES, Format, Intervals, LOOKS, MORE_PLANES, ONE_PLANE,
        QUERYCAP, ROTATED, SAYS_NODE, Sizes, TRY_FMT, Zeroed, call, code, setting,
    },
};
use crate::{Facing, Mode, Refused, Turned};

/// The formats there is a way to NV12 for, the shortest way first. `NM12` and
/// `YM12` are NV12 and YU12 with each plane in memory of its own.
pub(super) const CODES: [u32; 8] = [
    code(*b"NV12"),
    code(*b"NM12"),
    code(*b"YU12"),
    code(*b"YM12"),
    code(*b"YUYV"),
    code(*b"UYVY"),
    code(*b"MJPG"),
    code(*b"JPEG"),
];

/// The sizes asked for where a driver says only the least and the most.
const USUAL: [(u32, u32); 8] = [
    (3840, 2160),
    (2560, 1440),
    (1920, 1080),
    (1280, 720),
    (960, 540),
    (640, 480),
    (640, 360),
    (480, 270),
];

/// More than any driver lists. One that never ends must not keep us.
const MOST: u32 = 256;

/// What a driver that says nothing about its pace is taken to do.
const USUAL_PACE: f32 = 30.;

/// A mode in the driver's own words.
#[derive(Clone, Copy, Debug)]
pub(super) struct Native {
    pub mode: Mode,
    pub code: u32,
    /// Seconds from one picture to the next, as a fraction, if the driver
    /// lets itself be told.
    pub interval: Option<[u32; 2]>,
}

pub(super) struct Node {
    pub file: File,
    /// Which of both ways of saying where the planes are it speaks.
    pub kind: u32,
    about: Capability,
}

impl Node {
    /// Opens it if it is a camera. Its light stays off.
    pub(super) fn open(path: &Path) -> Result<Self, Refused> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(path)
            .map_err(|error| refused("its file", &error))?;
        let mut about = Capability::zeroed();
        call(&file, &QUERYCAP, &mut about).map_err(|error| refused("its name", &error))?;
        let can = if about.device & SAYS_NODE == 0 {
            about.device
        } else {
            about.node
        };
        let kind = if can & CAN_CAPTURE_PLANES != 0 {
            MORE_PLANES
        } else if can & CAN_CAPTURE != 0 {
            ONE_PLANE
        } else {
            return Err(Refused::failed("pictures from it", 0));
        };
        if can & CAN_STREAM == 0 {
            return Err(Refused::failed("pictures from it in our memory", 0));
        }
        Ok(Self { file, kind, about })
    }

    pub(super) fn name(&self) -> String {
        text(&self.about.card)
    }

    pub(super) fn facing(&self) -> Facing {
        match setting(&self.file, LOOKS) {
            Some(0) => Facing::Front,
            Some(1) => Facing::Back,
            _ => Facing::Unknown,
        }
    }

    /// The driver counts against the clock.
    pub(super) fn turned(&self) -> Turned {
        match setting(&self.file, ROTATED) {
            Some(90) => Turned::ThreeQuarters,
            Some(180) => Turned::Half,
            Some(270) => Turned::Quarter,
            _ => Turned::No,
        }
    }

    /// All it can do that there is a use for, by [`CODES`].
    pub(super) fn modes(&self) -> Vec<Native> {
        let mut codes = vec![];
        for index in 0..MOST {
            let mut coding = Coding::zeroed();
            (coding.index, coding.kind) = (index, self.kind);
            if call(&self.file, &ENUM_FMT, &mut coding).is_err() {
                break;
            }
            codes.push(coding.code);
        }
        let mut modes = vec![];
        for code in CODES.into_iter().filter(|code| codes.contains(code)) {
            for (wide, high) in self.sizes(code) {
                for (pace, interval) in self.paces(code, wide, high) {
                    let mode = Mode {
                        wide,
                        high,
                        pace,
                        packed: packed(code),
                    };
                    modes.push(Native {
                        mode,
                        code,
                        interval,
                    });
                }
            }
        }
        modes
    }

    fn sizes(&self, code: u32) -> Vec<(u32, u32)> {
        let mut sizes = vec![];
        for index in 0..MOST {
            let mut says = Sizes::zeroed();
            (says.index, says.code) = (index, code);
            if call(&self.file, &ENUM_FRAMESIZES, &mut says).is_err() {
                break;
            }
            let [a, b, ..] = says.says;
            if says.kind == EACH {
                sizes.push((a, b));
                continue;
            }
            sizes.extend(within(says.says));
            break;
        }
        if sizes.is_empty() {
            // It says nothing, but it says what it would make of a size.
            sizes.extend(USUAL.iter().filter_map(|&size| self.would(code, size)));
        }
        sizes.sort_unstable();
        sizes.dedup();
        sizes.retain(|&(wide, high)| wide >= 2 && high >= 2);
        sizes
    }

    fn would(&self, code: u32, size: (u32, u32)) -> Option<(u32, u32)> {
        let mut format = wanted(self.kind, code, size);
        call(&self.file, &TRY_FMT, &mut format).ok()?;
        let (found, size) = size_of(&format);
        (found == code).then_some(size)
    }

    fn paces(&self, code: u32, wide: u32, high: u32) -> Vec<(f32, Option<[u32; 2]>)> {
        let mut paces = vec![];
        for index in 0..MOST {
            let mut says = Intervals::zeroed();
            (says.index, says.code, says.wide, says.high) = (index, code, wide, high);
            if call(&self.file, &ENUM_FRAMEINTERVALS, &mut says).is_err() {
                break;
            }
            let [least, most, _] = says.says;
            if says.kind == EACH {
                paces.push(least);
                continue;
            }
            // Anything between: the usual ones, and the fastest.
            let between = |interval: &[u32; 2]| {
                pace(*interval) <= pace(least) && pace(*interval) >= pace(most)
            };
            paces.push(least);
            paces.extend(
                [[1, 60], [1, 30], [1, 15]]
                    .iter()
                    .filter(|one| between(one)),
            );
            break;
        }
        paces.retain(|interval| interval[0] > 0 && interval[1] > 0);
        if paces.is_empty() {
            return vec![(USUAL_PACE, None)];
        }
        paces
            .into_iter()
            .map(|interval| (pace(interval), Some(interval)))
            .collect()
    }
}

pub(super) fn packed(format: u32) -> bool {
    format == code(*b"MJPG") || format == code(*b"JPEG")
}

/// Pictures in a second.
fn pace([seconds, of]: [u32; 2]) -> f32 {
    of as f32 / seconds as f32
}

/// The usual sizes a driver can do that says the least, the most and the step
/// of the width, then of the height, and the largest it can do.
fn within([least_w, most_w, step_w, least_h, most_h, step_h]: [u32; 6]) -> Vec<(u32, u32)> {
    let can = |side: u32, least: u32, most: u32, step: u32| {
        (least..=most).contains(&side) && (side - least).is_multiple_of(step.max(1))
    };
    let mut sizes: Vec<_> = USUAL
        .into_iter()
        .filter(|&(wide, high)| {
            can(wide, least_w, most_w, step_w) && can(high, least_h, most_h, step_h)
        })
        .collect();
    if most_w <= USUAL[0].0 && most_h <= USUAL[0].1 {
        sizes.push((most_w, most_h));
    }
    sizes
}

/// The question for a format, in the words of this kind of node.
pub(super) fn wanted(kind: u32, code: u32, (wide, high): (u32, u32)) -> Format {
    /// `V4L2_FIELD_NONE`: whole pictures, not every second line.
    const WHOLE: u32 = 1;
    let mut format = Format::zeroed();
    format.kind = kind;
    if kind == MORE_PLANES {
        // SAFETY: whole numbers and zeroed, so either way to read them holds.
        let of = unsafe { &mut format.of.several };
        (of.wide, of.high, of.code, of.field) = (wide, high, code, WHOLE);
    } else {
        // SAFETY: as above.
        let of = unsafe { &mut format.of.single };
        (of.wide, of.high, of.code, of.field) = (wide, high, code, WHOLE);
    }
    format
}

/// What the driver answered: the format and the size.
pub(super) fn size_of(format: &Format) -> (u32, (u32, u32)) {
    // SAFETY: whole numbers, and both ways begin with the same three.
    let of = unsafe { &format.of.single };
    (of.code, (of.wide, of.high))
}

/// A name of the driver's, which a zero ends.
fn text(bytes: &[u8]) -> String {
    let len = bytes.iter().position(|&byte| byte == 0);
    String::from_utf8_lossy(&bytes[..len.unwrap_or(bytes.len())])
        .trim()
        .to_owned()
}

/// A name for the camera that stays. The system keeps links to its files that
/// are named after the camera and its serial number, or else after the socket
/// it is in; the files' own numbers change with every start.
pub(super) fn id(file: &Path, node: Option<&Node>) -> String {
    for folder in ["/dev/v4l/by-id", "/dev/v4l/by-path"] {
        let Ok(links) = std::fs::read_dir(folder) else {
            continue;
        };
        let mut names: Vec<_> = links
            .filter_map(Result::ok)
            .filter(|link| std::fs::canonicalize(link.path()).is_ok_and(|to| to == file))
            .filter_map(|link| link.file_name().into_string().ok())
            .collect();
        names.sort();
        if !names.is_empty() {
            return names.swap_remove(0);
        }
    }
    match node {
        Some(node) => format!("{} {}", text(&node.about.bus), node.name()),
        None => file.to_string_lossy().into_owned(),
    }
}

/// The name of a camera whose file may not be read, if it is one. A camera
/// has more than one file, and only the first gives pictures.
pub(super) fn unread(file: &Path) -> Option<String> {
    let folder = Path::new("/sys/class/video4linux").join(file.file_name()?);
    let read = |name: &str| std::fs::read_to_string(folder.join(name)).ok();
    (read("index")?.trim() == "0").then_some(())?;
    Some(read("name")?.trim().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_driver_that_says_only_its_limits_gives_the_usual_sizes() {
        assert_eq!(
            within([48, 1920, 2, 32, 1080, 2]),
            [
                (1920, 1080),
                (1280, 720),
                (960, 540),
                (640, 480),
                (640, 360),
                (480, 270),
                (1920, 1080)
            ]
        );
        // Its steps leave out what it would have to round.
        assert_eq!(
            within([32, 1296, 16, 32, 976, 16]),
            [(1280, 720), (640, 480), (1296, 976)]
        );
        // One far beyond us is not asked for all it has.
        assert_eq!(within([16, 8192, 1, 16, 8192, 1]).len(), USUAL.len());
    }

    #[test]
    fn names_end_where_the_driver_ends_them() {
        assert_eq!(text(b"HD Pro Webcam \0\xffleft over"), "HD Pro Webcam");
        assert_eq!(text(b"full"), "full");
    }

    #[test]
    fn both_kinds_of_node_are_asked_in_their_own_words() {
        for kind in [ONE_PLANE, MORE_PLANES] {
            let format = wanted(kind, CODES[0], (640, 360));
            assert_eq!(size_of(&format), (CODES[0], (640, 360)));
        }
    }
}
