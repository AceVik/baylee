//! NVIDIA's encoder, by the driver's own library.
//!
//! `libavcodec` reaches the same one, but keeps no pictures for later and
//! opens anew for another size.

#![allow(unsafe_code)]

mod layout;

use std::{
    ffi::{CStr, c_int, c_void},
    ptr::null_mut,
    sync::{Arc, Mutex, OnceLock, PoisonError, Weak},
};

use super::{
    Aim, Coder, From, How, Made,
    library::{Library, Which},
};
use crate::{Codec, Size, encode::Refused};
use layout::{
    Guid, av1, calls, caps, change, config, h264, h265, input, opening, output, picture, preset,
    start,
};

type Ptr = *mut c_void;

/// Pictures it keeps for later: the one the other side is known to have, and
/// the one it will be known to have next.
const KEPT: u32 = 2;
/// More than it has of the last pictures in any case, even if every second one
/// of them was loose.
const LATE: usize = 2 * (KEPT as usize + 2);
/// No picture of ours is larger once it is coded.
const MOST_CODED: u32 = 32 << 20;
/// How carefully it looks, of seven ways. The last one gains a tenth of a
/// decibel in AV1 and takes a millisecond more, the first loses as little.
const PRESET: usize = 4;
/// Has whoever waits for the card sleep.
const SLEEP: u32 = 4;

/// The bits that may be ahead of their time: as many as a picture and a half
/// have. With one alone it misses its aim by a fourth, and with more a picture
/// takes longer on the line than two last.
fn room(aim: Aim) -> u32 {
    let room = u64::from(aim.bits) * 3 / 2 / u64::from(aim.rate.max(1));
    u32::try_from(room).unwrap_or(u32::MAX)
}

const fn missing(what: &'static str) -> Refused {
    Refused { what, code: 0 }
}

fn check(what: &'static str, code: c_int) -> Result<(), Refused> {
    if code == 0 {
        Ok(())
    } else {
        Err(Refused { what, code })
    }
}

/// The driver's functions that are needed before there is an encoder.
struct Driver {
    init: unsafe extern "system" fn(u32) -> c_int,
    device: unsafe extern "system" fn(*mut c_int, c_int) -> c_int,
    context: unsafe extern "system" fn(*mut Ptr, u32, c_int) -> c_int,
    pop: unsafe extern "system" fn(*mut Ptr) -> c_int,
    drop: unsafe extern "system" fn(Ptr) -> c_int,
    calls: Calls,
}

/// A function that takes an encoder and one of its structures or places.
type Call = unsafe extern "system" fn(Ptr, Ptr) -> c_int;

/// The encoder's functions.
struct Calls {
    open: unsafe extern "system" fn(Ptr, *mut Ptr) -> c_int,
    close: unsafe extern "system" fn(Ptr) -> c_int,
    caps: unsafe extern "system" fn(Ptr, Guid, Ptr, *mut c_int) -> c_int,
    preset: unsafe extern "system" fn(Ptr, Guid, Guid, u32, Ptr) -> c_int,
    start: Call,
    change: Call,
    new_input: Call,
    drop_input: Call,
    lock_input: Call,
    unlock_input: Call,
    new_output: Call,
    drop_output: Call,
    lock_output: Call,
    unlock_output: Call,
    encode: Call,
    forget: unsafe extern "system" fn(Ptr, u64) -> c_int,
}

/// The driver, looked for once. None where there is none, or an older one.
fn driver() -> Option<&'static Driver> {
    static DRIVER: OnceLock<Option<Driver>> = OnceLock::new();
    DRIVER.get_or_init(find).as_ref()
}

