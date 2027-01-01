//! Fetching a release archive: resumable, retried, and over several
//! connections when the server allows it.
//!
//! The archive is written into `<name>.part` beside where it will lie,
//! sized to the whole archive at once, and a record of how far each part of
//! it has got sits beside it as `<name>.part.json`. That record names the
//! release's own, stable download address (never the short-lived address of
//! the storage it redirects to), the tag, the asset and its size, and the
//! validators the server answered with (`ETag`, `Last-Modified`). A later
//! attempt for the same asset continues where the record says, asking with
//! `Range` and `If-Range`: a server that answers `206` with the expected
//! `Content-Range` sends only what is missing, and one that answers anything
//! else (the file changed, or ranges are not honoured) has the download
//! begin again from nothing. Nothing resumed is trusted for its own sake:
//! the archive's signature and checksum are checked over every byte before
//! it is unpacked (`check.rs`).
//!
//! **Several connections.** A large archive is cut into segments of
//! [`Tuning::segment`]. The first request asks for the first segment only;
//! a `206` whose `Content-Range` names the listed size proves the server
//! honours ranges, and [`Tuning::streams`] connections then share the
//! segments, each writing at its own offsets. A `200` instead (ranges not
//! honoured) is the whole archive in one answer, and it is read as one
//! stream: no request is spent on asking first. A few connections and
//! segments of several MiB are what GitHub's release storage, Cloudflare
//! and a plain nginx all serve without throttling.
//!
//! **Failures.** A connection that drops, stalls (no byte for
//! [`Tuning::stall`]), or is answered with `408`, `425`, `429` or a `5xx`,
//! is tried again from where its segment had got, after a pause that doubles
//! from [`Tuning::backoff`] up to fifteen seconds, with jitter, or as long as
//! a `Retry-After` asks (at most a minute); [`Tuning::attempts`] in a row
//! without a byte between them, and the download fails, keeping what has
//! arrived for the next attempt. Any other answer fails at once.
//!
//! **Pause, cancel, quit.** The [`Control`] the service shares with its
//! client is read between reads: a pause stops every connection and keeps
//! the part and its record, a cancel removes both. A client that stops
//! listening (it quit) is a pause, and so is a player who switches updates off
//! ([`Wanted::Off`]), except that no resume is waited for.
//!
//! **Space.** Before the first byte, the volume must have room for what is
//! still missing and a margin; a full disk is said as such rather than as
//! an I/O error half way through.
//!
//! **Manners.** While a game is on, [`Manners::Quiet`] keeps a download to
//! one connection and a gentle rate, and [`Manners::Yield`] stops it while
//! the game's own connection suffers. It hangs up rather than only ceasing to
//! read: what is not read goes on arriving until the system's own buffer is
//! full, which takes a slow line many seconds. Where the server gives no
//! ranges it can only cease to read. How long it stays away is the caller's
//! to say: the client doubles it each time the download was in the way again
//! at once. Each such time halves the rate,
//! and every minute without one gives an eighth of the full rate back: a line
//! that was in trouble once is not a slow line for the rest of the game.
//! [`Manners::Hold`] stops it for a moment and says nothing about the rate.
//! All of it reaches a download under way.
//!
//! Nothing here logs or returns an address or a header: a reason is a few
//! words (`HTTP 503`, `timed out`), so it can be shown and logged as it is.

use crate::check::Sink;
use crate::progress::{Meter, Retry, Stage, Transfer};
use crate::sign::Verifier;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::fs::{self, File};
use std::io::{self, Read as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

/// What the player wants of a download under way, and how much of the line
/// it may take, shared between the service's door and the threads that
/// download.
#[derive(Debug, Default)]
pub struct Control {
    wanted: AtomicU8,
    /// [`Manners`], by number.
    manners: AtomicU8,
    /// Whether one connection has to do, as the player last set it.
    single: AtomicBool,
    /// Whose turn it is while [`Manners::Quiet`] holds, over all connections
    /// together.
    turns: Mutex<Turns>,
}

/// The gentle rate and when the next bytes may be read.
#[derive(Debug, Default)]
struct Turns {
    next: Option<Instant>,
    /// Bytes a second below [`QUIET_RATE`], for a line that suffered.
    less: u64,
    /// Since when nothing suffered, or since the rate last went up.
    well: Option<Instant>,
}

impl Turns {
    fn rate(&self) -> u64 {
        QUIET_RATE - self.less
    }

    /// The game's connection suffered.
    fn suffered(&mut self) {
        self.less = QUIET_RATE - (self.rate() / 2).max(LEAST_RATE);
        self.well = None;
    }

    /// Gives a step of the rate back for every [`WELL_FOR`] without trouble.
    fn recover(&mut self, now: Instant) {
        if self.less == 0 {
            return;
        }
        let well = *self.well.get_or_insert(now);
        if now.saturating_duration_since(well) >= WELL_FOR {
            self.less = self.less.saturating_sub(STEP_RATE);
            self.well = Some(now);
        }
    }
}

/// How a download behaves towards everything else on the line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Manners {
    /// As fast as it comes: nobody is playing.
    #[default]
    Free,
    /// A game is on: one connection, at a gentle rate.
    Quiet,
    /// The game's own connection suffers: nothing is read until it is well.
    Yield,
    /// Nothing is read for a moment, while the line is measured without it.
    Hold,
}

/// Bytes a second at most while a game is on.
const QUIET_RATE: u64 = 1024 * 1024;
/// The least it is slowed to after the game's connection suffered.
const LEAST_RATE: u64 = 128 * 1024;
/// Bytes read at once while a game is on, so the pauses stay short.
const QUIET_READ: usize = 32 * 1024;

