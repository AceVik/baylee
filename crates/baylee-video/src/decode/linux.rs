//! NVIDIA's decoder, that of AMD and Intel through VA-API, and the processor,
//! all by the distribution's `libavcodec`.

#![allow(unsafe_code)]

use std::{
    collections::VecDeque,
    ffi::{CStr, CString, c_int},
    ptr::{null, null_mut},
};

use super::{Maker, Refused, Use};
use crate::{
    Codec, Setup,
    linux::{
        Buffer, END, Frame, Output, Ptr, check,
        codec::{Api, Places, system},
        missing,
    },
    stream::Shape,
    view::{Colour, LOWER, Plane, Samples, Surface, UPPER},
};

/// The library's word for "not now".
const AGAIN: c_int = -libc::EAGAIN;
/// Pictures a decoder on the processor works on at the same time.
const THREADS: usize = 8;
/// Pictures a card works on at the same time, or has ready. One alone would
/// have it wait for as long as the last one is copied.
const AHEAD: usize = 4;
/// What is read of a mapped picture.
const READ: c_int = 1;
/// What the library may read behind a packet's end is set aside by itself.
const MOST_CODED: usize = 64 << 20;

pub(super) struct Session {
    api: &'static Api,
    places: Places,
    context: Ptr,
    /// What came out, in the order it is shown and with its time. It lies on
    /// the card if that decodes, and may not be finished yet.
    ready: VecDeque<(u32, *mut Frame)>,
    /// Empty ones for what comes next.
    empty: Vec<*mut Frame>,
    /// The same in memory.
    host: *mut Frame,
    packet: *mut Output,
    maker: Maker,
    setup: Setup,
    shape: Shape,
    /// The format of what the card gives, and those it may have in memory.
    card: Option<c_int>,
    formats: Formats,
    /// Whether the card's own memory can be read.
    maps: bool,
    /// A packet that did not fit in yet.
    full: bool,
    data: Vec<u8>,
}

/// The numbers of the formats that are read, in this version.
#[derive(Clone, Copy)]
struct Formats {
    p010: c_int,
    nv12: c_int,
    /// Three planes of ten bits, and of eight.
    deep: c_int,
    plain: c_int,
}

// SAFETY: the library's objects may be used from any thread, one at a time,
// and `&mut self` is all that reaches them.
unsafe impl Send for Session {}

impl Drop for Session {
    fn drop(&mut self) {
        // SAFETY: each place holds an object of ours or null, which the
        // library takes for nothing.
        unsafe {
            (self.api.avcodec_free_context)(&raw mut self.context);
            (self.api.av_packet_free)(&raw mut self.packet);
            (self.api.av_frame_free)(&raw mut self.host);
            let ready = self.ready.drain(..).map(|(_, frame)| frame);
            for mut frame in ready.chain(self.empty.drain(..)) {
                (self.api.av_frame_free)(&raw mut frame);
            }
        }
    }
}

/// Whether the distribution's library reads this at all: some leave out what
/// patents are held on.
pub(super) fn knows(codec: Codec) -> bool {
    let name = match codec {
        Codec::Av1 => c"av1",
        Codec::H265 => c"hevc",
        Codec::H264 => c"h264",
    };
    // SAFETY: takes a name that ends with a zero, and answers with a pointer
    // that is only looked at.
    system()
        .is_some_and(|api| !unsafe { (api.avcodec_find_decoder_by_name)(name.as_ptr()) }.is_null())
}

impl Session {
    pub(super) fn open(
        maker: Maker,
        setup: &Setup,
        shape: Shape,
        of: Use,
    ) -> Result<Self, Refused> {
        Self::on(maker, setup, shape, of, null_mut())
    }

