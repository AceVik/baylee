//! A deliberately narrow subset of libavcodec and its libavutil dependency.
//! Only the public C ABI of `FFmpeg` 7, 8 and 9 is supported. None of the
//! library-owned objects is allocated by size, embedded or passed by value.
#![allow(unsafe_code)]

use std::ffi::{CStr, c_char, c_int, c_void};
use std::sync::OnceLock;

use crate::linux_library::Library;

pub(super) type Ptr = *mut c_void;

// Prefixes of AVOption (opt.h), AVFrame (frame.h), AVBufferRef (buffer.h)
// and AVPacket (packet.h). Suffixes vary by ABI version and are never read.
#[repr(C)]
pub(super) struct OptionField {
    name: *const c_char,
    help: *const c_char,
    pub offset: c_int,
}

#[repr(C)]
pub(super) struct Picture {
    pub data: [*mut u8; 8],
    pub stride: [c_int; 8],
    extended: *mut *mut u8,
    pub width: c_int,
    pub height: c_int,
    samples: c_int,
    pub format: c_int,
}

#[repr(C)]
pub(super) struct Buffer {
    owner: Ptr,
    pub data: *mut u8,
    pub size: usize,
}

#[repr(C)]
pub(super) struct Packet {
    buffer: Ptr,
    pts: i64,
    dts: i64,
    pub data: *mut u8,
    pub size: c_int,
}

// The documented *public* hardware fields in libavcodec/avcodec.h,
// between err_recognition and extra_hw_frames. The decoder verifies the
// layout against all three reflected AVOptions before attaching a device.
#[repr(C)]
pub(super) struct Hardware {
    accelerator: Ptr,
    legacy: Ptr,
    frames: Ptr,
    pub device: Ptr,
    pub flags: c_int,
    pub extra: c_int,
}

macro_rules! api {
    ($($name:ident ($($arg:ty),*) $(-> $out:ty)?;)+) => {
        pub(super) struct Api {
            $(pub(super) $name: unsafe extern "C" fn($($arg),*) $(-> $out)?,)+
        }

        impl Api {
            fn symbols(library: &Library) -> Option<Self> {
                let api = Self {
                    $($name: {
                        let name = concat!(stringify!($name), "\0").as_bytes();
                        let address = library.symbol(CStr::from_bytes_with_nul(name).ok()?)?;
                        // SAFETY: POSIX dlsym supports the function pointer
                        // cast. The table below lists the public C signatures
                        // for the selected SONAME. We call only the two stable
                        // version functions until BOTH ABI majors match.
                        unsafe { std::mem::transmute::<Ptr, unsafe extern "C" fn($($arg),*) $(-> $out)?>(address.as_ptr()) }
                    },)+
                };
                // SAFETY: both version functions take no arguments and
                // return an unsigned version in all supported releases.
                let (codec, util) = unsafe { ((api.avcodec_version)(), (api.avutil_version)()) };
                let major = library.major();
                (codec >> 16 == major && util >> 16 == major - 2).then_some(api)
            }
        }
    };
}

api! {
    avcodec_version() -> u32;
    avutil_version() -> u32;
    avcodec_find_decoder_by_name(*const c_char) -> Ptr;
    avcodec_alloc_context3(Ptr) -> Ptr;
    avcodec_free_context(*mut Ptr);
    avcodec_open2(Ptr, Ptr, *mut Ptr) -> c_int;
    avcodec_flush_buffers(Ptr);
    avcodec_send_packet(Ptr, Ptr) -> c_int;
    avcodec_receive_frame(Ptr, Ptr) -> c_int;
    av_packet_alloc() -> Ptr;
    av_packet_free(*mut Ptr);
    av_new_packet(Ptr, c_int) -> c_int;
    av_frame_alloc() -> Ptr;
    av_frame_free(*mut Ptr);
    av_frame_unref(Ptr);
    av_frame_get_plane_buffer(Ptr, c_int) -> *const Buffer;
    av_opt_find(Ptr, *const c_char, *const c_char, c_int, c_int) -> *const OptionField;
    av_opt_set_int(Ptr, *const c_char, i64, c_int) -> c_int;
    av_get_pix_fmt(*const c_char) -> c_int;
    av_hwdevice_find_type_by_name(*const c_char) -> c_int;
    av_hwdevice_ctx_create(*mut Ptr, c_int, *const c_char, Ptr, c_int) -> c_int;
    av_hwframe_transfer_data(Ptr, Ptr, c_int) -> c_int;
}

pub(super) fn system() -> Option<&'static Api> {
    static API: OnceLock<Option<Api>> = OnceLock::new();
    API.get_or_init(|| Api::symbols(&Library::avcodec(&[63, 62, 61])?))
        .as_ref()
}