fn find() -> Option<Driver> {
    let card = Library::open(Which::Cuda)?;
    let encoder = Library::open(Which::Encoder)?;
    let symbol =
        |library: &Library, name: &CStr| library.symbol(name).map(std::ptr::NonNull::as_ptr);
    let create = symbol(&encoder, c"NvEncodeAPICreateInstance")?;
    let version = symbol(&encoder, c"NvEncodeAPIGetMaxSupportedVersion")?;
    let mut list = calls::List::new(calls::VERSION);
    // SAFETY: both have these signatures since the first version. The first
    // writes a number to a place of ours; the second fills a list that names
    // its version and is as long as that version has it.
    unsafe {
        let version: unsafe extern "system" fn(*mut u32) -> c_int = std::mem::transmute(version);
        let create: unsafe extern "system" fn(Ptr) -> c_int = std::mem::transmute(create);
        let mut most = 0;
        if version(&raw mut most) != 0 || most >> 4 < layout::API {
            return None;
        }
        if create((&raw mut list).cast()) != 0 {
            return None;
        }
    }
    let call = |at: usize| {
        let place = std::ptr::without_provenance_mut::<c_void>(
            usize::try_from(list.get_long(at)).unwrap_or_default(),
        );
        (!place.is_null()).then_some(place)
    };
    // SAFETY: `layout` names the places of these functions in this version's
    // list, and the signatures are those of its header. None is null. Those of
    // the card's library are its public ones, by the names that carry their
    // version.
    unsafe {
        let one = |at| call(at).map(|at| std::mem::transmute::<Ptr, Call>(at));
        Some(Driver {
            init: std::mem::transmute::<Ptr, unsafe extern "system" fn(u32) -> c_int>(symbol(
                &card, c"cuInit",
            )?),
            device: std::mem::transmute::<Ptr, unsafe extern "system" fn(*mut c_int, c_int) -> c_int>(
                symbol(&card, c"cuDeviceGet")?,
            ),
            context: std::mem::transmute::<
                Ptr,
                unsafe extern "system" fn(*mut Ptr, u32, c_int) -> c_int,
            >(symbol(&card, c"cuCtxCreate_v2")?),
            pop: std::mem::transmute::<Ptr, unsafe extern "system" fn(*mut Ptr) -> c_int>(symbol(
                &card,
                c"cuCtxPopCurrent_v2",
            )?),
            drop: std::mem::transmute::<Ptr, unsafe extern "system" fn(Ptr) -> c_int>(symbol(
                &card,
                c"cuCtxDestroy_v2",
            )?),
            calls: Calls {
                open: std::mem::transmute::<Ptr, unsafe extern "system" fn(Ptr, *mut Ptr) -> c_int>(
                    call(calls::OPEN)?,
                ),
                close: std::mem::transmute::<Ptr, unsafe extern "system" fn(Ptr) -> c_int>(call(
                    calls::CLOSE,
                )?),
                caps: std::mem::transmute::<
                    Ptr,
                    unsafe extern "system" fn(Ptr, Guid, Ptr, *mut c_int) -> c_int,
                >(call(calls::CAPS)?),
                preset: std::mem::transmute::<
                    Ptr,
                    unsafe extern "system" fn(Ptr, Guid, Guid, u32, Ptr) -> c_int,
                >(call(calls::PRESET)?),
                start: one(calls::INITIALIZE)?,
                change: one(calls::CHANGE)?,
                new_input: one(calls::NEW_INPUT)?,
                drop_input: one(calls::DROP_INPUT)?,
                lock_input: one(calls::LOCK_INPUT)?,
                unlock_input: one(calls::UNLOCK_INPUT)?,
                new_output: one(calls::NEW_OUTPUT)?,
                drop_output: one(calls::DROP_OUTPUT)?,
                lock_output: one(calls::LOCK_OUTPUT)?,
                unlock_output: one(calls::UNLOCK_OUTPUT)?,
                encode: one(calls::ENCODE)?,
                forget: std::mem::transmute::<Ptr, unsafe extern "system" fn(Ptr, u64) -> c_int>(
                    call(calls::FORGET)?,
                ),
            },
        })
    }
}

/// The card's context. All sessions use the same one, since each takes time
/// and memory.
struct Card(Ptr);

// SAFETY: a context may be named and destroyed from any thread. Nothing else
// is done with it here.
unsafe impl Send for Card {}
// SAFETY: the same, and nothing changes it.
unsafe impl Sync for Card {}

impl Card {
    /// The one in use, or a new one.
    fn get(driver: &'static Driver) -> Result<Arc<Self>, Refused> {
        static CARD: Mutex<Weak<Card>> = Mutex::new(Weak::new());
        let mut last = CARD.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(card) = last.upgrade() {
            return Ok(card);
        }
        let (mut device, mut card, mut popped) = (0, Self(null_mut()), null_mut());
        // SAFETY: places of ours for each answer. The new context is taken off
        // this thread again: the encoder puts it there itself when it needs it.
        unsafe {
            check("the card", (driver.init)(0))?;
            check("the card", (driver.device)(&raw mut device, 0))?;
            check("the card", (driver.context)(&raw mut card.0, SLEEP, device))?;
            check("the card", (driver.pop)(&raw mut popped))?;
        }
        let card = Arc::new(card);
        *last = Arc::downgrade(&card);
        Ok(card)
    }
}

