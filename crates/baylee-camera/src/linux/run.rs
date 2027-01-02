//! A camera that runs: its memory, mapped into ours, filled by the driver
//! and given back to it again and again.

use std::{
    fs::File,
    io,
    os::fd::{AsRawFd, FromRawFd},
    ptr::NonNull,
    sync::Arc,
    time::{Duration, Instant},
};

use super::{
    files,
    node::{self, Native, Node, packed, size_of, wanted},
    refused,
    v4l2::{
        Buffer, CLOCK, DQBUF, Format, MAPPED, MONOTONIC, MORE_PLANES, Pace, PlaneBuffer, QBUF,
        QUERYBUF, REQBUFS, Request, S_FMT, S_PARM, SLOW_IN_THE_DARK, SPOILT, STREAMOFF, STREAMON,
        TAKES_PACE, Zeroed, call, code, set, setting,
    },
};
use crate::{
    Colours, Matrix, Mode, Plane, Refused, Turned, Wish,
    desk::{About, Desk, Raw},
    modes::ranked,
    pixels::Layout,
    worker,
};

/// So many pictures the driver can fill before we took the first.
const BUFFERS: u32 = 4;
/// At the latest after so long the thread looks up from its wait.
const GLANCE: i32 = 500;
/// A camera that says nothing for so long is started again.
const SILENT: Duration = Duration::from_secs(4);
/// And after so many times without a picture it is given up.
const TRIES: u32 = 3;
/// How many modes are tried when the cable does not carry the best one.
const MODES: usize = 8;

pub(crate) struct Source {
    // Goes before the file it belongs to.
    run: Option<Run>,
    node: Node,
    turned: Turned,
    /// Ends the wait.
    wake: Arc<File>,
    wish: Wish,
    /// What the setting was that keeps the pace in the dark.
    slow: Option<i32>,
    heard: Instant,
    tries: u32,
}

/// The driver is filling its buffers.
struct Run {
    /// What it was asked for.
    native: Native,
    /// What it does.
    mode: Mode,
    shape: Shape,
    buffers: Vec<Vec<Map>>,
}

/// How the driver lays a picture down.
#[derive(Clone, Copy, Debug)]
struct Shape {
    size: (u32, u32),
    /// Bytes from one line to the next in each of its buffers.
    strides: [usize; 3],
    planes: usize,
    colours: Colours,
}

/// A piece of the driver's memory.
struct Map {
    place: NonNull<u8>,
    len: usize,
}

// SAFETY: memory of the whole process, which only its owner reads.
unsafe impl Send for Map {}

impl Drop for Map {
    fn drop(&mut self) {
        // SAFETY: mapped once by `Map::new`, and no slice of it is left: they
        // borrow this.
        unsafe { libc::munmap(self.place.as_ptr().cast(), self.len) };
    }
}

impl Map {
    fn new(node: &File, offset: u32, len: u32) -> io::Result<Self> {
        let len = len as usize;
        // SAFETY: a new place the kernel picks, shared with the driver that
        // named the offset and the length.
        let place = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                len,
                libc::PROT_READ,
                libc::MAP_SHARED,
                node.as_raw_fd(),
                libc::off_t::from(offset),
            )
        };
        if place == libc::MAP_FAILED {
            return Err(io::Error::last_os_error());
        }
        NonNull::new(place.cast())
            .map(|place| Self { place, len })
            .ok_or_else(|| io::ErrorKind::OutOfMemory.into())
    }

    /// What the driver wrote there.
    ///
    /// # Safety
    ///
    /// The driver does not have this buffer while the bytes are in use.
    unsafe fn bytes(&self, start: u32, end: u32) -> &[u8] {
        let end = (end as usize).min(self.len);
        let start = (start as usize).min(end);
        // SAFETY: inside the mapping, and nobody writes, as the caller says.
        unsafe { std::slice::from_raw_parts(self.place.as_ptr().add(start), end - start) }
    }
}

