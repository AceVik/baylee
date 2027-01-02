//! NVIDIA's encoder, and that of AMD and Intel through VA-API, both by the
//! distribution's `libavcodec`.

#![allow(unsafe_code)]

mod abi;

use std::{
    ffi::{CStr, CString},
    ptr::{null, null_mut},
};

use self::abi::{Api, Buffer, Frame, Output, Places, Ptr};
use super::{Aim, Config, Encoder, Packet, Refused};
use crate::{Codec, frame::Planes};

/// At the latest after so many seconds a file can be entered.
const KEY_SECONDS: u32 = 5;
/// No picture of ours is larger once it is coded.
const MOST_CODED: i32 = 32 << 20;
/// `AVERROR_EOF`.
const END: i32 = -0x2046_4F45;

/// Who codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Maker {
    Nvidia,
    /// Whatever the system's VA-API driver reaches: AMD, Intel.
    Vaapi,
}

fn check(what: &'static str, code: i32) -> Result<(), Refused> {
    if code < 0 {
        Err(Refused { what, code })
    } else {
        Ok(())
    }
}

const fn missing(what: &'static str) -> Refused {
    Refused { what, code: 0 }
}

pub(super) struct Session {
    api: &'static Api,
    places: Places,
    context: Ptr,
    /// A picture in memory, in the encoder's own layout.
    host: *mut Frame,
    /// The same on the card, where the encoder wants it there itself.
    card: *mut Frame,
    packet: *mut Output,
    pool: Ptr,
    device: Ptr,
    config: Config,
    /// What the encoder is told a picture's size is.
    coded: (u32, u32),
    deep: bool,
}

// SAFETY: the library's objects may be used from any thread, one at a time,
// and `&mut self` is all that reaches them.
unsafe impl Send for Session {}

impl Drop for Session {
    fn drop(&mut self) {
        // SAFETY: each place holds an object of ours or null, which the
        // library takes for nothing. The context goes before what it refers to.
        unsafe {
            (self.api.avcodec_free_context)(&raw mut self.context);
            (self.api.av_packet_free)(&raw mut self.packet);
            (self.api.av_frame_free)(&raw mut self.card);
            (self.api.av_frame_free)(&raw mut self.host);
            (self.api.av_buffer_unref)(&raw mut self.pool);
            (self.api.av_buffer_unref)(&raw mut self.device);
        }
    }
}

impl Session {
    pub(super) fn open(maker: Maker, codec: Codec, config: Config) -> Result<Self, Refused> {
        // H.264 in ten bits is decoded by next to nothing.
        let deep = codec != Codec::H264;
        let mut session = Self::new(maker, codec, config, deep)?;
        let (wide, high) = session.coded;
        let format = if deep { c"p010le" } else { c"nv12" };
        session.set(c"video_size", &format!("{wide}x{high}"))?;
        session.set(c"time_base", "1/1000")?;
        session.set(c"g", &(config.rate * KEY_SECONDS).to_string())?;
        // BT.709 in limited range, by the numbers of the standards.
        for name in [
            c"colorspace",
            c"color_primaries",
            c"color_trc",
            c"color_range",
        ] {
            session.set(name, "1")?;
        }
        // SAFETY: `new` has compared the places with the library's own
        // answers: two numbers lie there. The context is ours alone.
        unsafe {
            let rate = session
                .context
                .byte_add(session.places.rate)
                .cast::<[i32; 2]>();
            rate.write([config.rate.cast_signed(), 1]);
            // SAFETY: a fresh picture of the library's, whose beginning is known.
            let host = &mut *session.host;
            host.wide = wide.cast_signed();
            host.high = high.cast_signed();
            host.format = (session.api.av_get_pix_fmt)(format.as_ptr());
        }
        match maker {
            Maker::Nvidia => {
                session.set(c"pixel_format", if deep { "p010le" } else { "nv12" })?;
                session.nvidia(codec)?;
            }
            Maker::Vaapi => {
                session.set(c"pixel_format", "vaapi")?;
                session.pool()?;
                session.vaapi(codec)?;
            }
        }
        // SAFETY: a context with everything set that the encoder asks for,
        // and a picture whose size and format are known.
        unsafe {
            check(
                "a session",
                (session.api.avcodec_open2)(session.context, null_mut(), null_mut()),
            )?;
            check(
                "a picture's memory",
                (session.api.av_frame_get_buffer)(session.host, 0),
            )?;
        }
        Ok(session)
    }