impl Drop for Card {
    fn drop(&mut self) {
        if let Some(driver) = driver().filter(|_| !self.0.is_null()) {
            // SAFETY: the last session that used it is closed.
            unsafe { (driver.drop)(self.0) };
        }
    }
}

pub(super) struct Session {
    driver: &'static Driver,
    /// Goes after everything that lies on it.
    card: Arc<Card>,
    encoder: Ptr,
    /// The places of a picture and of what comes out.
    input: Ptr,
    output: Ptr,
    codec: Codec,
    aim: Aim,
    /// The largest size it was opened for.
    most: Size,
    start: Box<start::Start>,
    config: Box<config::Config>,
    number: u32,
    /// The last one that stood for itself.
    key: u32,
    /// The numbers of those it keeps.
    kept: [Option<u32>; KEPT as usize],
    /// The next one has another size.
    anew: bool,
}

// SAFETY: the library's objects may be used from any thread, one at a time,
// and `&mut self` is all that reaches them.
unsafe impl Send for Session {}

impl Drop for Session {
    fn drop(&mut self) {
        let calls = &self.driver.calls;
        let mut end = picture::Picture::new(picture::VERSION);
        end.put(picture::FLAGS, picture::END);
        if self.number > 0 {
            // The library wants to hear of the end before its places go.
            // SAFETY: a running encoder, and a structure of this version that
            // names no places.
            unsafe { (calls.encode)(self.encoder, (&raw mut end).cast()) };
        }
        // SAFETY: each place holds an object that is given back once, or null
        // and then nothing is called. The card's context is still there.
        unsafe {
            if !self.input.is_null() {
                (calls.drop_input)(self.encoder, self.input);
            }
            if !self.output.is_null() {
                (calls.drop_output)(self.encoder, self.output);
            }
            if !self.encoder.is_null() {
                (calls.close)(self.encoder);
            }
        }
    }
}

impl Session {
    pub(super) fn open(codec: Codec, aim: Aim) -> Result<Self, Refused> {
        let driver = driver().ok_or(missing("a driver of NVIDIA's"))?;
        let mut session = Self {
            driver,
            card: Card::get(driver)?,
            encoder: null_mut(),
            input: null_mut(),
            output: null_mut(),
            codec,
            aim,
            most: aim.size,
            start: Box::new(start::Start::new(start::VERSION)),
            config: Box::new(config::Config::new(config::VERSION)),
            number: 0,
            key: 0,
            kept: [None; KEPT as usize],
            anew: false,
        };
        let mut opening = opening::Opening::new(opening::VERSION);
        opening.put(opening::KIND, opening::CUDA);
        opening.put_long(opening::DEVICE, session.card.0.expose_provenance() as u64);
        opening.put(opening::API, layout::API);
        // SAFETY: a structure of this version, and a place for the encoder.
        // What is put there has to be closed even if the call fails.
        check("a session", unsafe {
            (driver.calls.open)((&raw mut opening).cast(), &raw mut session.encoder)
        })?;
        session.settle()?;
        session.begin()?;
        Ok(session)
    }

    /// The codec's name to the library, its profile and its place for what is
    /// kept.
    fn names(&self) -> (Guid, Guid, &'static picture::Kept) {
        match self.codec {
            Codec::Av1 => (layout::AV1, layout::AV1_MAIN, &picture::AV1),
            Codec::H265 => (layout::H265, layout::H265_MAIN10, &picture::H265),
            Codec::H264 => (layout::H264, layout::H264_HIGH, &picture::H264),
        }
    }

    /// What the chip says it can do.
    fn can(&self, which: u32) -> u32 {
        let mut question = caps::Question::new(caps::VERSION);
        question.put(caps::WHICH, which);
        let mut answer = 0;
        // SAFETY: an open encoder, a structure of this version and a place for
        // a number.
        let code = unsafe {
            (self.driver.calls.caps)(
                self.encoder,
                self.names().0,
                (&raw mut question).cast(),
                &raw mut answer,
            )
        };
        if code == 0 {
            u32::try_from(answer).unwrap_or_default()
        } else {
            0
        }
    }