/// What a line that suffered gets back at once, and how long it has to be
/// well for that.
const STEP_RATE: u64 = QUIET_RATE / 8;
const WELL_FOR: Duration = Duration::from_mins(1);

/// What [`Control`] says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wanted {
    /// Carry on.
    Run,
    /// Stop, keeping what has arrived.
    Pause,
    /// Stop, and throw away what has arrived.
    Cancel,
    /// Stop, keeping what has arrived: updates were switched off.
    Off,
}

impl Control {
    /// Carry on (the default).
    pub fn run(&self) {
        self.wanted.store(0, Ordering::SeqCst);
    }

    /// Stop, keeping what has arrived.
    pub fn pause(&self) {
        self.wanted.store(1, Ordering::SeqCst);
    }

    /// Stop, and throw away what has arrived.
    pub fn cancel(&self) {
        self.wanted.store(2, Ordering::SeqCst);
    }

    /// What is wanted now.
    #[must_use]
    pub fn wanted(&self) -> Wanted {
        match self.wanted.load(Ordering::SeqCst) {
            1 => Wanted::Pause,
            2 => Wanted::Cancel,
            3 => Wanted::Off,
            _ => Wanted::Run,
        }
    }

    /// Updates were switched off (`off`) or on. A pause or a cancel is the
    /// player's word about one download, and stands.
    pub fn switch(&self, off: bool) {
        let (from, to) = if off { (0, 3) } else { (3, 0) };
        let _ = self
            .wanted
            .compare_exchange(from, to, Ordering::SeqCst, Ordering::SeqCst);
    }

    /// Whether a download may use several connections, one under way
    /// included.
    pub fn share(&self, parallel: bool) {
        self.single.store(!parallel, Ordering::SeqCst);
    }

    /// Whether only one connection may take what is left.
    fn alone(&self) -> bool {
        self.single.load(Ordering::SeqCst) || self.manners() != Manners::Free
    }

    /// How a download behaves from now on, one under way included.
    pub fn behave(&self, manners: Manners) {
        let before = self.manners.swap(manners as u8, Ordering::SeqCst);
        match manners {
            Manners::Free => *lock(&self.turns) = Turns::default(),
            Manners::Yield if before != Manners::Yield as u8 => lock(&self.turns).suffered(),
            _ => {}
        }
    }

    /// How a download behaves now.
    #[must_use]
    pub fn manners(&self) -> Manners {
        match self.manners.load(Ordering::SeqCst) {
            1 => Manners::Quiet,
            2 => Manners::Yield,
            3 => Manners::Hold,
            _ => Manners::Free,
        }
    }

    /// Takes a turn at the line for up to `want` bytes: how many to read
    /// now, or how long to wait before asking again.
    fn turn(&self, want: usize, now: Instant) -> Result<usize, Duration> {
        match self.manners() {
            Manners::Free => Ok(want),
            Manners::Yield | Manners::Hold => Err(TICK),
            Manners::Quiet => {
                let mut turns = lock(&self.turns);
                turns.recover(now);
                if let Some(at) = turns.next.filter(|at| *at > now) {
                    return Err((at - now).min(TICK));
                }
                let bytes = want.min(QUIET_READ);
                let pause = bytes as u64 * 1_000_000_000 / turns.rate();
                turns.next = Some(now + Duration::from_nanos(pause));
                Ok(bytes)
            }
        }
    }
}

/// How downloads are made. [`Tuning::default`] is what a client uses; a
/// test shortens the pauses and the stall.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tuning {
    /// Connections that share one archive at most. 1: one stream.
    pub streams: usize,
    /// The smallest archive shared between connections.
    pub parallel_min: u64,
    /// The size of one segment.
    pub segment: u64,
    /// Attempts a connection gets in a row without a byte arriving.
    pub attempts: u32,
    /// The first pause before trying again; it doubles each time.
    pub backoff: Duration,
    /// The longest a read may wait for a byte before the connection counts
    /// as stalled.
    pub stall: Duration,
    /// The longest the list of releases may take in all: it is small, and a
    /// line that only drips must not keep the next look from coming.
    pub list_within: Duration,
}

impl Tuning {
    /// The most connections [`Tuning::streams`] is allowed: more gains
    /// nothing against one server and looks like abuse to its limits.
    pub const MAX_STREAMS: usize = 6;
}

impl Default for Tuning {
    fn default() -> Self {
        Self {
            streams: 4,
            parallel_min: 16 * 1024 * 1024,
            segment: 8 * 1024 * 1024,
            attempts: 6,
            backoff: Duration::from_millis(500),
            stall: Duration::from_secs(30),
            list_within: Duration::from_mins(2),
        }
    }
}

/// The longest pause a `Retry-After` is obeyed for.
const MOST_RETRY_AFTER: Duration = Duration::from_secs(60);
/// The longest pause of the doubling backoff.
const MOST_BACKOFF: Duration = Duration::from_secs(15);
/// Room kept free on the volume beyond the download itself.
pub(crate) const SPACE_MARGIN: u64 = 64 * 1024 * 1024;
/// Bytes read from a connection at once.
const READ: usize = 256 * 1024;
/// How often the reporting thread looks at the connections.
const TICK: Duration = Duration::from_millis(100);
/// How often the record of a download in progress is written.
const PERSIST: Duration = Duration::from_secs(2);
/// The record's format.
const RECORD_VERSION: u32 = 1;
/// How often a download may begin again from nothing in one attempt (the
/// file changed on the server, or it stopped honouring ranges).
const RESTARTS: u32 = 2;