    fn new(maker: Maker, codec: Codec, config: Config, deep: bool) -> Result<Self, Refused> {
        let api = abi::system().ok_or(missing("the system's libavcodec"))?;
        let name = match (maker, codec) {
            (Maker::Nvidia, Codec::Av1) => c"av1_nvenc",
            (Maker::Nvidia, Codec::H265) => c"hevc_nvenc",
            (Maker::Nvidia, Codec::H264) => c"h264_nvenc",
            (Maker::Vaapi, Codec::Av1) => c"av1_vaapi",
            (Maker::Vaapi, Codec::H265) => c"hevc_vaapi",
            (Maker::Vaapi, Codec::H264) => c"h264_vaapi",
        };
        // SAFETY: a name that ends with a zero, and functions that only make
        // objects. Whatever is null is refused before it is used.
        unsafe {
            let encoder = (api.avcodec_find_encoder_by_name)(name.as_ptr());
            if encoder.is_null() {
                return Err(missing("this encoder"));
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
            let session = Self {
                api,
                places,
                context,
                host: (api.av_frame_alloc)(),
                card: (api.av_frame_alloc)(),
                packet: (api.av_packet_alloc)(),
                pool: null_mut(),
                device: null_mut(),
                config,
                coded: match (maker, codec) {
                    // AMD's chips write AV1 in blocks of 64 by 16, and what
                    // is too much stays black and counts as picture. So the
                    // blocks are filled here, and the file says what to cut.
                    (Maker::Vaapi, Codec::Av1) => (
                        config.size.wide.next_multiple_of(64),
                        config.size.high.next_multiple_of(16),
                    ),
                    _ => (config.size.wide, config.size.high),
                },
                deep,
            };
            if session.host.is_null() || session.card.is_null() || session.packet.is_null() {
                return Err(missing("memory"));
            }
            Ok(session)
        }
    }

    fn set(&mut self, name: &'static CStr, value: &str) -> Result<(), Refused> {
        let value = CString::new(value).map_err(|_| missing("a setting"))?;
        // SAFETY: a live context whose options, and its encoder's, are
        // searched by name. Both words live until the call returns.
        let code = unsafe { (self.api.av_opt_set)(self.context, name.as_ptr(), value.as_ptr(), 1) };
        check(name.to_str().unwrap_or("a setting"), code)
    }

    /// For what older versions of the library or the driver do not know.
    fn wish(&mut self, name: &'static CStr, value: &str) {
        let _ = self.set(name, value);
    }

    fn nvidia(&mut self, codec: Codec) -> Result<(), Refused> {
        self.set(c"forced-idr", "1")?;
        match self.config.aim {
            Aim::Live(bits) => {
                self.set(c"preset", "p4")?;
                self.set(c"tune", "ull")?;
                self.set(c"rc", "cbr")?;
                self.set(c"b", &bits.to_string())?;
                self.set(c"bf", "0")?;
                self.set(c"delay", "0")?;
                self.wish(c"zerolatency", "1");
                return Ok(());
            }
            Aim::Quality(level) => {
                self.set(c"rc", "vbr")?;
                self.set(c"b", "0")?;
                self.set(c"cq", &nvidia_level(codec, level))?;
            }
            Aim::Bits(bits) => {
                self.set(c"rc", "vbr")?;
                self.set(c"b", &bits.to_string())?;
            }
        }
        // Above 1080p the slowest presets cost a third of the speed and gain
        // nothing that can be measured.
        let large = self.config.size.area() > 1920 * 1088;
        self.set(c"preset", if large { "p5" } else { "p7" })?;
        self.set(c"tune", "hq")?;
        self.set(c"bf", "3")?;
        self.wish(c"b_ref_mode", "middle");
        self.wish(c"multipass", "fullres");
        self.wish(c"rc-lookahead", "32");
        // The two codecs spell it differently.
        self.wish(c"spatial-aq", "1");
        self.wish(c"spatial_aq", "1");
        self.wish(c"temporal-aq", "1");
        self.wish(c"temporal_aq", "1");
        Ok(())
    }

    fn vaapi(&mut self, codec: Codec) -> Result<(), Refused> {
        match self.config.aim {
            Aim::Live(bits) => {
                self.set(c"async_depth", "1")?;
                self.set(c"bf", "0")?;
                self.set(c"rc_mode", "CBR")?;
                self.set(c"b", &bits.to_string())?;
            }
            Aim::Quality(level) => {
                self.careful(codec)?;
                self.set(c"rc_mode", "CQP")?;
                self.set(c"global_quality", &vaapi_level(codec, level))?;
            }
            Aim::Bits(bits) => {
                self.careful(codec)?;
                self.set(c"rc_mode", "VBR")?;
                self.set(c"b", &bits.to_string())?;
                self.set(c"maxrate", &(u64::from(bits) * 3 / 2).to_string())?;
            }
        }
        Ok(())
    }

    /// How a file is made when it may take a little longer.
    fn careful(&mut self, codec: Codec) -> Result<(), Refused> {
        self.set(c"async_depth", "4")?;
        // For AMD this is a row of bits: 1 that they are meant at all, 2 and 4
        // how carefully it looks (5 for AV1: 7 % less data at 720p, still
        // twice the speed of a 4K video; 7 for the others, 5 % less at 4K).
        // Other drivers know a scale up to 7, whose ends are fast and small.
        self.wish(
            c"compression_level",
            if codec == Codec::Av1 { "5" } else { "7" },
        );
        Ok(())
    }

    /// Pictures on the card for the encoder to read from.
    fn pool(&mut self) -> Result<(), Refused> {
        // SAFETY: each object is made by the library, asked whether it is
        // there, and kept in a place that `drop` empties. The pool's numbers
        // lie where the headers of this version put them, and may be written
        // until it is set up.
        unsafe {
            let kind = (self.api.av_hwdevice_find_type_by_name)(c"vaapi".as_ptr());
            let device = &raw mut self.device;
            check(
                "the card",
                (self.api.av_hwdevice_ctx_create)(device, kind, null(), null_mut(), 0),
            )?;
            self.pool = (self.api.av_hwframe_ctx_alloc)(self.device);
            let buffer = self
                .pool
                .cast::<Buffer>()
                .as_ref()
                .ok_or(missing("memory"))?;
            if buffer.data.is_null() {
                return Err(missing("memory"));
            }
            let host = &*self.host;
            let card = (self.api.av_get_pix_fmt)(c"vaapi".as_ptr());
            // The library aligns the block for more, and the place is a multiple
            // of four.
            let numbers: *mut [i32; 4] = buffer.data.add(self.places.pool_format).cast();
            numbers.write([card, host.format, host.wide, host.high]);
            check(
                "pictures on the card",
                (self.api.av_hwframe_ctx_init)(self.pool),
            )?;
            let held = (self.api.av_buffer_ref)(self.pool);
            if held.is_null() {
                return Err(missing("memory"));
            }
            // The context gives this reference back itself.
            self.context
                .byte_add(self.places.pool)
                .cast::<Ptr>()
                .write(held);
        }
        Ok(())
    }

    /// Copies a picture to where the encoder reads it.
    fn fill(&mut self, planes: &Planes) -> Result<*mut Frame, Refused> {
        // SAFETY: a picture of ours whose memory `open` has made.
        check("writing a picture", unsafe {
            (self.api.av_frame_make_writable)(self.host)
        })?;
        // SAFETY: the same picture, and nobody else has it now.
        let host = unsafe { &*self.host };
        let wide = self.coded.0 as usize;
        for (plane, lines) in [planes.bright(), planes.colour()].into_iter().enumerate() {
            let pitch = usize::try_from(host.pitch[plane]).unwrap_or_default();
            if host.data[plane].is_null() || pitch < wide * if self.deep { 2 } else { 1 } {
                return Err(missing("a picture's memory"));
            }
            // The last line once more for those that fill up a block. A
            // colour's two samples stand side by side, brightness stands alone.
            let last = lines.clone().next_back();
            let high = self.coded.1 as usize >> plane;
            let lines = lines.chain(std::iter::repeat_n(last, high).flatten());
            for (at, line) in lines.take(high).enumerate() {
                // SAFETY: the library made this plane for the coded size and
                // this format: it has `high` lines, `pitch` bytes apart, and
                // a whole line fits, as just compared. Its memory is aligned
                // for far more than two bytes, and so is every line in it.
                unsafe {
                    let to = host.data[plane].add(at * pitch);
                    if self.deep {
                        filled(
                            line,
                            std::slice::from_raw_parts_mut(to.cast(), wide),
                            1 + plane,
                        );
                    } else {
                        // Only AV1 is filled up, and that is always deep.
                        crate::frame::shallow(line, std::slice::from_raw_parts_mut(to, wide));
                    }
                }
            }
        }
        if self.pool.is_null() {
            return Ok(self.host);
        }
        // SAFETY: live objects of one library. What the picture on the card
        // held before is given back first.
        unsafe {
            (self.api.av_frame_unref)(self.card);
            check(
                "a picture on the card",
                (self.api.av_hwframe_get_buffer)(self.pool, self.card, 0),
            )?;
            check(
                "bringing a picture to the card",
                (self.api.av_hwframe_transfer_data)(self.card, self.host, 0),
            )?;
        }
        Ok(self.card)
    }

    fn send(&mut self, frame: *const Frame, out: &mut Vec<Packet>) -> Result<(), Refused> {
        // SAFETY: a live context, and a picture or null, which asks for the rest.
        check("a picture", unsafe {
            (self.api.avcodec_send_frame)(self.context, frame)
        })?;
        loop {
            // SAFETY: a live context and packet.
            let code = unsafe { (self.api.avcodec_receive_packet)(self.context, self.packet) };
            if code == -libc::EAGAIN || code == END {
                return Ok(());
            }
            check("a coded picture", code)?;
            // SAFETY: filled by the call, and its data stays until `unref`.
            unsafe {
                let packet = &*self.packet;
                if packet.data.is_null() || !(1..=MOST_CODED).contains(&packet.len) {
                    return Err(missing("a coded picture"));
                }
                let coded = std::slice::from_raw_parts(packet.data, packet.len as usize).to_vec();
                out.push(Packet {
                    ms: u32::try_from(packet.pts).unwrap_or_default(),
                    coded,
                });
                (self.api.av_packet_unref)(self.packet);
            }
        }
    }
}

/// A line, and its last sample or pair again and again behind it.
fn filled(from: &[u16], to: &mut [u16], each: usize) {
    let (line, rest) = to.split_at_mut(from.len().min(to.len()));
    line.copy_from_slice(&from[..line.len()]);
    for to in rest.chunks_exact_mut(each) {
        to.copy_from_slice(&from[from.len() - each..]);
    }
}

/// The encoder's own number for a level of ours: `middle` is its 55, and a
/// level more takes `step` hundredths away. Found by comparing five clips from
/// 720p to 4K with what Apple's encoder makes of the same level.
fn own(level: u8, middle: i32, step: i32, most: i32) -> String {
    let level = i32::from(level.min(100));
    (middle - (level - 55) * step / 100)
        .clamp(1, most)
        .to_string()
}

fn nvidia_level(codec: Codec, level: u8) -> String {
    match codec {
        Codec::Av1 => own(level, 37, 80, 63),
        Codec::H265 => own(level, 29, 70, 51),
        Codec::H264 => own(level, 27, 60, 51),
    }
}

/// VA-API's AV1 counts to 255.
fn vaapi_level(codec: Codec, level: u8) -> String {
    match codec {
        Codec::Av1 => own(level, 98, 420, 255),
        Codec::H265 => own(level, 26, 60, 51),
        Codec::H264 => own(level, 24, 50, 51),
    }
}

impl Encoder for Session {
    fn push(
        &mut self,
        planes: &Planes,
        ms: u32,
        key: bool,
        out: &mut Vec<Packet>,
    ) -> Result<(), Refused> {
        if planes.size() != self.config.size {
            return Err(missing("another size"));
        }
        let frame = self.fill(planes)?;
        // SAFETY: a live picture of this library, whose two numbers lie where
        // its version's headers put them. 1 is a picture that needs no other.
        unsafe {
            frame
                .byte_add(self.places.kind)
                .cast::<i32>()
                .write(i32::from(key));
            frame
                .byte_add(self.places.pts)
                .cast::<i64>()
                .write(i64::from(ms));
        }
        self.send(frame, out)
    }

    fn finish(&mut self, out: &mut Vec<Packet>) -> Result<(), Refused> {
        self.send(null(), out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_filled_with_its_last_sample_or_pair() {
        let mut to = [0; 8];
        filled(&[1, 2, 3, 4], &mut to, 1);
        assert_eq!(to, [1, 2, 3, 4, 4, 4, 4, 4]);
        filled(&[1, 2, 3, 4], &mut to, 2);
        assert_eq!(to, [1, 2, 3, 4, 3, 4, 3, 4]);
    }

    #[test]
    fn a_level_more_never_costs_quality() {
        for codec in [Codec::Av1, Codec::H265, Codec::H264] {
            for number in [nvidia_level, vaapi_level] {
                let all: Vec<u32> = (0..=100)
                    .map(|l| number(codec, l).parse().unwrap())
                    .collect();
                assert!(all.is_sorted_by(|a, b| a >= b) && all[100] >= 1, "{all:?}");
            }
        }
    }
}