    /// Everything it is told before the first picture.
    fn settle(&mut self) -> Result<(), Refused> {
        let (codec, profile, _) = self.names();
        let Size { wide, high } = self.aim.size;
        if wide > self.can(caps::WIDE)
            || high > self.can(caps::HIGH)
            || wide < self.can(caps::LEAST_WIDE)
            || high < self.can(caps::LEAST_HIGH)
        {
            return Err(missing("this size"));
        }
        if self.can(caps::KEPT) < KEPT {
            return Err(missing("pictures it keeps"));
        }
        let mut found = preset::Preset::new(preset::VERSION);
        found.put(preset::CONFIG, config::VERSION);
        // SAFETY: an open encoder, and a structure of this version whose inner
        // one names its version too.
        check("its settings", unsafe {
            (self.driver.calls.preset)(
                self.encoder,
                codec,
                layout::PRESETS[PRESET - 1],
                start::PROMPT,
                (&raw mut found).cast(),
            )
        })?;
        let from = preset::CONFIG;
        let len = self.config.0.len();
        self.config.0.copy_from_slice(&found.0[from..from + len]);

        let config = &mut self.config;
        config.put(0, config::VERSION);
        config.put_guid(config::PROFILE, profile);
        // A call asks for a new start itself.
        config.put(config::KEY_EVERY, config::NEVER);
        config.put(config::STEP, 1);
        config.put(config::MODE, config::EVEN);
        config.put(config::PASSES, 0);
        config.put_byte(config::KEY_SCALE, 1);
        config.flag(config::AHEAD, false);
        config.flag(config::BY_TIME, false);
        config.flag(config::IN_ORDER, true);
        // To spend less where a picture is rich makes moving ones worse: up to
        // five points of VMAF at 1,200 kbit/s, and a millisecond more.
        config.flag(config::BY_PLACE, false);
        // BT.709 in limited range, by the numbers of the standards.
        match self.codec {
            Codec::Av1 => {
                config.flag(av1::HEADERS, true);
                config.flag(av1::KEEPS, true);
                config.put(av1::KEPT, KEPT);
                config.put(av1::KEY_EVERY, config::NEVER);
                config.put(av1::MOST_REFS, KEPT + 1);
                config.put(av1::REFS, 1);
                config.put(av1::DEPTH, 10);
                config.put(av1::DEPTH_IN, 8);
                for at in av1::COLOURS {
                    config.put(at, 1);
                }
            }
            Codec::H265 => {
                config.flag(h265::HEADERS, true);
                config.flag(h265::KEEPS, true);
                config.put(h265::KEPT, KEPT);
                config.put(h265::KEY_EVERY, config::NEVER);
                config.put(h265::MOST_REFS, KEPT + 1);
                config.put(h265::REFS, 1);
                config.put(h265::DEPTH, 10);
                config.put(h265::DEPTH_IN, 8);
                config.put(h265::SAYS_KIND, 1);
                config.put(h265::SAYS_FORMAT, 5);
                config.put(h265::SAYS_COLOURS, 1);
                for at in h265::COLOURS {
                    config.put(at, 1);
                }
            }
            Codec::H264 => {
                config.flag(h264::HEADERS, true);
                config.flag(h264::KEEPS, true);
                config.put(h264::KEPT, KEPT);
                config.put(h264::KEY_EVERY, config::NEVER);
                config.put(h264::MOST_REFS, KEPT + 1);
                config.put(h264::REFS, 1);
                config.put(h264::SAYS_KIND, 1);
                config.put(h264::SAYS_FORMAT, 5);
                config.put(h264::SAYS_COLOURS, 1);
                for at in h264::COLOURS {
                    config.put(at, 1);
                }
            }
        }

        let start = &mut self.start;
        start.put_guid(start::CODEC, codec);
        start.put_guid(start::PRESET, layout::PRESETS[PRESET - 1]);
        start.put(start::RATE_UNDER, 1);
        start.put(start::TUNING, start::PROMPT);
        start.put(start::MOST_WIDE, self.most.wide);
        start.put(start::MOST_HIGH, self.most.high);
        self.spend();
        Ok(())
    }