/// One archive to fetch.
pub(crate) struct Job<'a> {
    pub agent: &'a ureq::Agent,
    pub user_agent: &'a str,
    /// The release's own download address: stable, and what the record
    /// keeps.
    pub url: &'a str,
    pub size: u64,
    pub tag: &'a str,
    pub asset: &'a str,
    /// Where the whole archive goes; the part and its record lie beside it.
    pub to: &'a Path,
    pub tuning: Tuning,
    pub control: &'a Control,
    /// Fed every byte in order when the download can manage it (one fresh
    /// stream); else the archive is read once more after it is whole.
    pub verifier: Option<Verifier>,
}

/// Why a download stopped before it was whole.
#[derive(Debug)]
pub(crate) enum Failed {
    /// The player paused it; what arrived is kept.
    Paused {
        /// Bytes on disk.
        received: u64,
    },
    /// The player cancelled it; what arrived is gone.
    Cancelled,
    /// The player switched updates off; what arrived is kept.
    Off,
    /// Nobody listens any more (the client quit); what arrived is kept.
    NobodyListens,
    /// The volume has no room for it.
    NoSpace {
        /// Bytes it needs free.
        need: u64,
        /// Bytes it has.
        free: u64,
    },
    /// It failed: a reason in a few words.
    Io(io::Error),
}

impl From<io::Error> for Failed {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}

/// A whole archive.
pub(crate) struct Fetched {
    /// The verifier, fed every byte in order, when the download could.
    pub verifier: Option<Verifier>,
}

/// The part file's path for an archive at `to`.
pub(crate) fn part_of(to: &Path) -> PathBuf {
    let mut name = to.file_name().unwrap_or_default().to_os_string();
    name.push(".part");
    to.with_file_name(name)
}

/// The record's path for an archive at `to`.
pub(crate) fn record_of(to: &Path) -> PathBuf {
    let mut name = to.file_name().unwrap_or_default().to_os_string();
    name.push(".part.json");
    to.with_file_name(name)
}

/// How far one download has got, beside its part.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Record {
    v: u32,
    url: String,
    tag: String,
    asset: String,
    size: u64,
    #[serde(default)]
    etag: Option<String>,
    #[serde(default)]
    last_modified: Option<String>,
    segments: Vec<Segment>,
}

/// A range of the archive, `[start, end)`, and how much of it from its
/// start is on disk.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Segment {
    start: u64,
    end: u64,
    done: u64,
}

impl Record {
    /// Whether it describes `job`'s archive, its segments covering it end
    /// to end.
    fn fits(&self, job: &Job<'_>) -> bool {
        let mut at = 0;
        let whole = self.segments.iter().all(|seg| {
            let ok = seg.start == at && seg.end > seg.start && seg.done <= seg.end - seg.start;
            at = seg.end;
            ok
        });
        self.v == RECORD_VERSION
            && self.url == job.url
            && self.tag == job.tag
            && self.asset == job.asset
            && self.size == job.size
            && whole
            && at == job.size
    }

    fn done(&self) -> u64 {
        self.segments.iter().map(|seg| seg.done).sum()
    }
}

/// Bytes free for this user on the volume holding `dir`, when the system
/// says.
pub(crate) fn free_space(dir: &Path) -> Option<u64> {
    #[cfg(unix)]
    {
        rustix::fs::statvfs(dir)
            .ok()
            .map(|vfs| vfs.f_bavail.saturating_mul(vfs.f_frsize))
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt as _;
        use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
        let wide: Vec<u16> = dir.as_os_str().encode_wide().chain([0]).collect();
        let mut free = 0u64;
        // SAFETY: `wide` is a NUL-terminated UTF-16 path that outlives the
        // call; `free` is a valid `u64` to write; the two other outputs are
        // optional and passed as null, which the API allows.
        let ok = unsafe {
            GetDiskFreeSpaceExW(
                wide.as_ptr(),
                &raw mut free,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        (ok != 0).then_some(free)
    }
}

/// Refuses when the volume holding `dir` has less than `need` and the
/// margin free. A system that will not say is not refused.
fn room_for(dir: &Path, need: u64) -> Result<(), Failed> {
    room_among(free_space(dir), need)
}

/// [`room_for`] on a volume with `free` bytes, when it says.
pub(crate) fn room_among(free: Option<u64>, need: u64) -> Result<(), Failed> {
    let need = need.saturating_add(SPACE_MARGIN);
    match free {
        Some(free) if free < need => Err(Failed::NoSpace { need, free }),
        _ => Ok(()),
    }
}

/// Writes all of `buf` at `at`, from any thread.
fn write_all_at(file: &File, buf: &[u8], at: u64) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::FileExt as _;
        file.write_all_at(buf, at)
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::FileExt as _;
        let (mut buf, mut at) = (buf, at);
        while !buf.is_empty() {
            let n = file.seek_write(buf, at)?;
            if n == 0 {
                return Err(io::ErrorKind::WriteZero.into());
            }
            buf = &buf[n..];
            at += n as u64;
        }
        Ok(())
    }
}

/// Fetches `job`'s archive to `job.to`, saying into `report` how far it
/// has got.
pub(crate) fn fetch(mut job: Job<'_>, report: Sink<'_>) -> Result<Fetched, Failed> {
    let mut restarts = 0;
    let mut streams = if job.control.single.load(Ordering::SeqCst) {
        1
    } else {
        job.tuning.streams.clamp(1, Tuning::MAX_STREAMS)
    };
    loop {
        match attempt(&mut job, streams, report) {
            Err(Attempted::Restart) if restarts < RESTARTS => {
                restarts += 1;
                // The server changed its mind about ranges or the file: one
                // stream, from nothing.
                streams = 1;
                job.verifier = None;
                discard(job.to);
            }
            Err(Attempted::Restart) => {
                discard(job.to);
                return Err(Failed::Io(io::Error::other(
                    "the server kept changing the file during the download",
                )));
            }
            Err(Attempted::Failed(failed)) => return Err(failed),
            Ok(fetched) => return Ok(fetched),
        }
    }
}