impl worker::Source for Source {
    fn open(id: &str, wish: Wish, desk: &mut Desk) -> Result<Self, Refused> {
        let node = find(id)?;
        // SAFETY: takes two numbers and answers with a new file or -1.
        let wake = unsafe { libc::eventfd(0, libc::EFD_CLOEXEC | libc::EFD_NONBLOCK) };
        if wake < 0 {
            return Err(refused("a way to wake it", &io::Error::last_os_error()));
        }
        // SAFETY: a file of ours that nobody else has.
        let wake = Arc::new(unsafe { File::from_raw_fd(wake) });
        let slow = setting(&node.file, SLOW_IN_THE_DARK).filter(|&slow| slow != 0);
        let mut source = Self {
            run: None,
            turned: node.turned(),
            node,
            wake,
            wish,
            slow,
            heard: Instant::now(),
            tries: 0,
        };
        if slow.is_some() {
            // Some cameras only take it while their exposure is automatic,
            // and then nothing is lost.
            let _ = set(&source.node.file, SLOW_IN_THE_DARK, 0);
        }
        source.start(desk).map_err(|why| match why {
            // Nobody knew it before, so it was not there.
            Refused::Lost => Refused::Missing,
            why => why,
        })?;
        Ok(source)
    }

    fn waker(&self) -> Box<dyn Fn() + Send + Sync> {
        let wake = self.wake.clone();
        Box::new(move || {
            use io::Write;
            // It fails only if it was woken more often than it can count.
            let _ = (&*wake).write(&1_u64.to_ne_bytes());
        })
    }

    fn next(&mut self, desk: &mut Desk) -> Result<(), Refused> {
        let file = |file: &File| libc::pollfd {
            fd: file.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        let mut both = [file(&self.node.file), file(&self.wake)];
        // SAFETY: two open files, and as many entries as it says.
        unsafe { libc::poll(both.as_mut_ptr(), 2, GLANCE) };
        if both[1].revents != 0 {
            use io::Read;
            let _ = (&*self.wake).read(&mut [0; 8]);
            return Ok(());
        }
        if both[0].revents & libc::POLLIN != 0 {
            return self.pictures(desk);
        }
        if both[0].revents & (libc::POLLHUP | libc::POLLNVAL) != 0 {
            return Err(Refused::Lost);
        }
        if both[0].revents & libc::POLLERR != 0 {
            // The stream stopped, or the camera is gone: starting it tells.
            return self.again(desk);
        }
        if self.heard.elapsed() > SILENT {
            return self.again(desk);
        }
        Ok(())
    }

    fn change(&mut self, wish: Wish, desk: &mut Desk) -> Result<(), Refused> {
        self.wish = wish;
        let modes = self.node.modes();
        let list: Vec<Mode> = modes.iter().map(|native| native.mode).collect();
        let best = ranked(&list, wish).first().map(|&at| modes[at]);
        if let (Some(run), Some(best)) = (&self.run, best)
            && (run.native.code, run.native.interval) == (best.code, best.interval)
            && (run.native.mode.wide, run.native.mode.high) == (best.mode.wide, best.mode.high)
        {
            desk.runs(run.mode, wish);
            return Ok(());
        }
        self.start(desk)
    }
}

fn find(id: &str) -> Result<Node, Refused> {
    let mut denied = false;
    for file in files() {
        match Node::open(&file) {
            Ok(node) if node::id(&file, Some(&node)) == id => return Ok(node),
            Err(Refused::Denied) => denied |= node::id(&file, None) == id,
            _ => {}
        }
    }
    Err(if denied {
        Refused::Denied
    } else {
        Refused::Missing
    })
}

impl Source {
    /// Starts it in the best mode that works, whatever ran before.
    fn start(&mut self, desk: &mut Desk) -> Result<(), Refused> {
        self.stop();
        let modes = self.node.modes();
        let list: Vec<Mode> = modes.iter().map(|native| native.mode).collect();
        let mut why = Refused::failed("a picture we can read", 0);
        for at in ranked(&list, self.wish).into_iter().take(MODES) {
            match Run::start(&self.node, modes[at]) {
                Ok(run) => {
                    desk.runs(run.mode, self.wish);
                    self.run = Some(run);
                    self.heard = Instant::now();
                    return Ok(());
                }
                // The next one may need less of the cable.
                Err(Refused::Failed { what, code }) => why = Refused::Failed { what, code },
                Err(other) => return Err(other),
            }
        }
        Err(why)
    }

    fn stop(&mut self) {
        if let Some(run) = self.run.take() {
            run.stop(&self.node);
        }
    }

    /// Starts one that went silent once more.
    fn again(&mut self, desk: &mut Desk) -> Result<(), Refused> {
        self.tries += 1;
        if self.tries > TRIES {
            return Err(Refused::Lost);
        }
        self.start(desk)
    }