    /// Writes down the size and how much data there is.
    fn spend(&mut self) {
        let Aim { size, rate, bits } = self.aim;
        for (at, value) in [
            (start::WIDE, size.wide),
            (start::HIGH, size.high),
            (start::SHOWN_WIDE, size.wide),
            (start::SHOWN_HIGH, size.high),
            (start::RATE, rate),
        ] {
            self.start.put(at, value);
        }
        self.config.put(config::BITS, bits);
        self.config.put(config::MOST_BITS, bits);
        self.config.put(config::ROOM, room(self.aim));
        self.config.put(config::ROOM_FIRST, room(self.aim));
        let config = (&raw mut *self.config).expose_provenance();
        self.start.put_long(start::CONFIG, config as u64);
    }

    /// Starts it, and makes the places of a picture and of what comes out.
    fn begin(&mut self) -> Result<(), Refused> {
        let calls = &self.driver.calls;
        // SAFETY: an open encoder, and a structure of this version that holds
        // the address of another one, which lives as long as the session.
        check("these settings", unsafe {
            (calls.start)(self.encoder, (&raw mut *self.start).cast())
        })?;
        let mut new = input::New::new(input::NEW_VERSION);
        new.put(input::WIDE, self.most.wide);
        new.put(input::HIGH, self.most.high);
        new.put(input::FORMAT, input::NV12);
        // SAFETY: a running encoder and a structure of this version.
        check("a picture's memory", unsafe {
            (calls.new_input)(self.encoder, (&raw mut new).cast())
        })?;
        self.input = place(new.get_long(input::PLACE));
        let mut new = output::New::new(output::NEW_VERSION);
        // SAFETY: the same.
        check("a picture's memory", unsafe {
            (calls.new_output)(self.encoder, (&raw mut new).cast())
        })?;
        self.output = place(new.get_long(output::PLACE));
        if self.input.is_null() || self.output.is_null() {
            return Err(missing("a picture's memory"));
        }
        Ok(())
    }

    /// Copies a picture to where the encoder reads it. The length of a line
    /// there.
    fn fill(&mut self, nv12: &[u8]) -> Result<u32, Refused> {
        let wrong = missing("a picture's memory");
        let calls = &self.driver.calls;
        let mut lock = input::Lock::new(input::LOCK_VERSION);
        lock.put_long(input::WHICH, self.input.expose_provenance() as u64);
        // SAFETY: a running encoder, its picture's place, and a structure of
        // this version.
        check("writing a picture", unsafe {
            (calls.lock_input)(self.encoder, (&raw mut lock).cast())
        })?;
        let base = place(lock.get_long(input::DATA)).cast::<u8>();
        let pitch = lock.get(input::PITCH);
        let (wide, high) = (self.aim.size.wide as usize, self.aim.size.high as usize);
        let fits = !base.is_null()
            && pitch as usize >= wide
            && wide <= self.most.wide as usize
            && high <= self.most.high as usize;
        if fits {
            for (at, line) in nv12.chunks_exact(wide).enumerate() {
                // SAFETY: the place was made for a picture at least this wide
                // and high in this format: its light, and right behind as many
                // lines as this picture has (`high` of the size it has now)
                // its colours, half as many. Each line is `pitch` bytes long.
                unsafe {
                    let to = base.add(at * pitch as usize);
                    std::ptr::copy_nonoverlapping(line.as_ptr(), to, wide);
                }
            }
        }
        // SAFETY: locked above.
        check("writing a picture", unsafe {
            (calls.unlock_input)(self.encoder, self.input)
        })?;
        fits.then_some(pitch).ok_or(wrong)
    }

    /// Waits for what comes out.
    fn take(&mut self, out: &mut Vec<u8>) -> Result<(), Refused> {
        let calls = &self.driver.calls;
        let mut lock = output::Lock::new(output::LOCK_VERSION);
        lock.put_long(output::WHICH, self.output.expose_provenance() as u64);
        // SAFETY: a running encoder, the place a picture was sent to, and a
        // structure of this version. The call returns when it is done.
        check("a coded picture", unsafe {
            (calls.lock_output)(self.encoder, (&raw mut lock).cast())
        })?;
        let base = place(lock.get_long(output::DATA)).cast::<u8>();
        let len = lock.get(output::LEN);
        let good = !base.is_null() && (1..=MOST_CODED).contains(&len);
        if good {
            // SAFETY: the library says that so many bytes lie there, until
            // the place is unlocked.
            out.extend_from_slice(unsafe { std::slice::from_raw_parts(base, len as usize) });
        }
        // SAFETY: locked above.
        check("a coded picture", unsafe {
            (calls.unlock_output)(self.encoder, self.output)
        })?;
        if good {
            Ok(())
        } else {
            Err(missing("a coded picture"))
        }
    }
}