    /// Opens one on the card that `held` is the library's reference to, or on
    /// the first one if that is null.
    fn on(maker: Maker, setup: &Setup, shape: Shape, of: Use, held: Ptr) -> Result<Self, Refused> {
        let api = system().ok_or(missing("the system's libavcodec"))?;
        let name = match (maker, setup.codec()) {
            // The library's own one for AV1 only leads the hardware.
            (Maker::System, Codec::Av1) => c"libdav1d",
            (_, Codec::Av1) => c"av1",
            (_, Codec::H265) => c"hevc",
            (_, Codec::H264) => c"h264",
        };
        let (device, node) = match maker {
            Maker::Nvidia => (Some(c"cuda"), null()),
            Maker::Vaapi => (Some(c"vaapi"), c"/dev/dri/renderD128".as_ptr()),
            _ => (None, null()),
        };
        // SAFETY: names that end with a zero, and functions that only make
        // objects or answer with a number. Whatever is null is refused before
        // it is used.
        let mut session = unsafe {
            let decoder = (api.avcodec_find_decoder_by_name)(name.as_ptr());
            if decoder.is_null() {
                return Err(missing("this decoder"));
            }
            let context = (api.avcodec_alloc_context3)(decoder);
            if context.is_null() {
                return Err(missing("memory"));
            }
            let Some(places) = api.places(context) else {
                let mut context = context;
                (api.avcodec_free_context)(&raw mut context);
                return Err(missing("a layout we know"));
            };
            let format = |name: &CStr| (api.av_get_pix_fmt)(name.as_ptr());
            Self {
                api,
                places,
                context,
                ready: VecDeque::new(),
                empty: Vec::new(),
                host: (api.av_frame_alloc)(),
                packet: (api.av_packet_alloc)(),
                maker,
                setup: setup.clone(),
                shape,
                card: device.map(format),
                formats: Formats {
                    p010: format(c"p010le"),
                    nv12: format(c"nv12"),
                    deep: format(c"yuv420p10le"),
                    plain: format(c"yuv420p"),
                },
                maps: maker == Maker::Vaapi,
                full: false,
                data: Vec::new(),
            }
        };
        if session.host.is_null() || session.packet.is_null() {
            return Err(missing("memory"));
        }
        // A picture is never larger than its headers say, but for the edge of
        // its last blocks.
        let most = u64::from(shape.size.0.next_multiple_of(128))
            * u64::from(shape.size.1.next_multiple_of(128));
        session.set(c"max_pixels", &most.to_string())?;
        session.set(c"threads", &threads(maker).to_string())?;
        if of == Use::Live {
            // Several threads for one picture, and none of them for the next.
            session.set(c"thread_type", "slice")?;
            session.set(c"flags", "+low_delay")?;
        }
        if let Some(device) = device {
            session.set(c"extra_hw_frames", &AHEAD.to_string())?;
            // SAFETY: `places` has compared what lies around the pointer to the
            // device with the library's own answers. It is null in a context
            // nobody has opened, and the library frees what is put there.
            unsafe {
                let place = session.context.byte_add(session.places.device);
                let place = place.cast::<Ptr>();
                if !(*place).is_null() {
                    return Err(missing("a layout we know"));
                }
                if held.is_null() {
                    let kind = (api.av_hwdevice_find_type_by_name)(device.as_ptr());
                    check(
                        "the card",
                        (api.av_hwdevice_ctx_create)(place, kind, node, null_mut(), 0),
                    )?;
                } else {
                    *place = (api.av_buffer_ref)(held);
                    if (*place).is_null() {
                        return Err(missing("memory"));
                    }
                }
            }
        }
        // SAFETY: a context with everything set that the decoder asks for.
        check("a session", unsafe {
            (api.avcodec_open2)(session.context, null_mut(), null_mut())
        })?;
        Ok(session)
    }

    fn set(&mut self, name: &'static CStr, value: &str) -> Result<(), Refused> {
        let value = CString::new(value).map_err(|_| missing("a setting"))?;
        // SAFETY: a live context whose options are searched by name. Both
        // words live until the call returns.
        let code = unsafe { (self.api.av_opt_set)(self.context, name.as_ptr(), value.as_ptr(), 0) };
        check(name.to_str().unwrap_or("a setting"), code)
    }

    /// Puts the next picture that came out to the others, if there is one.
    fn receive(&mut self) -> Result<bool, Refused> {
        let frame = self.empty.pop().unwrap_or_else(|| {
            // SAFETY: only makes an object.
            unsafe { (self.api.av_frame_alloc)() }
        });
        if frame.is_null() {
            return Err(missing("memory"));
        }
        // SAFETY: live objects of the library's.
        let code = unsafe { (self.api.avcodec_receive_frame)(self.context, frame) };
        if code < 0 {
            self.empty.push(frame);
            if code == AGAIN || code == END {
                return Ok(false);
            }
            return check("a picture", code).map(|()| false);
        }
        // SAFETY: a picture was just put there, and `places` knows where its
        // time lies.
        let at = unsafe { frame.byte_add(self.places.pts).cast::<i64>().read() };
        // No picture of ours has this time, so that it is refused when it is
        // looked at.
        let at = u32::try_from(at).unwrap_or(u32::MAX);
        self.ready.push_back((at, frame));
        Ok(true)
    }

    /// Forgets a picture that came out.
    fn forget(&mut self, frame: *mut Frame) {
        // SAFETY: a live object of the library's, which nobody reads now.
        unsafe { (self.api.av_frame_unref)(frame) };
        self.empty.push(frame);
    }

