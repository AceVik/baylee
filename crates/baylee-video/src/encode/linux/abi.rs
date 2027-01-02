//! What is used of `libavcodec` 60 to 63 (`FFmpeg` 6, 7, 8 and 9) and its
//! `libavutil`, on machines with eight-byte pointers.
//!
//! The library makes every object itself. What lies where in them was read
//! off the public headers of 6.1, 7.1, 8.0, 8.1 and 9.0 by a program of
//! `offsetof`s, and [`Api::places`] compares it with what the library says
//! about its own options before anything is written.

use std::{
    ffi::{CStr, c_char, c_int, c_void},
    sync::OnceLock,
};

use baylee_avif::linux_library::Library;

pub(super) type Ptr = *mut c_void;

/// The beginning of an `AVOption`.
#[repr(C)]
pub(super) struct Field {
    name: *const c_char,
    help: *const c_char,
    offset: c_int,
}

/// The beginning of an `AVFrame`, the same in all versions.
#[repr(C)]
pub(super) struct Frame {
    pub data: [*mut u8; 8],
    pub pitch: [c_int; 8],
    extended: Ptr,
    pub wide: c_int,
    pub high: c_int,
    samples: c_int,
    pub format: c_int,
}

/// The beginning of an `AVPacket`, the same in all versions.
#[repr(C)]
pub(super) struct Output {
    buffer: Ptr,
    pub pts: i64,
    dts: i64,
    pub data: *const u8,
    pub len: c_int,
}

/// The beginning of an `AVBufferRef`.
#[repr(C)]
pub(super) struct Buffer {
    owner: Ptr,
    pub data: *mut u8,
}

/// Where the rest lies, in bytes from each object's start.
#[derive(Clone, Copy)]
pub(super) struct Places {
    /// `AVCodecContext.framerate`, two numbers.
    pub rate: usize,
    /// `AVCodecContext.hw_frames_ctx`.
    pub pool: usize,
    /// `AVFrame.pict_type`.
    pub kind: usize,
    /// `AVFrame.pts`.
    pub pts: usize,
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
            kind: 124,
            pts: 136,
            pool_format: 68,
            known: [100, 856, 872],
        }
    } else {
        Places {
            rate: 100,
            pool: 552,
            kind: if major == 61 { 124 } else { 120 },
            pts: 136,
            pool_format: 60,
            known: [84, 792, 568],
        }
    }
}

macro_rules! api {
    ($($name:ident($($arg:ty),*) $(-> $out:ty)?;)+) => {
        pub(super) struct Api {
            major: u32,
            $(pub $name: unsafe extern "C" fn($($arg),*) $(-> $out)?,)+
        }

        impl Api {
            fn load(library: &Library) -> Option<Self> {
                let major = library.major();
                let api = Self { major, $($name: {
                    let name = concat!(stringify!($name), "\0").as_bytes();
                    let place = library.symbol(CStr::from_bytes_with_nul(name).ok()?)?;
                    // SAFETY: the signatures below are the public headers'.
                    // Nothing but the two version functions, which take
                    // nothing, is called before both versions are known.
                    unsafe {
                        std::mem::transmute::<Ptr, unsafe extern "C" fn($($arg),*) $(-> $out)?>(
                            place.as_ptr(),
                        )
                    }
                },)+ };
                // SAFETY: both take nothing and answer with a number.
                let (codec, util) = unsafe { ((api.avcodec_version)(), (api.avutil_version)()) };
                (codec >> 16 == major && util >> 16 == major - 2).then_some(api)
            }
        }
    };
}

api! {
    avcodec_version() -> u32;
    avutil_version() -> u32;
    avcodec_find_encoder_by_name(*const c_char) -> Ptr;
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
    av_packet_alloc() -> *mut Output;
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
    av_buffer_unref(*mut Ptr);
    av_buffer_ref(Ptr) -> Ptr;
}

impl Api {
    /// Where things lie in this version, if the library itself agrees.
    ///
    /// # Safety
    ///
    /// `context` is a live `AVCodecContext` of this library.
    pub(super) unsafe fn places(&self, context: Ptr) -> Option<Places> {
        let places = places(self.major);
        for (name, known) in [c"time_base", c"max_pixels", c"hwaccel_flags"]
            .into_iter()
            .zip(places.known)
        {
            // SAFETY: a live context, which is an object with options. Only
            // its own are searched, and the answer lives as long as the library.
            let field = unsafe { self.av_opt_find_in(context, name) }?;
            if usize::try_from(field.offset) != Ok(known) {
                return None;
            }
        }
        Some(places)
    }

    /// # Safety
    ///
    /// As [`Self::places`].
    unsafe fn av_opt_find_in(&self, context: Ptr, name: &CStr) -> Option<&Field> {
        // SAFETY: as the caller says; both names end with a zero or are none.
        unsafe { (self.av_opt_find)(context, name.as_ptr(), std::ptr::null(), 0, 0).as_ref() }
    }
}

/// The system's library, found once.
pub(super) fn system() -> Option<&'static Api> {
    static API: OnceLock<Option<Api>> = OnceLock::new();
    API.get_or_init(|| {
        let api = Api::load(&Library::avcodec(&[63, 62, 61, 60])?)?;
        // SAFETY: takes a number. Nothing but what ends the process is worth a line.
        unsafe { (api.av_log_set_level)(0) };
        Some(api)
    })
    .as_ref()
}
