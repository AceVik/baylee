//! What is used of the kernel's `linux/videodev2.h`, as it lies in memory.
//!
//! The kernel reads and writes these structs in place, and the number of each
//! call holds their size, so a wrong one is refused and never misread. The
//! numbers are compared with the header's in the tests.

use std::{
    ffi::{c_int, c_ulong},
    fs::File,
    io,
    os::fd::AsRawFd,
};

/// `V4L2_BUF_TYPE_VIDEO_CAPTURE`.
pub const ONE_PLANE: u32 = 1;
/// `V4L2_BUF_TYPE_VIDEO_CAPTURE_MPLANE`, where planes may lie apart.
pub const MORE_PLANES: u32 = 9;
/// `V4L2_MEMORY_MMAP`.
pub const MAPPED: u32 = 1;

/// `V4L2_CAP_VIDEO_CAPTURE`.
pub const CAN_CAPTURE: u32 = 0x1;
/// `V4L2_CAP_VIDEO_CAPTURE_MPLANE`.
pub const CAN_CAPTURE_PLANES: u32 = 0x1000;
/// `V4L2_CAP_STREAMING`.
pub const CAN_STREAM: u32 = 0x0400_0000;
/// `V4L2_CAP_DEVICE_CAPS`.
pub const SAYS_NODE: u32 = 0x8000_0000;

/// `V4L2_BUF_FLAG_ERROR`.
pub const SPOILT: u32 = 0x40;
/// `V4L2_BUF_FLAG_TIMESTAMP_MASK`.
pub const CLOCK: u32 = 0xe000;
/// `V4L2_BUF_FLAG_TIMESTAMP_MONOTONIC`.
pub const MONOTONIC: u32 = 0x2000;
/// `V4L2_CAP_TIMEPERFRAME`.
pub const TAKES_PACE: u32 = 0x1000;

/// `V4L2_CID_EXPOSURE_AUTO_PRIORITY`: whether a picture in dim light may take
/// longer than its turn.
pub const SLOW_IN_THE_DARK: u32 = 0x009a_0903;
/// `V4L2_CID_CAMERA_ORIENTATION`: front, back or on a cable.
pub const LOOKS: u32 = 0x009a_0922;
/// `V4L2_CID_CAMERA_SENSOR_ROTATION`: degrees against the clock.
pub const ROTATED: u32 = 0x009a_0923;

/// The four letters of a pixel format.
pub const fn code(letters: [u8; 4]) -> u32 {
    u32::from_le_bytes(letters)
}

/// `v4l2_capability`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Capability {
    driver: [u8; 16],
    pub card: [u8; 32],
    pub bus: [u8; 32],
    version: u32,
    pub device: u32,
    pub node: u32,
    reserved: [u32; 3],
}

/// `v4l2_fmtdesc`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Coding {
    pub index: u32,
    pub kind: u32,
    flags: u32,
    description: [u8; 32],
    pub code: u32,
    bus_code: u32,
    reserved: [u32; 3],
}

/// `v4l2_frmsizeenum`. `says`: width and height, or the least, the most and
/// the step of first the width, then the height.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sizes {
    pub index: u32,
    pub code: u32,
    pub kind: u32,
    pub says: [u32; 6],
    reserved: [u32; 2],
}

/// `v4l2_frmivalenum`. `says`: seconds as a fraction, or the least, the most
/// and the step of them.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Intervals {
    pub index: u32,
    pub code: u32,
    pub wide: u32,
    pub high: u32,
    pub kind: u32,
    pub says: [[u32; 2]; 3],
    reserved: [u32; 2],
}

/// Both of the above list one after the other.
pub const EACH: u32 = 1;

/// `v4l2_pix_format`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Single {
    pub wide: u32,
    pub high: u32,
    pub code: u32,
    pub field: u32,
    pub stride: u32,
    pub len: u32,
    pub space: u32,
    private: u32,
    flags: u32,
    pub matrix: u32,
    pub range: u32,
    transfer: u32,
}

/// `v4l2_pix_format_mplane`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Several {
    pub wide: u32,
    pub high: u32,
    pub code: u32,
    pub field: u32,
    pub space: u32,
    pub planes: [PlaneFormat; 8],
    pub count: u8,
    flags: u8,
    pub matrix: u8,
    pub range: u8,
    transfer: u8,
    reserved: [u8; 7],
}

/// `v4l2_plane_pix_format`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlaneFormat {
    pub len: u32,
    pub stride: u32,
    reserved: [u16; 6],
}

/// `v4l2_format`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Format {
    pub kind: u32,
    pub of: FormatOf,
}

/// Its union. Whole numbers all of them, so any may be read.
#[repr(C)]
#[derive(Clone, Copy)]
pub union FormatOf {
    pub single: Single,
    pub several: Several,
    whole: [u64; 25],
}

/// `v4l2_streamparm`, with `v4l2_captureparm` in it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pace {
    pub kind: u32,
    pub can: u32,
    mode: u32,
    pub interval: [u32; 2],
    rest: [u32; 46],
}

/// `v4l2_requestbuffers`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Request {
    pub count: u32,
    pub kind: u32,
    pub memory: u32,
    can: u32,
    flags: u32,
}