    /// Has the picture on the card in `host`: where it lies if the card's
    /// memory can be read, or a copy.
    fn fetch(&mut self, frame: *mut Frame) -> Result<(), Refused> {
        // SAFETY: a live picture on the card, and an empty one that the
        // library lays over it or gives memory of its own. Either waits until
        // the card is done with it.
        unsafe {
            (self.api.av_frame_unref)(self.host);
            if self.maps {
                self.maps = (self.api.av_hwframe_map)(self.host, frame, READ) >= 0;
                if self.maps {
                    return Ok(());
                }
                (self.api.av_frame_unref)(self.host);
            }
            let code = (self.api.av_hwframe_transfer_data)(self.host, frame, 0);
            check("a picture from the card", code)
        }
    }

    /// Sends what lies in the packet.
    fn send(&mut self) -> Result<(), Refused> {
        // SAFETY: live objects of the library's, which takes a reference to
        // the packet's data if it keeps it.
        let code = unsafe { (self.api.avcodec_send_packet)(self.context, self.packet) };
        self.full = code == AGAIN;
        if self.full {
            return Ok(());
        }
        // SAFETY: a live packet.
        unsafe { (self.api.av_packet_unref)(self.packet) };
        check("a picture", code)
    }

    /// A picture that came out, in memory.
    fn surface(&mut self, frame: *mut Frame) -> Result<Surface<'_>, Refused> {
        // SAFETY: `receive` has put a picture there.
        let mut picture = unsafe { &*frame };
        let size = (
            self.shape.size.0.cast_signed(),
            self.shape.size.1.cast_signed(),
        );
        if (picture.wide, picture.high) != size {
            return Err(missing("a picture of this size"));
        }
        let mut from = frame;
        if let Some(card) = self.card {
            // A decoder that went on without the card says so here.
            if picture.format != card {
                return Err(missing("a picture of the card's"));
            }
            self.fetch(frame)?;
            from = self.host;
            // SAFETY: `fetch` has put a picture there.
            picture = unsafe { &*from };
            if (picture.wide, picture.high) != size {
                return Err(missing("a picture of this size"));
            }
        }
        let Formats {
            p010,
            nv12,
            deep,
            plain,
        } = self.formats;
        let format = picture.format;
        let up = match format {
            f if f == p010 => Some(UPPER),
            f if f == deep => Some(LOWER),
            f if f == nv12 || f == plain => None,
            _ => return Err(missing("a picture of these colours")),
        };
        let (wide, high) = (self.shape.size.0 as usize, self.shape.size.1 as usize);
        let plane = |at: usize, wide, high| {
            // SAFETY: a live picture of the library's in memory.
            unsafe { self.plane(from, at, wide, high, up) }
        };
        Ok(Surface {
            size: (wide, high),
            bright: plane(0, wide, high)?,
            colour: if format == p010 || format == nv12 {
                Colour::Pairs(plane(1, wide, high / 2)?)
            } else {
                Colour::Apart([plane(1, wide / 2, high / 2)?, plane(2, wide / 2, high / 2)?])
            },
        })
    }

    /// One of its planes: `high` lines of `wide` samples.
    ///
    /// # Safety
    ///
    /// `picture` is a live picture in memory that stays as it is while `self`
    /// is borrowed.
    unsafe fn plane(
        &self,
        picture: *mut Frame,
        at: usize,
        wide: usize,
        high: usize,
        up: Option<u32>,
    ) -> Result<Plane<'_>, Refused> {
        let wrong = missing("a picture's memory");
        // SAFETY: as the caller says. The buffer a plane lies in is a
        // reference the picture holds, or null.
        let (base, pitch, buffer) = unsafe {
            let place = (self.api.av_frame_get_plane_buffer)(picture, at as c_int);
            (
                (*picture).data[at],
                (*picture).pitch[at],
                place.cast::<Buffer>().as_ref(),
            )
        };
        let each = if up.is_some() { 2 } else { 1 };
        let pitch = usize::try_from(pitch).map_err(|_| wrong)?;
        let len = pitch * (high - 1) + wide * each;
        // Of a picture that is mapped the library names no buffer: the driver
        // laid a surface of at least this size there, by these very numbers.
        let inside = match buffer {
            Some(buffer) => base
                .addr()
                .checked_sub(buffer.data.addr())
                .and_then(|start| start.checked_add(len))
                .is_some_and(|end| end <= buffer.len),
            None => self.maps && picture == self.host,
        };
        if base.is_null()
            || pitch < wide * each
            || !pitch.is_multiple_of(each)
            || !base.addr().is_multiple_of(each)
            || !inside
        {
            return Err(wrong);
        }
        // SAFETY: `len` bytes from `base` lie inside the buffer the picture
        // holds or the surface it is laid over, aligned for what they are read
        // as.
        let samples = unsafe {
            match up {
                Some(up) => Samples::Ten(std::slice::from_raw_parts(base.cast(), len / each), up),
                None => Samples::Eight(std::slice::from_raw_parts(base, len)),
            }
        };
        Ok(Plane {
            samples,
            pitch: pitch / each,
        })
    }
}

