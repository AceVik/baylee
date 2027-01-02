//! What is used of `libavcodec` 60 to 63 (`FFmpeg` 6, 7, 8 and 9) and its
//! `libavutil`, on machines with eight-byte pointers.
//!
//! The library makes every object itself. What lies where in them was read
//! off the public headers of 6.1, 7.1, 8.0, 8.1 and 9.0 by a program of
//! `offsetof`s, and [`Api::places`] compares it with what the library says
//! about its own options before anything is written.

use std::{
    ffi::{c_char, c_int},
    sync::OnceLock,
};

use baylee_avif::linux_library::Library;

use super::{Field, Frame, Output, Ptr, api, field};

/// Where the rest lies, in bytes from each object's start.
#[derive(Clone, Copy)]
pub(crate) struct Places {
    /// `AVCodecContext.framerate`, two numbers.
    pub rate: usize,
    /// `AVCodecContext.hw_frames_ctx`.
    pub pool: usize,
    /// `AVCodecContext.hw_device_ctx`, right before `hwaccel_flags`.
    pub device: usize,
    /// `AVCodecContext.sample_rate`, with `sample_fmt` behind it.
    pub sound: usize,
    /// `AVCodecContext.ch_layout`.
    pub layout: usize,
    /// `AVFrame.pict_type`.
    pub kind: usize,
    /// `AVFrame.pts`.
    pub pts: usize,
    /// `AVFrame.sample_rate`.
    pub frame_sound: usize,
    /// `AVFrame.ch_layout`.
    pub frame_layout: usize,
    /// `AVHWFramesContext.format`, before `sw_format`, `width` and `height`.
    pub pool_format: usize,
    /// What the options `time_base`, `max_pixels` and `hwaccel_flags` say.
    known: [usize; 3],
}

const fn places(major: u32) -> Places {
    if major == 60 {
        Places {
            rate: 704,
            pool: 840,
            device: 864,
            sound: 352,
            layout: 912,
            kind: 124,
            pts: 136,
            frame_sound: 208,
            frame_layout: 448,
            pool_format: 68,
            known: [100, 856, 872],
        }
    } else {
        let old = major == 61;
        Places {
            rate: 100,
            pool: 552,
            device: 560,
            sound: 344,
            layout: 352,
            kind: if old { 124 } else { 120 },
            pts: 136,
            frame_sound: if old { 192 } else { 180 },
            frame_layout: if old { 408 } else { 384 },
            pool_format: 60,
            known: [84, 792, 568],
        }
    }
}

api! { Api {
    avcodec_version() -> u32;
    avutil_version() -> u32;
    avcodec_find_encoder_by_name(*const c_char) -> Ptr;
    avcodec_find_decoder_by_name(*const c_char) -> Ptr;
    avcodec_send_packet(Ptr, *const Output) -> c_int;
    avcodec_receive_frame(Ptr, *mut Frame) -> c_int;
    avcodec_flush_buffers(Ptr);
    avcodec_alloc_context3(Ptr) -> Ptr;
    avcodec_open2(Ptr, Ptr, *mut Ptr) -> c_int;
    avcodec_free_context(*mut Ptr);
    avcodec_send_frame(Ptr, *const Frame) -> c_int;
    avcodec_receive_packet(Ptr, *mut Output) -> c_int;
    av_frame_alloc() -> *mut Frame;
    av_frame_free(*mut *mut Frame);
    av_frame_unref(*mut Frame);
    av_frame_get_buffer(*mut Frame, c_int) -> c_int;
    av_frame_make_writable(*mut Frame) -> c_int;
    av_frame_get_plane_buffer(*mut Frame, c_int) -> Ptr;
    av_packet_alloc() -> *mut Output;
    av_new_packet(*mut Output, c_int) -> c_int;
    av_packet_free(*mut *mut Output);
    av_packet_unref(*mut Output);
    av_opt_find(Ptr, *const c_char, *const c_char, c_int, c_int) -> *const Field;
    av_opt_set(Ptr, *const c_char, *const c_char, c_int) -> c_int;
    av_get_pix_fmt(*const c_char) -> c_int;
    av_log_set_level(c_int);
    av_hwdevice_find_type_by_name(*const c_char) -> c_int;
    av_hwdevice_ctx_create(*mut Ptr, c_int, *const c_char, Ptr, c_int) -> c_int;
    av_hwframe_ctx_alloc(Ptr) -> Ptr;
    av_hwframe_ctx_init(Ptr) -> c_int;
    av_hwframe_get_buffer(Ptr, *mut Frame, c_int) -> c_int;
    av_hwframe_transfer_data(*mut Frame, *const Frame, c_int) -> c_int;
    av_hwframe_map(*mut Frame, *const Frame, c_int) -> c_int;
    av_buffer_unref(*mut Ptr);
    av_buffer_ref(Ptr) -> Ptr;
    av_channel_layout_default(Ptr, c_int);
}}

impl Api {
    /// Where things lie in this version, if the library itself agrees.
    ///
    /// # Safety
    ///
    /// `context` is a live `AVCodecContext` of this library.
    pub(crate) unsafe fn places(&self, context: Ptr) -> Option<Places> {
        let places = places(self.major);
        let [base, pixels, flags] = places.known;
        for (name, known) in [
            (c"time_base", base),
            (c"max_pixels", pixels),
            (c"hwaccel_flags", flags),
            (c"ar", places.sound),
        ] {
            // SAFETY: a live context, which is an object with options.
            let field = unsafe { field(self.av_opt_find, context, name) }?;
            if usize::try_from(field.offset) != Ok(known) {
                return None;
            }
        }
        Some(places)
    }
}

/// The system's library, found once.
pub(crate) fn system() -> Option<&'static Api> {
    static API: OnceLock<Option<Api>> = OnceLock::new();
    API.get_or_init(|| {
        let api = Api::symbols(&Library::avcodec(&[63, 62, 61, 60])?)?;
        // SAFETY: both take nothing and answer with a number.
        let (codec, util) = unsafe { ((api.avcodec_version)(), (api.avutil_version)()) };
        if codec >> 16 != api.major || util >> 16 != api.major - 2 {
            return None;
        }
        // SAFETY: takes a number. Nothing but what ends the process is worth a line.
        unsafe { (api.av_log_set_level)(0) };
        Some(api)
    })
    .as_ref()
}
