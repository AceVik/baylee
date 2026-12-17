//! Desktop cosmetic loops. Only the safe AVIF table reader runs in the
//! client. The decoder runs as a child of this executable and sees only
//! the sequence, never a path, account or credential. The parent decides
//! the frame size and timing. A failed stream leaves the poster in place.

use std::io::{self, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use baylee_avif::{Bounds, Sequence};
use baylee_worker::frame;

const FLAG: &str = "--cosmetic-frames";
const NEXT: u8 = 1;
const MAX_ADVANCE: u8 = 8;
const MIN_HOLD: Duration = Duration::from_micros(33_333);
const DEADLINE: Duration = Duration::from_secs(10);

/// One full-sized frame, timed by the parent's safe reading of the track.
pub(crate) struct Frame {
    pub(crate) rgba: Vec<u8>,
    pub(crate) duration: Duration,
}

/// Dropping the stream wakes its watchdog, even during a blocked pipe read.
/// The UI thread never joins a worker or waits for the child.
pub(crate) struct Stream {
    frames: Mutex<mpsc::Receiver<Frame>>,
    _cancel: Cancel,
}

impl Stream {
    pub(crate) fn start(webp: Arc<[u8]>, width: u16, height: u16) -> Option<Self> {
        rgba_len(width.into(), height.into())?;
        // A rendezvous holds exactly one ready frame in the sender. Until
        // the UI takes it, the decoder waits for the next command.
        let (send, frames) = mpsc::sync_channel(0);
        let (signal, events) = mpsc::channel();
        let cancel = Cancel(signal.clone());
        thread::Builder::new()
            .name("baylee-cosmetic-stream".into())
            .spawn(move || {
                let _ = run(&webp, width, height, &send, Cancel(signal), events);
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

fn rgba_len(width: u32, height: u32) -> Option<usize> {
    if !Bounds::COSMETIC.contains_frame(width, height) {
        return None;
    }
    usize::try_from(width.checked_mul(height)?.checked_mul(4)?).ok()
}

struct Plan {
    bytes: usize,
    durations: Vec<Duration>,
}

fn inspect(avif: &[u8], width: u16, height: u16) -> Option<Plan> {
    let track = Sequence::read(avif, &Bounds::COSMETIC).ok()?.colour;
    if track.width != u32::from(width)
        || track.height != u32::from(height)
        || track.samples.len() < 2
    {
        return None;
    }
    Some(Plan {
        bytes: rgba_len(track.width, track.height)?,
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
) -> io::Result<()> {
    let avif = baylee_avif::cosmetic_loop(webp).ok_or(io::ErrorKind::InvalidData)?;
    let plan = inspect(avif, width, height).ok_or(io::ErrorKind::InvalidData)?;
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
    frame::write(&mut input, avif, Bounds::COSMETIC.max_bytes)?;
    pump(&mut input, &mut output, &plan, send, &cancel)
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
    fn advance(&mut self, durations: &[Duration], elapsed: Duration) -> u8 {
        let next = |i: usize| (i + 1) % durations.len();
        let hold = |i: usize| durations[i].max(MIN_HOLD);
        self.due = self.due.saturating_add(hold(self.index));
        self.index = next(self.index);
        let mut count = NEXT;
        while elapsed >= self.due {
            if count == MAX_ADVANCE {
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
) -> io::Result<()> {
    let mut cursor = Cursor::default();
    let mut start = None;
    let mut count = NEXT;
    loop {
        let duration = plan.durations[cursor.index];
        input.write_all(&[count])?;
        let rgba = frame::read(output, plan.bytes)?;
        if rgba.len() != plan.bytes {
            return Err(io::ErrorKind::InvalidData.into());
        }
        if cancel.0.send(Phase::Waiting).is_err()
            || send.send(Frame { rgba, duration }).is_err()
            || cancel.0.send(Phase::Reading).is_err()
        {
            break;
        }
        let elapsed = start.get_or_insert_with(Instant::now).elapsed();
        count = cursor.advance(&plan.durations, elapsed);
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

/// Child only. One length-bounded AVIF, then one command per frame.
fn serve(input: &mut impl Read, output: &mut impl Write) -> io::Result<()> {
    let bytes = frame::read(input, Bounds::COSMETIC.max_bytes)?;
    let mut player = baylee_avif::Player::open(Arc::from(bytes), &Bounds::COSMETIC, 1)
        .map_err(|_| io::ErrorKind::InvalidData)?;
    let track = &player.sequence().colour;
    let (width, height) = (track.width, track.height);
    let len = rgba_len(width, height).ok_or(io::ErrorKind::InvalidData)?;
    let mut decoded = baylee_avif::Frame::default();
    let mut rgba = Vec::with_capacity(len);
    let mut command = [0];
    while input.read(&mut command)? != 0 {
        if !(NEXT..=MAX_ADVANCE).contains(&command[0]) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        for _ in 0..command[0] {
            player
                .advance(&mut decoded)
                .map_err(|_| io::ErrorKind::InvalidData)?;
            if (decoded.width, decoded.height) != (width, height) {
                return Err(io::ErrorKind::InvalidData.into());
            }
        }
        decoded.to_rgba(&mut rgba);
        frame::write(output, &rgba, len)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
