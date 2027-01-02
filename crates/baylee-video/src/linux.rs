//! The distribution's own `FFmpeg` libraries: what is used of them by whoever
//! codes, reads files or makes sound here.
#![allow(unsafe_code)]

pub(crate) mod codec;
pub(crate) mod filter;

use std::ffi::{CStr, c_char, c_int, c_void};

use crate::encode::Refused;

pub(crate) type Ptr = *mut c_void;

/// `AVERROR_EOF`.
pub(crate) const END: c_int = -0x2046_4F45;

pub(crate) fn check(what: &'static str, code: c_int) -> Result<(), Refused> {
    if code < 0 {
        Err(Refused { what, code })
    } else {
        Ok(())
    }
}

pub(crate) const fn missing(what: &'static str) -> Refused {
    Refused { what, code: 0 }
}

/// The beginning of an `AVOption`.
#[repr(C)]
pub(crate) struct Field {
    name: *const c_char,
    help: *const c_char,
    pub offset: c_int,
}

/// The beginning of an `AVFrame`, the same in all versions.
#[repr(C)]
pub(crate) struct Frame {
    pub data: [*mut u8; 8],
    pub pitch: [c_int; 8],
    extended: Ptr,
    pub wide: c_int,
    pub high: c_int,
    pub samples: c_int,
    pub format: c_int,
}

/// The beginning of an `AVPacket`, the same in all versions.
#[repr(C)]
pub(crate) struct Output {
    buffer: Ptr,
    pub pts: i64,
    dts: i64,
    pub data: *const u8,
    pub len: c_int,
}

/// The beginning of an `AVBufferRef`.
#[repr(C)]
pub(crate) struct Buffer {
    owner: Ptr,
    pub data: *mut u8,
    pub len: usize,
}

/// What the library says about one of an object's own settings.
///
/// # Safety
///
/// `object` is a live object of the library whose function this is, one that
/// has options.
unsafe fn field<'a>(find: Find, object: Ptr, name: &CStr) -> Option<&'a Field> {
    // SAFETY: as the caller says; both names end with a zero or are none. Only
    // the object itself is searched, and the answer lives as long as the library.
    unsafe { find(object, name.as_ptr(), std::ptr::null(), 0, 0).as_ref() }
}

/// `av_opt_find`.
type Find = unsafe extern "C" fn(Ptr, *const c_char, *const c_char, c_int, c_int) -> *const Field;

/// A struct of a library's functions, by the signatures of the public headers.
macro_rules! api {
    ($api:ident { $($name:ident($($arg:ty),*) $(-> $out:ty)?;)+ }) => {
        pub(crate) struct $api {
            pub major: u32,
            $(pub $name: unsafe extern "C" fn($($arg),*) $(-> $out)?,)+
        }

        impl $api {
            /// Finds them all. Nothing may be called but what says a version
            /// until that is known to be one whose headers were read.
            fn symbols(library: &Library) -> Option<Self> {
                Some(Self { major: library.major(), $($name: {
                    let name = concat!(stringify!($name), "\0").as_bytes();
                    let place = library.symbol(std::ffi::CStr::from_bytes_with_nul(name).ok()?)?;
                    // SAFETY: the signatures are the public headers'.
                    unsafe {
                        std::mem::transmute::<
                            super::Ptr,
                            unsafe extern "C" fn($($arg),*) $(-> $out)?,
                        >(place.as_ptr())
                    }
                },)+ })
            }
        }
    };
}
pub(crate) use api;
