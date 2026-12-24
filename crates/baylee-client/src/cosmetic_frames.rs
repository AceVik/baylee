//! Desktop cosmetic loops. The client reads safe AVIF tables and accepts
//! bounded planes. The decoder is a child of this executable and receives
//! media bytes without a path, account or credential. The parent decides
//! the frame size and timing. A failed stream leaves the poster in place.

use std::io::{self, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
use std::thread;
use std::time::{Duration, Instant};

use baylee_avif::{Bounds, CosmeticTracks};
use baylee_worker::frame;

mod planes;
use planes::Layout;
pub(crate) use planes::Packed;

/// First, makes this executable the decoder ([`helper_if_asked`]).
pub const FLAG: &str = "--cosmetic-frames";
const NEXT: u8 = 1;
const MAX_ADVANCE: u8 = 8;
const MIN_HOLD: Duration = Duration::from_micros(33_333);
const DEADLINE: Duration = Duration::from_secs(10);

/// One full-sized frame, timed by the parent's safe reading of the track.
pub(crate) struct Frame {
    /// Y, U, V and optional alpha when `packed` is set, otherwise RGBA.
    pub(crate) data: Vec<u8>,
    pub(crate) packed: Option<Packed>,
    pub(crate) duration: Duration,
    recycle: mpsc::SyncSender<Vec<u8>>,
}

impl Drop for Frame {
    fn drop(&mut self) {
        // A single spare per stream. The renderer never waits for a
        // consumer, including during cancellation or device shutdown.
        let _ = self.recycle.try_send(std::mem::take(&mut self.data));
    }
}

#[cfg(test)]
impl Frame {
    pub(crate) fn synthetic(rgba: Vec<u8>, duration: Duration) -> Self {
        Self {
            data: rgba,
            packed: None,
            duration,
            recycle: mpsc::sync_channel(0).0,
        }
    }

    pub(crate) fn for_gpu(pixels: &baylee_avif::Frame) -> Self {
        let layout = Layout::new(pixels.width, pixels.height, pixels.alpha.is_some()).unwrap();
        let mut wire = Vec::new();
        layout.write(&mut wire, pixels).unwrap();
        let mut result = Self::synthetic(Vec::new(), Duration::ZERO);
        result.packed = Some(
            layout
                .read_packed(&mut wire.as_slice(), &mut result.data)
                .unwrap(),
        );
        result
    }
}

/// Dropping the stream wakes its watchdog, even during a blocked pipe read.
/// The UI thread never joins a worker or waits for the child.
pub(crate) struct Stream {
    frames: Mutex<mpsc::Receiver<Frame>>,
    _cancel: Cancel,
}

impl Stream {
    pub(crate) fn start(
        webp: Arc<[u8]>,
        width: u16,
        height: u16,
        gpu: Arc<AtomicBool>,
    ) -> Option<Self> {
        Layout::new(width.into(), height.into(), false)?;
        // A rendezvous holds exactly one ready frame in the sender. Until
        // the UI takes it, the decoder waits for the next command.
        let (send, frames) = mpsc::sync_channel(0);
        let (signal, events) = mpsc::channel();
        let cancel = Cancel(signal.clone());
        thread::Builder::new()
            .name("baylee-cosmetic-stream".into())
            .spawn(move || {
                let _ = run(&webp, width, height, &send, Cancel(signal), events, &gpu);
            })
            .ok()?;
        Some(Self {
            frames: Mutex::new(frames),
            _cancel: cancel,
        })
    }

    pub(crate) fn try_recv(&mut self) -> Result<Frame, mpsc::TryRecvError> {
        self.frames
            .get_mut()
            .map_err(|_| mpsc::TryRecvError::Disconnected)?
            .try_recv()
    }
}

struct Plan {
    layout: Layout,
    durations: Vec<Duration>,
}

// Keep bare AVIF support. A HEVC track stays inside its bounded envelope.
fn encoded(webp: &[u8]) -> Option<&[u8]> {
    match baylee_avif::cosmetic_tracks(webp)? {
        CosmeticTracks::Avif { avif, hevc: None } => Some(avif),
        _ => Some(webp),
    }
}

fn inspect(source: &[u8], width: u16, height: u16) -> Option<Plan> {
    let sequence = baylee_avif::cosmetic_sequence(source).ok()?;
    let track = sequence.colour;
    if track.width != u32::from(width)
        || track.height != u32::from(height)
        || track.samples.len() < 2
    {
        return None;
    }
    Some(Plan {
        layout: Layout::new(track.width, track.height, sequence.alpha.is_some())?,
        durations: track
            .samples
            .iter()
            .map(|sample| Duration::from_nanos(sample.duration_ns(track.timescale)))
            .collect(),
    })
}

enum Phase {
    Reading,
    Waiting,
    Stop,
}

/// One per owner. The UI can cancel a blocked read, and a failed reader
/// never leaves the watchdog waiting for a UI action.
struct Cancel(mpsc::Sender<Phase>);

impl Drop for Cancel {
    fn drop(&mut self) {
        let _ = self.0.send(Phase::Stop);
    }
}

/// Reap on every path, including a failure to allocate the watchdog thread.
struct Decoder(Child);

impl Drop for Decoder {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn watch(events: mpsc::Receiver<Phase>, deadline: Duration) {
    let mut reading = true;
    loop {
        let next = if reading {
            events.recv_timeout(deadline).ok()
        } else {
            events.recv().ok()
        };
        match next {
            Some(Phase::Reading) => reading = true,
            Some(Phase::Waiting) => reading = false,
            Some(Phase::Stop) | None => return,
        }
    }
}

fn run(
    webp: &[u8],
    width: u16,
    height: u16,
    send: &mpsc::SyncSender<Frame>,
    cancel: Cancel,
    events: mpsc::Receiver<Phase>,
    gpu: &AtomicBool,
) -> io::Result<()> {
    let source = encoded(webp).ok_or(io::ErrorKind::InvalidData)?;
    let plan = inspect(source, width, height).ok_or(io::ErrorKind::InvalidData)?;
    if events.try_recv().is_ok() {
        return Ok(());
    }
    let mut command = Command::new(std::env::current_exe()?);
    command
        .arg(FLAG)
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    if let Some(root) = std::env::var_os("SystemRoot") {
        command.env("SystemRoot", root);
    }
    let mut decoder = Decoder(command.spawn()?);
    let mut input = decoder.0.stdin.take().ok_or(io::ErrorKind::BrokenPipe)?;
    let mut output = decoder.0.stdout.take().ok_or(io::ErrorKind::BrokenPipe)?;
    thread::Builder::new()
        .name("baylee-cosmetic-watch".into())
        .spawn(move || {
            watch(events, DEADLINE);
            drop(decoder);
        })?;
    frame::write(&mut input, source, Bounds::COSMETIC.max_bytes)?;
    pump(&mut input, &mut output, &plan, send, &cancel, gpu)
}

/// The UI may present much more slowly than the source track. Decode all
/// reference frames, but send only the next useful texture across the pipe.
/// Bound the work per request and rebase after a long stall.
#[derive(Default)]
struct Cursor {
    index: usize,
    due: Duration,
}

impl Cursor {
    fn advance(&mut self, durations: &[Duration], elapsed: Duration, work: Duration) -> u8 {
        let next = |i: usize| (i + 1) % durations.len();
        let hold = |i: usize| durations[i].max(MIN_HOLD);
        // A slow renderer can skip ahead. A saturated decoder cannot:
        // asking for yet more samples would compound its delay with every
        // request. Rebase after one frame until a request fits again.
        let limit = if work >= hold(self.index) {
            NEXT
        } else {
            MAX_ADVANCE
        };
        self.due = self.due.saturating_add(hold(self.index));
        self.index = next(self.index);
        let mut count = NEXT;
        while elapsed >= self.due {
            if count == limit {
                self.due = elapsed;
                break;
            }
            self.due = self.due.saturating_add(hold(self.index));
            self.index = next(self.index);
            count += 1;
        }
        count
    }
}

fn pump(
    input: &mut impl Write,
    output: &mut impl Read,
    plan: &Plan,
    send: &mpsc::SyncSender<Frame>,
    cancel: &Cancel,
    gpu: &AtomicBool,
) -> io::Result<()> {
    let mut cursor = Cursor::default();
    let mut start = None;
    let mut count = NEXT;
    let mut pixels = baylee_avif::Frame::default();
    let (recycle, spare) = mpsc::sync_channel(1);
    loop {
        let duration = plan.durations[cursor.index];
        let requested = Instant::now();
        input.write_all(&[count])?;
        let mut data = spare.try_recv().unwrap_or_default();
        // A renderer change takes effect on the next sample. Packed frames
        // need only one bounded pipe read and no full-sized RGBA allocation.
        let packed = if gpu.load(Ordering::Relaxed) {
            Some(plan.layout.read_packed(output, &mut data)?)
        } else {
            plan.layout.read(output, &mut pixels)?;
            pixels.to_rgba(&mut data);
            None
        };
        let work = requested.elapsed();
        if cancel.0.send(Phase::Waiting).is_err()
            || send
                .send(Frame {
                    data,
                    packed,
                    duration,
                    recycle: recycle.clone(),
                })
                .is_err()
            || cancel.0.send(Phase::Reading).is_err()
        {
            break;
        }
        let elapsed = start.get_or_insert_with(Instant::now).elapsed();
        count = cursor.advance(&plan.durations, elapsed, work);
    }
    Ok(())
}

/// Dispatch before any client startup. An invalid helper invocation must
/// never fall through into the windowed client.
#[must_use]
pub fn helper_if_asked() -> bool {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() != Some(std::ffi::OsStr::new(FLAG)) {
        return false;
    }
    let ok =
        args.next().is_none() && serve(&mut io::stdin().lock(), &mut io::stdout().lock()).is_ok();
    std::process::exit(i32::from(!ok));
}

/// Child only. One bounded asset, then one command per frame.
fn serve(input: &mut impl Read, output: &mut impl Write) -> io::Result<()> {
    let bytes = frame::read(input, Bounds::COSMETIC.max_bytes)?;
    let mut player =
        baylee_avif::MotionPlayer::open_cosmetic(bytes).map_err(|_| io::ErrorKind::InvalidData)?;
    let track = &player.sequence().colour;
    let layout = Layout::new(track.width, track.height, player.sequence().alpha.is_some())
        .ok_or(io::ErrorKind::InvalidData)?;
    let mut decoded = baylee_avif::Frame::default();
    let mut command = [0];
    while input.read(&mut command)? != 0 {
        if !(NEXT..=MAX_ADVANCE).contains(&command[0]) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        for _ in NEXT..command[0] {
            player.discard().map_err(|_| io::ErrorKind::InvalidData)?;
        }
        player
            .advance(&mut decoded)
            .map_err(|_| io::ErrorKind::InvalidData)?;
        layout.write(output, &decoded)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