/// Removes the part and its record of an archive at `to`.
pub(crate) fn discard(to: &Path) {
    let _ = fs::remove_file(part_of(to));
    let _ = fs::remove_file(record_of(to));
}

enum Attempted {
    /// Begin again from nothing.
    Restart,
    Failed(Failed),
}

impl From<Failed> for Attempted {
    fn from(failed: Failed) -> Self {
        Self::Failed(failed)
    }
}

impl From<io::Error> for Attempted {
    fn from(err: io::Error) -> Self {
        Self::Failed(Failed::Io(err))
    }
}

/// What a connection's answer meant for its segment.
enum Answer {
    /// Read the body into the segment from here up to (excluding) `end`.
    Read {
        response: ureq::http::Response<ureq::Body>,
        from: u64,
        end: u64,
    },
    /// Try again after a pause (`Retry-After`, when given).
    Again(String, Option<Duration>),
    /// The file is not the one being resumed: begin again.
    Changed,
    /// Give up.
    Fatal(io::Error),
}

/// Everything the connections share.
struct Shared<'a> {
    job: &'a Job<'a>,
    file: File,
    segments: Vec<Segment>,
    done: Vec<AtomicU64>,
    queue: Mutex<VecDeque<usize>>,
    /// The `ETag` and `Last-Modified` the server answered with.
    validators: Mutex<(Option<String>, Option<String>)>,
    /// One fresh stream that may read the whole archive in a `200`.
    whole: bool,
    verifier: Mutex<Option<Verifier>>,
    stop: AtomicBool,
    restart: AtomicBool,
    error: Mutex<Option<io::Error>>,
    retries: AtomicU32,
    /// Retries not yet reported, oldest first.
    retry: Mutex<Vec<Retry>>,
    /// Connections reading now.
    reading: AtomicU8,
    /// Connection threads still running.
    alive: AtomicUsize,
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

type Response = ureq::http::Response<ureq::Body>;

fn header(response: &Response, name: &str) -> Option<String> {
    response
        .headers()
        .get(name)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned)
}