fn threads(maker: Maker) -> usize {
    if maker == Maker::System {
        crate::threads().min(THREADS)
    } else {
        1
    }
}

impl super::Decoder for Session {
    fn push(&mut self, coded: &[u8], ms: u32) -> Result<(), Refused> {
        if self.full {
            self.send()?;
            if self.full {
                return Err(missing("room for a picture"));
            }
        }
        let starts = self.setup.starts(coded);
        self.data.clear();
        match &self.setup {
            Setup::Av1(header) => {
                if starts {
                    self.data.extend(header);
                }
                self.data.extend(coded);
            }
            Setup::H265(sets) => {
                units(&mut self.data, if starts { sets } else { &[] }, coded)?;
            }
            Setup::H264(sets) => {
                units(&mut self.data, if starts { sets } else { &[] }, coded)?;
            }
        }
        let len = self.data.len();
        if len > MOST_CODED {
            return Err(missing("a picture of this length"));
        }
        // SAFETY: an empty packet that the library gives memory of this length,
        // and some more behind it. The data is copied there.
        unsafe {
            (self.api.av_packet_unref)(self.packet);
            check(
                "a picture's memory",
                (self.api.av_new_packet)(self.packet, len as c_int),
            )?;
            let packet = &mut *self.packet;
            std::ptr::copy_nonoverlapping(self.data.as_ptr(), packet.data.cast_mut(), len);
            packet.pts = ms.into();
        }
        self.send()?;
        // What it works on next begins with this, not when somebody wants it.
        while self.ready.len() < self.ahead() && self.receive()? {}
        Ok(())
    }

    fn end(&mut self) -> Result<(), Refused> {
        if self.full {
            self.send()?;
        }
        // SAFETY: a live context. No packet says that none follows.
        check("the end", unsafe {
            (self.api.avcodec_send_packet)(self.context, null())
        })
    }

    fn ahead(&self) -> usize {
        if self.card.is_some() { AHEAD } else { 1 }
    }

    fn take(&mut self, ms: u32, look: &mut dyn FnMut(&Surface<'_>)) -> Result<bool, Refused> {
        if self.ready.is_empty() && !self.receive()? {
            return Ok(false);
        }
        let Some((at, frame)) = self.ready.pop_front() else {
            return Ok(false);
        };
        // They come in the order they are shown, so this is the one.
        let seen = if at == ms {
            self.surface(frame).map(|surface| look(&surface))
        } else {
            Err(missing("a picture in order"))
        };
        self.forget(frame);
        seen.map(|()| true)
    }

    fn turn(&mut self, setup: &Setup, shape: Shape) -> Result<bool, Refused> {
        if self.card.is_none() {
            return Ok(false);
        }
        // To find the card takes longest, so that is kept. The library does
        // not follow every stream into another size itself.
        // SAFETY: an open context on a card holds a reference to it here, and
        // lives until the new one has its own.
        let held = unsafe {
            let place = self.context.byte_add(self.places.device);
            place.cast::<Ptr>().read()
        };
        *self = Self::on(self.maker, setup, shape, Use::Live, held)?;
        Ok(true)
    }

    fn reset(&mut self) -> Result<(), Refused> {
        // SAFETY: live objects of the library's.
        unsafe {
            (self.api.avcodec_flush_buffers)(self.context);
            (self.api.av_packet_unref)(self.packet);
        }
        while let Some((_, frame)) = self.ready.pop_front() {
            self.forget(frame);
        }
        self.full = false;
        Ok(())
    }
}

/// The units of a picture with a start code where each one's length stands,
/// and `sets` before them.
fn units(out: &mut Vec<u8>, sets: &[Vec<u8>], coded: &[u8]) -> Result<(), Refused> {
    const START: [u8; 4] = [0, 0, 0, 1];
    for set in sets {
        out.extend(START);
        out.extend(set);
    }
    let mut rest = coded;
    while let Some((len, after)) = rest.split_first_chunk::<4>() {
        let unit = after.split_at_checked(u32::from_be_bytes(*len) as usize);
        let (unit, more) = unit.ok_or(missing("a whole picture"))?;
        out.extend(START);
        out.extend(unit);
        rest = more;
    }
    Ok(())
}