    /// Takes what is there, of which only the newest is worth the work.
    fn pictures(&mut self, desk: &mut Desk) -> Result<(), Refused> {
        let Some(run) = &self.run else {
            return Ok(());
        };
        let mut newest: Option<Filled> = None;
        loop {
            match Filled::take(&self.node) {
                Ok(Some(filled)) => {
                    if let Some(old) = newest.replace(filled) {
                        desk.shelf.skip(1);
                        old.back(&self.node)?;
                    }
                }
                Ok(None) => break,
                Err(why) => return Err(why),
            }
        }
        let Some(filled) = newest else {
            return Ok(());
        };
        (self.heard, self.tries) = (Instant::now(), 0);
        let about = About {
            size: run.shape.size,
            at: filled.at(),
            turned: self.turned,
            colours: run.shape.colours,
        };
        // SAFETY: the driver gave this buffer to us, and it gets it back
        // below, when the picture was made of it.
        match unsafe { run.raw(&filled) } {
            Some(raw) => desk.take(&raw, about),
            None => desk.shelf.spoilt(),
        }
        filled.back(&self.node)
    }
}

impl Drop for Source {
    fn drop(&mut self) {
        self.stop();
        // Another program finds the camera as it was.
        if let Some(slow) = self.slow {
            let _ = set(&self.node.file, SLOW_IN_THE_DARK, slow);
        }
    }
}

impl Run {
    fn start(node: &Node, native: Native) -> Result<Self, Refused> {
        let size = (native.mode.wide, native.mode.high);
        let mut format = wanted(node.kind, native.code, size);
        call(&node.file, &S_FMT, &mut format).map_err(|error| refused("this size", &error))?;
        let (found, size) = size_of(&format);
        if found != native.code {
            return Err(Refused::failed("this format", 0));
        }
        let mut mode = native.mode;
        (mode.wide, mode.high) = size;
        if let Some(interval) = native.interval {
            let mut pace = Pace::zeroed();
            (pace.kind, pace.can, pace.interval) = (node.kind, TAKES_PACE, interval);
            // One that does not listen has a pace of its own.
            if call(&node.file, &S_PARM, &mut pace).is_ok() && pace.interval[0] > 0 {
                mode.pace = pace.interval[1] as f32 / pace.interval[0] as f32;
            }
        }
        let mut run = Self {
            native,
            mode,
            shape: Shape::of(node.kind, &format),
            buffers: vec![],
        };
        // What was asked for so far is given back, whatever fails.
        if let Err(why) = run.fill(node) {
            run.stop(node);
            return Err(why);
        }
        Ok(run)
    }

    fn fill(&mut self, node: &Node) -> Result<(), Refused> {
        let mut request = Request::zeroed();
        (request.count, request.kind, request.memory) = (BUFFERS, node.kind, MAPPED);
        let memory = |error: io::Error| refused("memory for its pictures", &error);
        call(&node.file, &REQBUFS, &mut request).map_err(memory)?;
        for index in 0..request.count {
            let mut planes = [PlaneBuffer::zeroed(); 8];
            let mut buffer = empty(node.kind, index, &mut planes);
            call(&node.file, &QUERYBUF, &mut buffer).map_err(memory)?;
            let mut maps = vec![];
            if node.kind == MORE_PLANES {
                for plane in planes.iter().take(self.shape.planes) {
                    maps.push(Map::new(&node.file, plane.offset, plane.len).map_err(memory)?);
                }
            } else {
                // SAFETY: the driver was asked for mapped memory of one
                // plane, so it wrote the offset.
                let offset = unsafe { buffer.place.offset };
                maps.push(Map::new(&node.file, offset, buffer.len).map_err(memory)?);
            }
            self.buffers.push(maps);
            give(node, index)?;
        }
        if self.buffers.is_empty() {
            return Err(Refused::failed("memory for its pictures", 0));
        }
        let mut kind = node.kind.cast_signed();
        call(&node.file, &STREAMON, &mut kind).map_err(|error| refused("pictures", &error))
    }

    /// The light goes off here.
    fn stop(self, node: &Node) {
        let mut kind = node.kind.cast_signed();
        let _ = call(&node.file, &STREAMOFF, &mut kind);
        // The driver lets go of its memory only after we did.
        drop(self.buffers);
        let mut none = Request::zeroed();
        (none.kind, none.memory) = (node.kind, MAPPED);
        let _ = call(&node.file, &REQBUFS, &mut none);
    }