impl Shared<'_> {
    fn stopping(&self) -> bool {
        self.stop.load(Ordering::SeqCst) || self.job.control.wanted() != Wanted::Run
    }

    fn received(&self) -> u64 {
        self.done.iter().map(|d| d.load(Ordering::SeqCst)).sum()
    }

    fn fail(&self, err: io::Error) {
        lock(&self.error).get_or_insert(err);
        self.stop.store(true, Ordering::SeqCst);
    }

    /// The record of how far it has got, to write beside the part.
    fn record(&self) -> Record {
        let (etag, last_modified) = lock(&self.validators).clone();
        Record {
            v: RECORD_VERSION,
            url: self.job.url.to_owned(),
            tag: self.job.tag.to_owned(),
            asset: self.job.asset.to_owned(),
            size: self.job.size,
            etag,
            last_modified,
            segments: self
                .segments
                .iter()
                .zip(&self.done)
                .map(|(seg, done)| Segment {
                    done: done.load(Ordering::SeqCst),
                    ..*seg
                })
                .collect(),
        }
    }

    /// A request for `[from, end)`, once the game's connection is well.
    fn request(&self, from: u64, end: u64) -> Result<Response, (String, bool)> {
        let job = self.job;
        while matches!(job.control.manners(), Manners::Yield | Manners::Hold) && !self.stopping() {
            std::thread::sleep(TICK);
        }
        let mut request = job
            .agent
            .get(job.url)
            .header("User-Agent", job.user_agent)
            .header("Accept", "application/octet-stream")
            // Bytes as stored: a compressed answer would not be the
            // archive's bytes at the archive's offsets.
            .header("Accept-Encoding", "identity");
        if !(self.whole && from == 0 && end == job.size) {
            request = request.header("Range", format!("bytes={from}-{}", end - 1));
            let validator = {
                let (etag, modified) = &*lock(&self.validators);
                etag.clone()
                    .filter(|tag| !tag.starts_with("W/"))
                    .or_else(|| modified.clone())
            };
            if let Some(validator) = validator {
                request = request.header("If-Range", validator);
            }
        }
        request.call().map_err(|err| describe(&err))
    }

    /// What `response` to a request for `[from, end)` of segment `at` means.
    fn answer(&self, response: Response, at: usize, from: u64, end: u64) -> Answer {
        let size = self.job.size;
        let status = response.status().as_u16();
        if matches!(status, 200 | 206) {
            let mut validators = lock(&self.validators);
            if validators.0.is_none() && validators.1.is_none() {
                *validators = (
                    header(&response, "etag"),
                    header(&response, "last-modified"),
                );
            }
        }
        match status {
            206 => match header(&response, "content-range")
                .as_deref()
                .and_then(content_range)
            {
                Some((first, last, total))
                    if first == from
                        && last < end
                        && last >= first
                        && total.is_none_or(|t| t == size) =>
                {
                    Answer::Read {
                        response,
                        from,
                        end: last + 1,
                    }
                }
                _ => Answer::Changed,
            },
            200 => {
                let listed =
                    header(&response, "content-length").and_then(|v| v.trim().parse::<u64>().ok());
                if let Some(listed) = listed.filter(|len| *len != size) {
                    return Answer::Fatal(io::Error::other(format!(
                        "{listed} bytes where the release lists {size}"
                    )));
                }
                if self.segments.len() == 1 {
                    // The whole archive from its first byte: whatever was
                    // on disk is overwritten, and no longer in order.
                    if from > 0 {
                        self.done[at].store(0, Ordering::SeqCst);
                        *lock(&self.verifier) = None;
                    }
                    Answer::Read {
                        response,
                        from: 0,
                        end: size,
                    }
                } else {
                    Answer::Changed
                }
            }
            416 => Answer::Changed,
            408 | 425 | 429 | 500 | 502 | 503 | 504 => Answer::Again(
                format!("HTTP {status}"),
                header(&response, "retry-after")
                    .and_then(|v| v.trim().parse::<u64>().ok())
                    .map(Duration::from_secs),
            ),
            code => Answer::Fatal(io::Error::other(format!("HTTP {code}"))),
        }
    }

    /// Reads `response` into `[from, end)` of segment `at`. `Ok` once the
    /// range is whole.
    fn pump(
        &self,
        response: Response,
        at: usize,
        from: u64,
        end: u64,
        buf: &mut [u8],
    ) -> Result<(), Pumped> {
        let resumes = response.status().as_u16() == 206
            || header(&response, "accept-ranges").as_deref() == Some("bytes");
        let mut reader = response.into_body().into_reader();
        let mut pos = from;
        let start = self.segments[at].start;
        self.reading.fetch_add(1, Ordering::SeqCst);
        let result = loop {
            if pos >= end {
                break Ok(());
            }
            if self.stopping() {
                break Err(Pumped::Stopped);
            }
            if resumes && self.job.control.manners() == Manners::Yield {
                break Err(Pumped::Yielded);
            }
            let want = usize::try_from(end - pos)
                .unwrap_or(usize::MAX)
                .min(buf.len());
            let want = match self.job.control.turn(want, Instant::now()) {
                Ok(want) => want,
                Err(wait) => {
                    std::thread::sleep(wait);
                    continue;
                }
            };
            let n = match reader.read(&mut buf[..want]) {
                Ok(0) => break Err(Pumped::Dropped("the connection closed early".into())),
                Ok(n) => n,
                Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
                Err(err) => break Err(Pumped::Dropped(io_reason(&err))),
            };
            if let Err(err) = write_all_at(&self.file, &buf[..n], pos) {
                break Err(Pumped::Disk(err));
            }
            if let Some(verifier) = lock(&self.verifier).as_mut() {
                verifier.update(&buf[..n]);
            }
            pos += n as u64;
            self.done[at].store(pos - start, Ordering::SeqCst);
        };
        self.reading.fetch_sub(1, Ordering::SeqCst);
        result
    }

    /// Notes a retry for the reporting thread and waits it out; `false`
    /// when the download stops meanwhile.
    fn wait_to_retry(&self, attempt: u32, of: u32, why: String, after: Option<Duration>) -> bool {
        let wait = pause(self.job.tuning.backoff, attempt, after);
        self.retries.fetch_add(1, Ordering::SeqCst);
        lock(&self.retry).push(Retry {
            attempt,
            of,
            wait_secs: wait.as_millis().div_ceil(1000) as u64,
            why,
        });
        let until = Instant::now() + wait;
        while Instant::now() < until {
            if self.stopping() {
                return false;
            }
            std::thread::sleep(TICK.min(until.saturating_duration_since(Instant::now())));
        }
        !self.stopping()
    }

    /// Fetches what is missing of segment `at`, first reading `first` if
    /// given (the answer that proved ranges work).
    fn segment(&self, at: usize, mut first: Option<Response>, buf: &mut [u8]) {
        let seg = self.segments[at];
        let attempts = self.job.tuning.attempts.max(1);
        let mut attempt = 1;
        loop {
            if self.stopping() {
                return;
            }
            let from = seg.start + self.done[at].load(Ordering::SeqCst);
            if from >= seg.end {
                return;
            }
            let answer = match first.take() {
                Some(response) => self.answer(response, at, from, seg.end),
                None => match self.request(from, seg.end) {
                    Ok(response) => self.answer(response, at, from, seg.end),
                    Err((why, true)) => Answer::Again(why, None),
                    Err((why, false)) => Answer::Fatal(io::Error::other(why)),
                },
            };
            let (why, after) = match answer {
                Answer::Read {
                    response,
                    from,
                    end,
                } => {
                    match self.pump(response, at, from, end, buf) {
                        // The range is whole; the loop sees whether the
                        // segment is.
                        Ok(()) => continue,
                        // Nothing failed: the next request waits its turn.
                        Err(Pumped::Yielded) => {
                            attempt = 1;
                            continue;
                        }
                        Err(Pumped::Stopped) => return,
                        Err(Pumped::Disk(err)) => return self.fail(err),
                        Err(Pumped::Dropped(why)) => {
                            if seg.start + self.done[at].load(Ordering::SeqCst) > from {
                                // Bytes arrived: a fresh run of attempts.
                                attempt = 1;
                            }
                            (why, None)
                        }
                    }
                }
                Answer::Again(why, after) => (why, after),
                Answer::Changed => {
                    self.restart.store(true, Ordering::SeqCst);
                    self.stop.store(true, Ordering::SeqCst);
                    return;
                }
                Answer::Fatal(err) => return self.fail(err),
            };
            attempt += 1;
            if attempt > attempts {
                return self.fail(io::Error::other(format!("{why} (tried {attempts} times)")));
            }
            if !self.wait_to_retry(attempt, attempts, why, after) {
                return;
            }
        }
    }

    /// The connection numbered `nth`: segments from the queue until none is
    /// left. While a game is on, or once the player wants only one, only the
    /// first takes another.
    fn connection(&self, nth: usize, mut first: Option<(usize, Response)>) {
        crate::aside::step_aside();
        let mut buf = vec![0u8; READ];
        loop {
            if self.stopping() {
                break;
            }
            if nth > 0 && self.job.control.alone() && !lock(&self.queue).is_empty() {
                std::thread::sleep(TICK);
                continue;
            }
            let (at, response) = match first.take() {
                Some((at, response)) => (at, Some(response)),
                None => match lock(&self.queue).pop_front() {
                    Some(at) => (at, None),
                    None => break,
                },
            };
            self.segment(at, response, &mut buf);
        }
        self.alive.fetch_sub(1, Ordering::SeqCst);
    }

    /// The first request of a fresh download of several segments: the
    /// first segment alone. A `206` keeps the segments; a `200` makes the
    /// download one stream reading the whole answer in order.
    fn probe(
        &mut self,
        spare: &mut Option<Verifier>,
        report: Sink<'_>,
        listening: &mut bool,
    ) -> Result<Option<Response>, Attempted> {
        let end = self.segments[0].end;
        let attempts = self.job.tuning.attempts.max(1);
        let mut attempt = 1;
        loop {
            if self.stopping() || !*listening {
                return Ok(None);
            }
            let answer = match self.request(0, end) {
                Ok(response) if response.status().as_u16() == 200 => {
                    // No ranges: one stream reads it all, in order.
                    self.segments = vec![Segment {
                        start: 0,
                        end: self.job.size,
                        done: 0,
                    }];
                    self.done = vec![AtomicU64::new(0)];
                    self.whole = true;
                    *lock(&self.verifier) = spare.take();
                    self.answer(response, 0, 0, self.job.size)
                }
                Ok(response) => self.answer(response, 0, 0, end),
                Err((why, true)) => Answer::Again(why, None),
                Err((why, false)) => Answer::Fatal(io::Error::other(why)),
            };
            match answer {
                Answer::Read { response, .. } => return Ok(Some(response)),
                Answer::Changed => return Err(Attempted::Restart),
                Answer::Fatal(err) => return Err(Failed::Io(err).into()),
                Answer::Again(why, after) => {
                    attempt += 1;
                    if attempt > attempts {
                        return Err(Failed::Io(io::Error::other(format!(
                            "{why} (tried {attempts} times)"
                        )))
                        .into());
                    }
                    let wait = pause(self.job.tuning.backoff, attempt, after);
                    self.retries.fetch_add(1, Ordering::SeqCst);
                    *listening = report(Stage::Retrying(Retry {
                        attempt,
                        of: attempts,
                        wait_secs: wait.as_millis().div_ceil(1000) as u64,
                        why,
                    }));
                    let until = Instant::now() + wait;
                    while *listening && !self.stopping() && Instant::now() < until {
                        std::thread::sleep(
                            TICK.min(until.saturating_duration_since(Instant::now())),
                        );
                    }
                }
            }
        }
    }
}

