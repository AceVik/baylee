//! AAC by the distribution's own `libavcodec`.

#![allow(unsafe_code)]

use std::{
    ffi::{CStr, CString},
    ptr::{null, null_mut},
};

use super::{Track, bits, missing};
use crate::{
    encode::Refused,
    file::RATE,
    linux::{
        END, Frame, Output, Ptr, check,
        codec::{Api, Places, system},
    },
};

/// `AV_SAMPLE_FMT_FLTP`: 32-bit numbers, each channel for itself.
const APART: i32 = 8;
/// Samples of a channel in a packet.
const EACH: usize = 1024;

struct Session {
    api: &'static Api,
    places: Places,
    context: Ptr,
    frame: *mut Frame,
    packet: *mut Output,
    channels: usize,
}

impl Drop for Session {
    fn drop(&mut self) {
        // SAFETY: each place holds an object of ours or null, which the
        // library takes for nothing.
        unsafe {
            (self.api.avcodec_free_context)(&raw mut self.context);
            (self.api.av_packet_free)(&raw mut self.packet);
            (self.api.av_frame_free)(&raw mut self.frame);
        }
    }
}

impl Session {
    fn open(channels: u8) -> Result<Self, Refused> {
        let api = system().ok_or(missing("the system's libavcodec"))?;
        // SAFETY: a name that ends with a zero, and functions that only make
        // objects. Whatever is null is refused before it is used.
        let session = unsafe {
            let encoder = (api.avcodec_find_encoder_by_name)(c"aac".as_ptr());
            if encoder.is_null() {
                return Err(missing("AAC"));
            }
            let context = (api.avcodec_alloc_context3)(encoder);
            if context.is_null() {
                return Err(missing("memory"));
            }
            let Some(places) = api.places(context) else {
                let mut context = context;
                (api.avcodec_free_context)(&raw mut context);
                return Err(missing("a layout we know"));
            };
            Self {
                api,
                places,
                context,
                frame: (api.av_frame_alloc)(),
                packet: (api.av_packet_alloc)(),
                channels: channels.into(),
            }
        };
        if session.frame.is_null() || session.packet.is_null() {
            return Err(missing("memory"));
        }
        session.set(c"b", bits(channels))?;
        session.set(c"time_base", format_args!("1/{RATE}"))?;
        let places = session.places;
        // SAFETY: `places` has compared where things lie with what the library
        // says: the rate and, behind it, the kind of samples. Both objects are
        // live and ours alone. What is written into a layout's place is what
        // the library itself makes for so many channels.
        unsafe {
            let sound = session.context.byte_add(places.sound).cast::<[i32; 2]>();
            sound.write([RATE.cast_signed(), APART]);
            let layout = session.context.byte_add(places.layout);
            (api.av_channel_layout_default)(layout, channels.into());
            check(
                "a session",
                (api.avcodec_open2)(session.context, null_mut(), null_mut()),
            )?;
            let frame = &mut *session.frame;
            frame.samples = EACH as i32;
            frame.format = APART;
            let frame: Ptr = session.frame.cast();
            frame
                .byte_add(places.frame_sound)
                .cast::<i32>()
                .write(RATE.cast_signed());
            (api.av_channel_layout_default)(frame.byte_add(places.frame_layout), channels.into());
            check(
                "memory for sound",
                (api.av_frame_get_buffer)(session.frame, 0),
            )?;
        }
        Ok(session)
    }

    fn set(&self, name: &'static CStr, value: impl std::fmt::Display) -> Result<(), Refused> {
        let value = CString::new(value.to_string()).map_err(|_| missing("a setting"))?;
        // SAFETY: a live context whose options are searched by name. Both
        // words live until the call returns.
        let code = unsafe { (self.api.av_opt_set)(self.context, name.as_ptr(), value.as_ptr(), 1) };
        check(name.to_str().unwrap_or("a setting"), code)
    }

    /// The next 1,024 samples of each channel. What is missing is silent.
    fn push(&mut self, at: usize, samples: &[f32], out: &mut Track) -> Result<(), Refused> {
        // SAFETY: a frame of ours whose memory `open` has made.
        check("writing sound", unsafe {
            (self.api.av_frame_make_writable)(self.frame)
        })?;
        for channel in 0..self.channels {
            // SAFETY: the library made a plane of so many samples for each
            // channel, aligned for more than they need, and nobody else has
            // them now.
            let plane = unsafe {
                let data = (&(*self.frame).data)[channel];
                if data.is_null() {
                    return Err(missing("memory for sound"));
                }
                std::slice::from_raw_parts_mut(data.cast::<std::ffi::c_void>().cast::<f32>(), EACH)
            };
            let mut own = samples.iter().skip(channel).step_by(self.channels);
            plane.fill_with(|| own.next().copied().unwrap_or(0.));
        }
        // SAFETY: a live frame, whose time lies there in all versions.
        unsafe {
            let pts = self.frame.byte_add(self.places.pts).cast::<i64>();
            pts.write(at as i64);
        }
        self.send(self.frame, out)
    }

    fn send(&mut self, frame: *const Frame, out: &mut Track) -> Result<(), Refused> {
        // SAFETY: a live context, and a frame or null, which asks for the rest.
        check("sound", unsafe {
            (self.api.avcodec_send_frame)(self.context, frame)
        })?;
        loop {
            // SAFETY: a live context and packet.
            let code = unsafe { (self.api.avcodec_receive_packet)(self.context, self.packet) };
            if code == -libc::EAGAIN || code == END {
                return Ok(());
            }
            check("coded sound", code)?;
            // SAFETY: filled by the call, and its data stays until `unref`.
            unsafe {
                let packet = &*self.packet;
                let len = usize::try_from(packet.len).unwrap_or(0);
                if packet.data.is_null() || len == 0 || len > 8192 {
                    return Err(missing("coded sound"));
                }
                if out.packets.is_empty() {
                    // It begins before the sound does.
                    out.skip = u16::try_from(-packet.pts).unwrap_or(0);
                }
                let coded = std::slice::from_raw_parts(packet.data, len);
                out.packets.push(coded.to_vec());
                (self.api.av_packet_unref)(self.packet);
            }
        }
    }
}

pub(super) fn aac(channels: u8, samples: &[f32]) -> Result<Track, Refused> {
    let mut session = Session::open(channels)?;
    let mut track = Track {
        channels,
        skip: 0,
        packets: Vec::new(),
    };
    for (at, piece) in samples.chunks(EACH * usize::from(channels)).enumerate() {
        session.push(at * EACH, piece, &mut track)?;
    }
    session.send(null(), &mut track)?;
    Ok(track)
}