    /// The picture in a buffer, if it is whole.
    ///
    /// # Safety
    ///
    /// The driver does not have this buffer while the picture is in use.
    unsafe fn raw(&self, filled: &Filled) -> Option<Raw<'_>> {
        if filled.buffer.flags & SPOILT != 0 {
            return None;
        }
        let maps = self.buffers.get(filled.buffer.index as usize)?;
        let mut parts = [&[][..]; 3];
        for (at, (part, map)) in parts.iter_mut().zip(maps).enumerate() {
            let (start, end) = if filled.buffer.kind == MORE_PLANES {
                (filled.planes[at].start, filled.planes[at].used)
            } else {
                (0, filled.buffer.used)
            };
            // SAFETY: as the caller says.
            *part = unsafe { map.bytes(start, end) };
        }
        if packed(self.native.code) {
            return Some(Raw::Jpeg(parts[0]));
        }
        self.shape.layout(self.native.code, parts).map(Raw::Plain)
    }
}

/// A question about a buffer, or the word that the driver may have it.
/// `planes` has to live until the call is done.
fn empty(kind: u32, index: u32, planes: &mut [PlaneBuffer; 8]) -> Buffer {
    let mut buffer = Buffer::zeroed();
    (buffer.index, buffer.kind, buffer.memory) = (index, kind, MAPPED);
    if kind == MORE_PLANES {
        buffer.place.planes = planes.as_mut_ptr();
        buffer.len = planes.len() as u32;
    }
    buffer
}

/// Gives the driver a buffer to fill.
fn give(node: &Node, index: u32) -> Result<(), Refused> {
    let mut planes = [PlaneBuffer::zeroed(); 8];
    let mut buffer = empty(node.kind, index, &mut planes);
    call(&node.file, &QBUF, &mut buffer).map_err(|error| refused("the next picture", &error))
}

/// A buffer the driver has filled and does not touch until it is given back.
struct Filled {
    buffer: Buffer,
    planes: [PlaneBuffer; 8],
}

impl Filled {
    /// The oldest that is ready, if one is.
    fn take(node: &Node) -> Result<Option<Self>, Refused> {
        let mut planes = [PlaneBuffer::zeroed(); 8];
        let mut buffer = empty(node.kind, 0, &mut planes);
        match call(&node.file, &DQBUF, &mut buffer) {
            Ok(()) => {
                // Its address is that of `planes` here, which move below.
                buffer.place.offset = 0;
                Ok(Some(Self { buffer, planes }))
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => Ok(None),
            // "Lost its signal for a moment", says the kernel's manual. The
            // thread tries again, and a camera that stays silent is started
            // anew.
            Err(error) if error.raw_os_error() == Some(libc::EIO) => Ok(None),
            Err(error) => Err(refused("a picture", &error)),
        }
    }

    fn back(self, node: &Node) -> Result<(), Refused> {
        give(node, self.buffer.index)
    }

    /// When the camera took it.
    fn at(&self) -> Instant {
        let now = Instant::now();
        if self.buffer.flags & CLOCK != MONOTONIC {
            return now;
        }
        let mut clock = libc::timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        // SAFETY: writes a time to a place of ours.
        unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &raw mut clock) };
        let micros = |seconds: i64, rest: i64| seconds.saturating_mul(1_000_000) + rest;
        let then = self.buffer.seconds;
        let ago = micros(clock.tv_sec, clock.tv_nsec / 1000) - micros(then.tv_sec, then.tv_usec);
        taken(now, ago)
    }
}

/// So many microseconds ago. Some drivers count wrongly, and a picture that
/// is just here was not taken in the future or a second ago.
fn taken(now: Instant, ago: i64) -> Instant {
    match u64::try_from(ago) {
        Ok(ago @ 0..=1_000_000) => now.checked_sub(Duration::from_micros(ago)).unwrap_or(now),
        _ => now,
    }
}

impl Shape {
    fn of(kind: u32, format: &Format) -> Self {
        let (found, size) = size_of(format);
        let (strides, planes, space, matrix, range) = if kind == MORE_PLANES {
            // SAFETY: the driver answered in the words it was asked in, and
            // they are whole numbers either way.
            let of = unsafe { &format.of.several };
            let stride = |at: usize| of.planes[at].stride as usize;
            (
                [stride(0), stride(1), stride(2)],
                usize::from(of.count).clamp(1, 3),
                of.space,
                u32::from(of.matrix),
                u32::from(of.range),
            )
        } else {
            // SAFETY: as above.
            let of = unsafe { &format.of.single };
            ([of.stride as usize, 0, 0], 1, of.space, of.matrix, of.range)
        };
        let wide = size.0 as usize;
        let least = if found == code(*b"YUYV") || found == code(*b"UYVY") {
            wide * 2
        } else {
            wide
        };
        Self {
            size,
            strides: [strides[0].max(least), strides[1], strides[2]],
            planes,
            colours: colours(space, matrix, range),
        }
    }