enum Pumped {
    Stopped,
    /// The connection was given up for the game's ([`Manners::Yield`]).
    Yielded,
    Disk(io::Error),
    Dropped(String),
}

/// The record a fresh download starts from: segments when it may be shared
/// between connections, else one.
fn fresh_record(job: &Job<'_>, parallel: bool) -> Record {
    let segments = if parallel {
        let mut segments = Vec::new();
        let mut start = 0;
        while start < job.size {
            let end = start.saturating_add(job.tuning.segment).min(job.size);
            segments.push(Segment {
                start,
                end,
                done: 0,
            });
            start = end;
        }
        segments
    } else {
        vec![Segment {
            start: 0,
            end: job.size,
            done: 0,
        }]
    };
    Record {
        v: RECORD_VERSION,
        url: job.url.to_owned(),
        tag: job.tag.to_owned(),
        asset: job.asset.to_owned(),
        size: job.size,
        etag: None,
        last_modified: None,
        segments,
    }
}

/// One attempt at the whole archive, `streams` connections at most.
#[allow(clippy::too_many_lines)] // one attempt, start to end, in order
fn attempt(job: &mut Job<'_>, streams: usize, report: Sink<'_>) -> Result<Fetched, Attempted> {
    let part = part_of(job.to);
    let record_path = record_of(job.to);
    let dir = job.to.parent().unwrap_or(Path::new(".")).to_path_buf();
    let resumed = crate::apply::read_json::<Record>(&record_path)
        .filter(|record| record.fits(job))
        .filter(|_| fs::metadata(&part).is_ok_and(|meta| meta.len() == job.size));
    let fresh = resumed.is_none();
    let parallel = streams > 1 && job.size >= job.tuning.parallel_min && job.tuning.segment > 0;
    let record = if let Some(record) = resumed {
        record
    } else {
        discard(job.to);
        fresh_record(job, parallel)
    };
    let already = record.done().min(job.size);
    room_for(&dir, job.size - already)?;
    let mut spare = job.verifier.take();
    if job.size == 0 {
        fs::write(job.to, b"")?;
        let _ = fs::remove_file(&record_path);
        return Ok(Fetched { verifier: spare });
    }
    let file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&part)?;
    if fresh {
        file.set_len(job.size)?;
    }
    // In order only when one stream fetches from the first byte.
    let in_order = fresh && record.segments.len() == 1;
    let job: &Job<'_> = job;
    let mut shared = Shared {
        job,
        file,
        done: record
            .segments
            .iter()
            .map(|s| AtomicU64::new(s.done))
            .collect(),
        segments: record.segments.clone(),
        queue: Mutex::new(VecDeque::new()),
        validators: Mutex::new((record.etag.clone(), record.last_modified.clone())),
        whole: in_order,
        verifier: Mutex::new(if in_order { spare.take() } else { None }),
        stop: AtomicBool::new(false),
        restart: AtomicBool::new(false),
        error: Mutex::new(None),
        retries: AtomicU32::new(0),
        retry: Mutex::new(Vec::new()),
        reading: AtomicU8::new(0),
        alive: AtomicUsize::new(0),
    };
    let began = Instant::now();
    let mut meter = Meter::resuming(job.size, already);
    let opening = meter
        .feed(Duration::ZERO, already)
        .unwrap_or_else(|| Transfer::new(already, job.size));
    let mut listening = report(Stage::Downloading(opening));

    // The first answer decides how many connections there are.
    let first = if fresh && shared.segments.len() > 1 {
        shared.probe(&mut spare, report, &mut listening)?
    } else {
        None
    };
    {
        let skip = usize::from(first.is_some());
        let left: Vec<usize> = (skip..shared.segments.len())
            .filter(|&at| {
                let seg = shared.segments[at];
                seg.start + shared.done[at].load(Ordering::SeqCst) < seg.end
            })
            .collect();
        lock(&shared.queue).extend(left);
    }
    let pending = lock(&shared.queue).len() + usize::from(first.is_some());
    let connections = streams.min(pending);
    let mut persisted = Instant::now();
    if listening && !shared.stopping() && connections > 0 {
        shared.alive.store(connections, Ordering::SeqCst);
        let shared = &shared;
        std::thread::scope(|scope| {
            let mut first = first.map(|response| (0, response));
            for nth in 0..connections {
                let mine = first.take();
                scope.spawn(move || shared.connection(nth, mine));
            }
            loop {
                std::thread::sleep(TICK);
                meter.set_streams(shared.reading.load(Ordering::SeqCst));
                meter.set_retries(shared.retries.load(Ordering::SeqCst));
                let retries: Vec<Retry> = lock(&shared.retry).drain(..).collect();
                for retry in retries {
                    if listening {
                        listening = report(Stage::Retrying(retry));
                    }
                }
                if let Some(reading) = meter.feed(began.elapsed(), shared.received())
                    && listening
                {
                    listening = report(Stage::Downloading(reading));
                }
                if !listening {
                    shared.stop.store(true, Ordering::SeqCst);
                }
                if persisted.elapsed() >= PERSIST {
                    persisted = Instant::now();
                    let _ = shared.file.sync_data();
                    let _ = crate::apply::write_json(&record_path, &shared.record());
                }
                if shared.alive.load(Ordering::SeqCst) == 0 {
                    break;
                }
            }
        });
    }
    let received = shared.received();
    let keep = |shared: &Shared<'_>| {
        let _ = shared.file.sync_data();
        let _ = crate::apply::write_json(&record_path, &shared.record());
    };
    if shared.restart.load(Ordering::SeqCst) {
        return Err(Attempted::Restart);
    }
    match job.control.wanted() {
        Wanted::Cancel => {
            drop(shared);
            discard(job.to);
            return Err(Failed::Cancelled.into());
        }
        Wanted::Pause => {
            keep(&shared);
            return Err(Failed::Paused { received }.into());
        }
        Wanted::Off => {
            keep(&shared);
            return Err(Failed::Off.into());
        }
        Wanted::Run => {}
    }
    if !listening {
        keep(&shared);
        return Err(Failed::NobodyListens.into());
    }
    if let Some(err) = lock(&shared.error).take() {
        keep(&shared);
        return Err(Failed::Io(err).into());
    }
    if received != job.size {
        keep(&shared);
        return Err(Failed::Io(io::Error::other(format!(
            "{received} bytes where the release lists {}",
            job.size
        )))
        .into());
    }
    meter.set_streams(0);
    if let Some(reading) = meter.feed(began.elapsed(), received) {
        let _ = report(Stage::Downloading(reading));
    }
    shared.file.sync_all()?;
    let verifier = shared
        .verifier
        .into_inner()
        .unwrap_or_else(PoisonError::into_inner);
    drop(shared.file);
    fs::rename(&part, job.to)?;
    let _ = fs::remove_file(&record_path);
    crate::apply::sync_dir(&dir);
    Ok(Fetched { verifier })
}