/// An address the library gave as a number of a structure.
fn place(number: u64) -> Ptr {
    std::ptr::with_exposed_provenance_mut(usize::try_from(number).unwrap_or_default())
}

impl Coder for Session {
    fn code(&mut self, nv12: &[u8], how: How, out: &mut Vec<u8>) -> Result<Made, Refused> {
        let size = self.aim.size;
        if nv12.len() as u64 != size.area() * 3 / 2 {
            return Err(missing("another size"));
        }
        let pitch = self.fill(nv12)?;
        // One whose past is not there stands for itself.
        let good = match how.from {
            From::Kept(place) => self.kept.get(usize::from(place)).copied().flatten(),
            _ => None,
        };
        let key = std::mem::take(&mut self.anew)
            || how.from == From::Nothing
            || matches!(how.from, From::Kept(_)) && good.is_none();
        let made = Made {
            key,
            kept: how.keep.filter(|place| u32::from(*place) < KEPT),
            loose: how.loose && !key,
        };
        let mut next = picture::Picture::new(picture::VERSION);
        next.put(picture::WIDE, size.wide);
        next.put(picture::HIGH, size.high);
        next.put(picture::PITCH, pitch);
        if key {
            next.put(picture::FLAGS, picture::KEY | picture::HEADERS);
            next.put(picture::KIND, picture::KIND_KEY);
            self.key = self.number;
            self.kept = [None; KEPT as usize];
        }
        next.put(picture::ORDER, self.number - self.key);
        next.put(picture::NUMBER, self.number);
        next.put_long(picture::TIME, self.number.into());
        next.put_long(picture::FROM, self.input.expose_provenance() as u64);
        next.put_long(picture::TO, self.output.expose_provenance() as u64);
        next.put(picture::FORMAT, input::NV12);
        next.put(picture::SHAPE, picture::WHOLE);
        let places = self.names().2;
        next.put(places.needed, (!made.loose).into());
        if let (From::Kept(place), Some(good)) = (how.from, good)
            && !key
        {
            // Without this an H.265 picture still names the last ones, which
            // are not there where it is read.
            let late = (good + 1..self.number).rev().take(LATE);
            let kept = self.kept.into_iter().flatten().filter(|kept| *kept > good);
            for lost in late.chain(kept) {
                // SAFETY: a running encoder, and the time of a picture it had.
                let _ = unsafe { (self.driver.calls.forget)(self.encoder, lost.into()) };
            }
            next.flag(places.from, true);
            next.put(places.which, 1 << place);
        }
        if let Some(place) = made.kept {
            next.flag(places.keep, true);
            next.put(places.place, place.into());
            self.kept[usize::from(place)] = Some(self.number);
        }
        self.number = self.number.wrapping_add(1);
        // SAFETY: a running encoder, and a structure of this version that
        // names the two places made for it.
        check("a picture", unsafe {
            (self.driver.calls.encode)(self.encoder, (&raw mut next).cast())
        })?;
        self.take(out)?;
        Ok(made)
    }

    fn aim(&mut self, aim: Aim) -> Result<(), Refused> {
        if aim == self.aim {
            return Ok(());
        }
        let Size { wide, high } = aim.size;
        if wide > self.most.wide || high > self.most.high {
            return Err(missing("a larger size"));
        }
        let anew = aim.size != self.aim.size;
        let before = std::mem::replace(&mut self.aim, aim);
        self.spend();
        let mut change = change::Change::new(change::VERSION);
        let len = self.start.0.len();
        change.0[change::START..change::START + len].copy_from_slice(&self.start.0);
        change.flag(change::ANEW, anew);
        change.flag(change::KEY, anew);
        // SAFETY: a running encoder, and a structure of this version whose
        // inner one holds the address of the settings, which live as long as
        // the session.
        let changed = check("another aim", unsafe {
            (self.driver.calls.change)(self.encoder, (&raw mut change).cast())
        });
        if changed.is_ok() {
            self.anew |= anew;
        } else {
            self.aim = before;
            self.spend();
        }
        changed
    }

    fn keeps(&self) -> u8 {
        KEPT as u8
    }

    fn swift(&self, size: Size) -> bool {
        size.wide <= self.most.wide && size.high <= self.most.high
    }
}