    /// Where the planes are in the buffers the driver filled.
    fn layout<'a>(&self, found: u32, [one, two, three]: [&'a [u8]; 3]) -> Option<Layout<'a>> {
        let [stride, second, third] = self.strides;
        let plane = |bytes: &'a [u8], stride: usize| Plane { bytes, stride };
        let high = self.size.1 as usize;
        // Where planes share a buffer, each begins right behind the one
        // before, and those of colour have half its lines.
        let behind = |lines: usize| one.get(stride.checked_mul(lines)?..);
        let found = found.to_le_bytes();
        Some(match &found {
            b"NV12" => Layout::Nv12([plane(one, stride), plane(behind(high)?, stride)]),
            b"NM12" => Layout::Nv12([plane(one, stride), plane(two, second)]),
            b"YU12" => {
                let (half, blue) = (stride / 2, behind(high)?);
                let red = blue.get(half * high.div_ceil(2)..)?;
                Layout::Yu12([plane(one, stride), plane(blue, half), plane(red, half)])
            }
            b"YM12" => Layout::Yu12([plane(one, stride), plane(two, second), plane(three, third)]),
            b"YUYV" => Layout::Yuyv(plane(one, stride)),
            b"UYVY" => Layout::Uyvy(plane(one, stride)),
            _ => return None,
        })
    }
}

/// What the numbers stand for, with the kernel's own rules for what a driver
/// leaves open (`V4L2_MAP_YCBCR_ENC_DEFAULT`, `V4L2_MAP_QUANTIZATION_DEFAULT`).
fn colours(space: u32, matrix: u32, range: u32) -> Colours {
    const REC709: u32 = 3;
    const JPEG: u32 = 7;
    const BT2020: u32 = 10;
    const DCI_P3: u32 = 12;
    Colours {
        matrix: match (matrix, space) {
            (2 | 4, _) | (0, REC709 | DCI_P3) => Matrix::Bt709,
            (6 | 7, _) | (0, BT2020) => Matrix::Bt2020,
            _ => Matrix::Bt601,
        },
        full: range == 1 || range == 0 && space == JPEG,
    }
}

#[cfg(test)]
mod vivid;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_that_cannot_be_is_now() {
        let now = Instant::now();
        assert_eq!(now - taken(now, 20_000), Duration::from_millis(20));
        assert_eq!(taken(now, 0), now);
        for wrong in [-1, 1_000_001, i64::MAX, i64::MIN] {
            assert_eq!(taken(now, wrong), now);
        }
    }

    #[test]
    fn what_a_driver_leaves_open_is_filled_in_as_the_kernel_says() {
        let all = [
            // A webcam: sRGB and nothing else.
            ((8, 0, 0), Matrix::Bt601, false),
            ((8, 0, 1), Matrix::Bt601, true),
            ((7, 0, 0), Matrix::Bt601, true),
            ((3, 0, 0), Matrix::Bt709, false),
            ((3, 1, 2), Matrix::Bt601, false),
            ((1, 2, 0), Matrix::Bt709, false),
            ((10, 0, 0), Matrix::Bt2020, false),
        ];
        for ((space, matrix, range), is, full) in all {
            assert_eq!(
                colours(space, matrix, range),
                Colours { matrix: is, full },
                "{space} {matrix} {range}"
            );
        }
    }

    #[test]
    fn planes_are_found_behind_one_another_and_never_beyond_the_end() {
        let shape = Shape {
            size: (4, 4),
            strides: [8, 0, 0],
            planes: 1,
            colours: colours(0, 0, 0),
        };
        let bytes: Vec<u8> = (0..48).collect();
        let Some(Layout::Yu12([y, u, v])) = shape.layout(code(*b"YU12"), [&bytes, &[], &[]]) else {
            panic!("no planes")
        };
        assert_eq!((y.bytes[0], u.bytes[0], v.bytes[0]), (0, 32, 40));
        assert_eq!((y.stride, u.stride, v.stride), (8, 4, 4));
        let Some(Layout::Nv12([_, colour])) = shape.layout(code(*b"NV12"), [&bytes, &[], &[]])
        else {
            panic!("no planes")
        };
        assert_eq!((colour.bytes[0], colour.stride), (32, 8));
        for cut in [b"YU12", b"NV12"] {
            assert!(shape.layout(code(*cut), [&bytes[..31], &[], &[]]).is_none());
        }
        assert!(shape.layout(code(*b"GREY"), [&bytes, &[], &[]]).is_none());
    }
}