/// `Content-Range: bytes <first>-<last>/<total or *>`.
fn content_range(value: &str) -> Option<(u64, u64, Option<u64>)> {
    let rest = value.trim().strip_prefix("bytes")?.trim_start();
    let (range, total) = rest.split_once('/')?;
    let (first, last) = range.trim().split_once('-')?;
    let total = match total.trim() {
        "*" => None,
        text => Some(text.parse().ok()?),
    };
    Some((first.trim().parse().ok()?, last.trim().parse().ok()?, total))
}

/// The pause before attempt `attempt` (from 2): a `Retry-After` when the
/// server gave one (at most a minute), else `base` doubled per attempt up
/// to fifteen seconds, with between half and all of it taken at random so
/// that clients do not come back in step.
fn pause(base: Duration, attempt: u32, after: Option<Duration>) -> Duration {
    if let Some(after) = after {
        return after.min(MOST_RETRY_AFTER);
    }
    let doubled = base
        .saturating_mul(1 << attempt.saturating_sub(2).min(16))
        .min(MOST_BACKOFF);
    doubled.mul_f64(0.5 + 0.5 * crate::pace::chance())
}

/// A failed connection in a few words, and whether trying again may help.
/// Never the address or a header: those can carry a storage token.
fn describe(err: &ureq::Error) -> (String, bool) {
    match err {
        ureq::Error::Timeout(_) => ("timed out".into(), true),
        ureq::Error::Io(err) => (io_reason(err), true),
        ureq::Error::HostNotFound => ("host not found".into(), true),
        ureq::Error::ConnectionFailed => ("connection failed".into(), true),
        ureq::Error::Tls(why) => (format!("TLS: {why}"), true),
        ureq::Error::Protocol(_) => ("protocol error".into(), true),
        ureq::Error::RedirectFailed => ("redirect failed".into(), true),
        ureq::Error::TooManyRedirects => ("too many redirects".into(), false),
        ureq::Error::BadUri(_) => ("bad address".into(), false),
        ureq::Error::StatusCode(code) => (format!("HTTP {code}"), (500..600).contains(code)),
        _ => ("request failed".into(), false),
    }
}