/// `v4l2_buffer`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Buffer {
    pub index: u32,
    pub kind: u32,
    pub used: u32,
    pub flags: u32,
    field: u32,
    pub seconds: libc::timeval,
    code: [u32; 4],
    pub sequence: u32,
    pub memory: u32,
    pub place: Place,
    pub len: u32,
    reserved: u32,
    request: i32,
}

/// Where a buffer's memory is.
#[repr(C)]
#[derive(Clone, Copy)]
pub union Place {
    pub offset: u32,
    pub planes: *mut PlaneBuffer,
    whole: u64,
}

/// `v4l2_plane`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlaneBuffer {
    pub used: u32,
    pub len: u32,
    pub offset: u32,
    other_half: u32,
    pub start: u32,
    reserved: [u32; 11],
}

/// `v4l2_control`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Control {
    pub id: u32,
    pub value: i32,
}

/// Structs of whole numbers that may be zero, and addresses that may be null.
pub trait Zeroed: Copy {
    fn zeroed() -> Self {
        // SAFETY: only for the structs below, and zero is a value of each.
        unsafe { std::mem::zeroed() }
    }
}

macro_rules! calls {
    ($($name:ident: $way:literal $number:literal $of:ty;)+) => {
        $(pub const $name: Call<$of> = Call::new($way, $number);)+
    };
}

macro_rules! zeroed {
    ($($of:ty)+) => { $(impl Zeroed for $of {})+ };
}

zeroed! { Capability Coding Sizes Intervals Format Pace Request Buffer PlaneBuffer }

/// The number of a call, and what it takes.
pub struct Call<T>(c_ulong, std::marker::PhantomData<T>);

impl<T> Call<T> {
    /// `_IOC`: the kernel reads (1) or writes (2) the value, or both.
    pub const fn new(way: c_ulong, number: c_ulong) -> Self {
        let size = size_of::<T>() as c_ulong;
        Self(
            way << 30 | size << 16 | (b'V' as c_ulong) << 8 | number,
            std::marker::PhantomData,
        )
    }
}

calls! {
    QUERYCAP: 2 0 Capability;
    ENUM_FMT: 3 2 Coding;
    S_FMT: 3 5 Format;
    REQBUFS: 3 8 Request;
    QUERYBUF: 3 9 Buffer;
    QBUF: 3 15 Buffer;
    DQBUF: 3 17 Buffer;
    STREAMON: 1 18 c_int;
    STREAMOFF: 1 19 c_int;
    S_PARM: 3 22 Pace;
    G_CTRL: 3 27 Control;
    S_CTRL: 3 28 Control;
    TRY_FMT: 3 64 Format;
    ENUM_FRAMESIZES: 3 74 Sizes;
    ENUM_FRAMEINTERVALS: 3 75 Intervals;
}

/// Calls the driver, again if a signal came between.
pub fn call<T>(node: &File, call: &Call<T>, value: &mut T) -> io::Result<()> {
    loop {
        // SAFETY: the number says the size of `T`, and the kernel reads and
        // writes no more than that. A buffer's planes are the one address in
        // any of them, which `Buffer`'s makers answer for.
        let done = unsafe { libc::ioctl(node.as_raw_fd(), call.0 as _, &raw mut *value) };
        if done >= 0 {
            return Ok(());
        }
        let error = io::Error::last_os_error();
        if error.kind() != io::ErrorKind::Interrupted {
            return Err(error);
        }
    }
}

/// What one of the camera's settings is, if it has it.
pub fn setting(node: &File, id: u32) -> Option<i32> {
    let mut control = Control { id, value: 0 };
    call(node, &G_CTRL, &mut control).ok()?;
    Some(control.value)
}

/// Changes one of the camera's settings.
pub fn set(node: &File, id: u32, value: i32) -> io::Result<()> {
    call(node, &S_CTRL, &mut Control { id, value })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a C compiler makes of the header on x86-64 and ARM64.
    #[test]
    fn the_numbers_are_the_kernels() {
        let all = [
            (QUERYCAP.0, 0x8068_5600),
            (ENUM_FMT.0, 0xc040_5602),
            (S_FMT.0, 0xc0d0_5605),
            (REQBUFS.0, 0xc014_5608),
            (QUERYBUF.0, 0xc058_5609),
            (QBUF.0, 0xc058_560f),
            (DQBUF.0, 0xc058_5611),
            (STREAMON.0, 0x4004_5612),
            (STREAMOFF.0, 0x4004_5613),
            (S_PARM.0, 0xc0cc_5616),
            (G_CTRL.0, 0xc008_561b),
            (S_CTRL.0, 0xc008_561c),
            (TRY_FMT.0, 0xc0d0_5640),
            (ENUM_FRAMESIZES.0, 0xc02c_564a),
            (ENUM_FRAMEINTERVALS.0, 0xc034_564b),
        ];
        for (ours, kernels) in all {
            assert_eq!(ours, kernels, "{ours:#x}");
        }
        assert_eq!(size_of::<Single>(), 48);
        assert_eq!(size_of::<Several>(), 192);
        assert_eq!(size_of::<PlaneBuffer>(), 64);
        assert_eq!(std::mem::offset_of!(Format, of), 8);
        assert_eq!(std::mem::offset_of!(Buffer, seconds), 24);
        assert_eq!(std::mem::offset_of!(Buffer, place), 64);
        assert_eq!(std::mem::offset_of!(Pace, interval), 12);
    }
}