/// An I/O error in a few words: its kind, never its message.
fn io_reason(err: &io::Error) -> String {
    if let Some(inner) = err.get_ref().and_then(|e| e.downcast_ref::<ureq::Error>()) {
        return match inner {
            ureq::Error::Timeout(_) => "stalled: no data arrived".into(),
            other => describe(other).0,
        };
    }
    match err.kind() {
        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => "stalled: no data arrived".into(),
        io::ErrorKind::UnexpectedEof => "the connection closed early".into(),
        kind => kind.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_content_range_is_read_as_servers_write_it() {
        assert_eq!(content_range("bytes 0-99/1000"), Some((0, 99, Some(1000))));
        assert_eq!(content_range("bytes 100-199/*"), Some((100, 199, None)));
        assert_eq!(content_range(" bytes  5-5/6 "), Some((5, 5, Some(6))));
        assert_eq!(content_range("items 0-1/2"), None);
        assert_eq!(content_range("bytes */1000"), None);
    }

    /// The pause doubles, is capped, keeps at least half of itself, and a
    /// `Retry-After` wins up to a minute.
    #[test]
    fn the_pause_doubles_with_jitter_and_obeys_retry_after() {
        let base = Duration::from_millis(500);
        for attempt in 2..10 {
            let full = base.saturating_mul(1 << (attempt - 2)).min(MOST_BACKOFF);
            let wait = pause(base, attempt, None);
            assert!(wait >= full / 2 && wait <= full, "{attempt}: {wait:?}");
        }
        assert_eq!(
            pause(base, 2, Some(Duration::from_secs(7))),
            Duration::from_secs(7)
        );
        assert_eq!(
            pause(base, 2, Some(Duration::from_secs(3600))),
            MOST_RETRY_AFTER
        );
    }

    #[test]
    fn the_part_and_its_record_lie_beside_the_archive() {
        let to = Path::new("/stage/baylee-client-1.0.0-x.tar.gz");
        assert_eq!(
            part_of(to),
            Path::new("/stage/baylee-client-1.0.0-x.tar.gz.part")
        );
        assert_eq!(
            record_of(to),
            Path::new("/stage/baylee-client-1.0.0-x.tar.gz.part.json")
        );
    }

    #[test]
    fn the_volume_says_how_much_is_free() {
        let free = free_space(&std::env::temp_dir());
        if cfg!(any(unix, windows)) {
            assert!(free.is_some_and(|free| free > 0), "{free:?}");
        }
        assert!(matches!(
            room_for(&std::env::temp_dir(), u64::MAX / 2),
            Err(Failed::NoSpace { .. })
        ));
    }

    #[test]
    fn the_control_says_what_was_wanted_last() {
        let control = Control::default();
        assert_eq!(control.wanted(), Wanted::Run);
        control.pause();
        assert_eq!(control.wanted(), Wanted::Pause);
        control.cancel();
        assert_eq!(control.wanted(), Wanted::Cancel);
        control.switch(true);
        control.switch(false);
        assert_eq!(control.wanted(), Wanted::Cancel, "a cancel stands");
        control.run();
        assert_eq!(control.wanted(), Wanted::Run);
        control.switch(true);
        assert_eq!(control.wanted(), Wanted::Off);
        control.switch(false);
        assert_eq!(control.wanted(), Wanted::Run);
    }

    /// Turns are handed out by the clock they are given: a megabyte a second
    /// over all connections, half of it after the game's connection suffered,
    /// never less than the floor, and all of it again once it has been well for
    /// some minutes.
    #[test]
    fn a_gentle_download_takes_turns_at_the_line() {
        let control = Control::default();
        let begun = Instant::now();
        assert_eq!(control.turn(READ, begun), Ok(READ), "nobody is playing");
        let in_ten_seconds = |control: &Control, from: Instant| {
            let (mut now, mut bytes) = (from, 0u64);
            while now < from + Duration::from_secs(10) {
                match control.turn(READ, now) {
                    Ok(read) => bytes += read as u64,
                    Err(wait) => now += wait,
                }
            }
            bytes / 10
        };
        let near = |rate: u64, want: u64| rate.abs_diff(want) <= want / 50;
        control.behave(Manners::Quiet);
        let rate = in_ten_seconds(&control, begun);
        assert!(near(rate, QUIET_RATE), "{rate}");
        control.behave(Manners::Yield);
        let later = begun + Duration::from_mins(1);
        assert_eq!(control.turn(READ, later), Err(TICK));
        control.behave(Manners::Yield);
        control.behave(Manners::Quiet);
        let rate = in_ten_seconds(&control, later);
        assert!(near(rate, QUIET_RATE / 2), "suffered once: {rate}");
        for minutes in 2..=6 {
            let now = begun + Duration::from_mins(minutes);
            in_ten_seconds(&control, now);
        }
        let rate = in_ten_seconds(&control, begun + Duration::from_mins(7));
        assert!(near(rate, QUIET_RATE), "well for five minutes: {rate}");
        for _ in 0..30 {
            control.behave(Manners::Yield);
            control.behave(Manners::Quiet);
        }
        let later = begun + Duration::from_mins(8);
        let rate = in_ten_seconds(&control, later);
        assert!(near(rate, LEAST_RATE), "suffered again and again: {rate}");
        control.behave(Manners::Free);
        control.behave(Manners::Quiet);
        let rate = in_ten_seconds(&control, later + Duration::from_mins(1));
        assert!(near(rate, QUIET_RATE), "another game begins anew: {rate}");
    }
}
