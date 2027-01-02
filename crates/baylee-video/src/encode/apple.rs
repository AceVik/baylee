//! `VideoToolbox`: H.265 and H.264 in the media engine, and AV1 on the chips
//! that have it.

#![allow(unsafe_code)]

use std::{
    ffi::c_void,
    ptr::{NonNull, null_mut},
    sync::{Mutex, PoisonError},
};

use objc2_core_foundation::{CFBoolean, CFDictionary, CFNumber, CFRetained, CFString, CFType};
use objc2_core_media::{
    CMFormatDescription, CMSampleBuffer, CMTime,
    CMVideoFormatDescriptionGetH264ParameterSetAtIndex,
    CMVideoFormatDescriptionGetHEVCParameterSetAtIndex, kCMTimeInvalid, kCMTimePositiveInfinity,
    kCMVideoCodecType_H264, kCMVideoCodecType_HEVC,
};
use objc2_core_video::{
    CVAttachmentMode, CVPixelBuffer, CVPixelBufferGetBaseAddressOfPlane,
    CVPixelBufferGetBytesPerRowOfPlane, CVPixelBufferGetHeightOfPlane, CVPixelBufferGetPlaneCount,
    CVPixelBufferLockBaseAddress, CVPixelBufferLockFlags, CVPixelBufferPool,
    CVPixelBufferUnlockBaseAddress, kCVImageBufferColorPrimaries_ITU_R_709_2,
    kCVImageBufferColorPrimariesKey, kCVImageBufferTransferFunction_ITU_R_709_2,
    kCVImageBufferTransferFunctionKey, kCVImageBufferYCbCrMatrix_ITU_R_709_2,
    kCVImageBufferYCbCrMatrixKey, kCVPixelBufferHeightKey, kCVPixelBufferIOSurfacePropertiesKey,
    kCVPixelBufferPixelFormatTypeKey, kCVPixelBufferWidthKey,
    kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange,
    kCVPixelFormatType_420YpCbCr10BiPlanarVideoRange,
};
use objc2_video_toolbox::{
    VTCompressionSession, VTEncodeInfoFlags, VTSessionSetProperty,
    kVTCompressionPropertyKey_AllowFrameReordering, kVTCompressionPropertyKey_AverageBitRate,
    kVTCompressionPropertyKey_ColorPrimaries, kVTCompressionPropertyKey_ExpectedFrameRate,
    kVTCompressionPropertyKey_MaxKeyFrameIntervalDuration, kVTCompressionPropertyKey_ProfileLevel,
    kVTCompressionPropertyKey_Quality, kVTCompressionPropertyKey_RealTime,
    kVTCompressionPropertyKey_TransferFunction, kVTCompressionPropertyKey_YCbCrMatrix,
    kVTEncodeFrameOptionKey_ForceKeyFrame, kVTProfileLevel_H264_High_AutoLevel,
    kVTProfileLevel_HEVC_Main10_AutoLevel,
    kVTVideoEncoderSpecification_RequireHardwareAcceleratedVideoEncoder,
};

use super::{Aim, Config, Encoder, Packet, Refused};
use crate::{Codec, frame::Planes};

/// Milliseconds.
const CLOCK: i32 = 1000;
/// At the latest after so many seconds a file can be entered.
const KEY_SECONDS: f32 = 5.0;

pub type Words = CFDictionary<CFString, CFType>;

pub fn check(what: &'static str, code: i32) -> Result<(), Refused> {
    if code == 0 {
        Ok(())
    } else {
        Err(Refused { what, code })
    }
}

/// What the encoder's own thread leaves for ours.
#[derive(Default)]
struct Shelf {
    packets: Vec<Packet>,
    headers: Vec<u8>,
    failed: Option<Refused>,
}

pub(super) struct Session {
    encoder: CFRetained<VTCompressionSession>,
    pool: CFRetained<CVPixelBufferPool>,
    /// The encoder's thread holds its address until the session is gone.
    shelf: Box<Mutex<Shelf>>,
    config: Config,
    deep: bool,
}

// SAFETY: a compression session may be used from any thread, one at a time,
// and `&mut self` is all that reaches it. The shelf is behind its own lock.
unsafe impl Send for Session {}

/// Called on a thread of the encoder's, for one picture after the other.
unsafe extern "C-unwind" fn ready(
    shelf: *mut c_void,
    _: *mut c_void,
    status: i32,
    info: VTEncodeInfoFlags,
    sample: *mut CMSampleBuffer,
) {
    // SAFETY: the address `open` handed over, of a box that is dropped only
    // after `close` has had every picture handed out, this one among them, or
    // after nothing went in. If that is not certain the box is never dropped.
    let shelf = unsafe { &*shelf.cast::<Mutex<Shelf>>() };
    let mut shelf = shelf.lock().unwrap_or_else(PoisonError::into_inner);
    if let Err(refused) = check("a picture", status) {
        shelf.failed.get_or_insert(refused);
        return;
    }
    // SAFETY: on success the sample is alive during this call, or null for a
    // picture that was left out.
    let Some(sample) = (unsafe { sample.as_ref() }) else {
        if !info.contains(VTEncodeInfoFlags::FrameDropped) {
            shelf.failed.get_or_insert(Refused {
                what: "an empty picture",
                code: 0,
            });
        }
        return;
    };
    if let Err(refused) = shelf.take(sample) {
        shelf.failed.get_or_insert(refused);
    }
}

impl Shelf {
    fn take(&mut self, sample: &CMSampleBuffer) -> Result<(), Refused> {
        // SAFETY: plain questions to a live sample; what they return is ours.
        let (block, format, at) = unsafe {
            (
                sample.data_buffer(),
                sample.format_description(),
                sample.presentation_time_stamp(),
            )
        };
        let (Some(block), Some(format)) = (block, format) else {
            return Err(Refused {
                what: "a picture without data",
                code: 0,
            });
        };
        let mut coded = headers(&format)?;
        if coded == self.headers {
            coded.clear();
        } else {
            self.headers.clone_from(&coded);
        }
        let start = coded.len();
        // SAFETY: a plain question to a live block.
        let len = unsafe { block.data_length() };
        coded.resize(start + len, 0);
        if let Some(to) = NonNull::new(coded[start..].as_mut_ptr().cast::<c_void>()) {
            // SAFETY: `len` bytes from the block's start, into as many of ours.
            check("the picture's data", unsafe {
                block.copy_data_bytes(0, len, to)
            })?;
        }
        mark(&mut coded[start..])?;
        let ms = u32::try_from({ at.value }).unwrap_or_default();
        self.packets.push(Packet { ms, coded });
        Ok(())
    }
}

/// Puts a start code where each unit's length stands.
pub fn mark(mut units: &mut [u8]) -> Result<(), Refused> {
    while !units.is_empty() {
        let wrong = Refused {
            what: "a unit's length",
            code: 0,
        };
        let (len, rest) = units.split_first_chunk_mut::<4>().ok_or(wrong)?;
        let body = u32::from_be_bytes(*len) as usize;
        *len = [0, 0, 0, 1];
        units = rest.get_mut(body..).ok_or(wrong)?;
    }
    Ok(())
}

/// The stream's parameter sets, each behind a start code.
pub fn headers(format: &CMFormatDescription) -> Result<Vec<u8>, Refused> {
    // SAFETY: a plain question to a live description.
    let hevc = unsafe { format.media_sub_type() } == kCMVideoCodecType_HEVC;
    let ask = if hevc {
        CMVideoFormatDescriptionGetHEVCParameterSetAtIndex
    } else {
        CMVideoFormatDescriptionGetH264ParameterSetAtIndex
    };
    let mut out = Vec::new();
    let (mut at, mut count) = (0, 1);
    while at < count {
        let (mut set, mut len, mut width) = (std::ptr::null(), 0, 0);
        // SAFETY: four places of ours for the answers. The set lies in the
        // description and is copied while that is alive.
        unsafe {
            check(
                "the headers",
                ask(
                    format,
                    at,
                    &raw mut set,
                    &raw mut len,
                    &raw mut count,
                    &raw mut width,
                ),
            )?;
            if set.is_null() || width != 4 || count > 8 {
                return Err(Refused {
                    what: "the headers",
                    code: width,
                });
            }
            out.extend([0, 0, 0, 1]);
            out.extend(std::slice::from_raw_parts(set, len));
        }
        at += 1;
    }
    Ok(out)
}

pub fn words(pairs: &[(&CFString, &CFType)]) -> CFRetained<Words> {
    let (keys, values): (Vec<&CFString>, Vec<&CFType>) = pairs.iter().copied().unzip();
    Words::from_slices(&keys, &values)
}

impl Session {
    pub(super) fn open(codec: Codec, config: Config) -> Result<Self, Refused> {
        let kind = match codec {
            Codec::H265 => kCMVideoCodecType_HEVC,
            Codec::H264 => kCMVideoCodecType_H264,
            Codec::Av1 => {
                return Err(Refused {
                    what: "AV1",
                    code: 0,
                });
            }
        };
        // H.264 in ten bits is decoded by next to nothing.
        let deep = codec != Codec::H264;
        let yes = CFBoolean::new(true);
        // SAFETY: constants of the frameworks, alive as long as the program.
        let (hardware, source) = unsafe {
            (
                kVTVideoEncoderSpecification_RequireHardwareAcceleratedVideoEncoder,
                (
                    kCVPixelBufferPixelFormatTypeKey,
                    kCVPixelBufferWidthKey,
                    kCVPixelBufferHeightKey,
                    kCVPixelBufferIOSurfacePropertiesKey,
                ),
            )
        };
        let wishes = words(&[(hardware, yes)]);
        let (wide, high) = (
            config.size.wide.cast_signed(),
            config.size.high.cast_signed(),
        );
        let format = if deep {
            kCVPixelFormatType_420YpCbCr10BiPlanarVideoRange
        } else {
            kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange
        };
        let format = CFNumber::new_i32(format.cast_signed());
        let (across, down) = (CFNumber::new_i32(wide), CFNumber::new_i32(high));
        let surface = words(&[]);
        let pixels = words(&[
            (source.0, &format),
            (source.1, &across),
            (source.2, &down),
            (source.3, &surface),
        ]);

        let shelf = Box::new(Mutex::new(Shelf::default()));
        let mut session = null_mut();
        // SAFETY: both dictionaries hold what their keys ask for. The callback
        // has the type the call wants, and its address stays valid until
        // `drop` has invalidated the session. `session` is a place of ours.
        check("a session", unsafe {
            VTCompressionSession::create(
                None,
                wide,
                high,
                kind,
                Some(wishes.as_opaque()),
                Some(pixels.as_opaque()),
                None,
                Some(ready),
                (&raw const *shelf).cast_mut().cast(),
                NonNull::from(&mut session),
            )
        })?;
        let session = NonNull::new(session).ok_or(Refused {
            what: "a session",
            code: 0,
        })?;
        // SAFETY: a session that was just created, with its one reference ours.
        let session = unsafe { CFRetained::from_raw(session) };
        let closing = Closing(&session);
        set_up(&session, codec, config)?;
        // SAFETY: a live session.
        check("its settings", unsafe {
            session.prepare_to_encode_frames()
        })?;
        // SAFETY: a live session.
        let pool = unsafe { session.pixel_buffer_pool() };
        let pool = pool.ok_or(Refused {
            what: "pictures of its own",
            code: 0,
        })?;
        std::mem::forget(closing);
        Ok(Self {
            encoder: session,
            pool,
            shelf,
            config,
            deep,
        })
    }

    /// A picture of the encoder's own with ours in it.
    fn fill(&self, planes: &Planes) -> Result<CFRetained<CVPixelBuffer>, Refused> {
        let mut pixels = null_mut();
        // SAFETY: a live pool and a place of ours.
        check("a picture's memory", unsafe {
            CVPixelBufferPool::create_pixel_buffer(None, &self.pool, NonNull::from(&mut pixels))
        })?;
        let pixels = NonNull::new(pixels).ok_or(Refused {
            what: "a picture's memory",
            code: 0,
        })?;
        // SAFETY: a picture that was just created, with its one reference ours.
        let pixels = unsafe { CFRetained::from_raw(pixels) };
        let none = CVPixelBufferLockFlags::empty();
        // SAFETY: a live picture, unlocked again below.
        check("writing a picture", unsafe {
            CVPixelBufferLockBaseAddress(&pixels, none)
        })?;
        for (plane, lines) in [planes.bright(), planes.colour()].into_iter().enumerate() {
            let wide = self.config.size.wide as usize;
            let high = self.config.size.high as usize >> plane;
            let each = if self.deep { 2 } else { 1 };
            let (base, pitch) = place(&pixels, plane, (wide * each, high))?;
            for (at, line) in lines.take(high).enumerate() {
                let line = &line[..wide];
                // SAFETY: `place` has found this many lines there, `pitch` bytes
                // apart and each long enough, and the picture is locked. They
                // begin where a sample of two bytes may lie.
                unsafe {
                    let to = base.as_ptr().add(at * pitch);
                    if self.deep {
                        let to = std::slice::from_raw_parts_mut(to.cast(), line.len());
                        to.copy_from_slice(line);
                    } else {
                        crate::frame::shallow(line, std::slice::from_raw_parts_mut(to, line.len()));
                    }
                }
            }
        }
        // SAFETY: locked above with the same flags.
        check("writing a picture", unsafe {
            CVPixelBufferUnlockBaseAddress(&pixels, none)
        })?;
        // SAFETY: constants of the framework, in the pairs it names itself.
        unsafe {
            for (key, value) in [
                (
                    kCVImageBufferColorPrimariesKey,
                    kCVImageBufferColorPrimaries_ITU_R_709_2,
                ),
                (
                    kCVImageBufferTransferFunctionKey,
                    kCVImageBufferTransferFunction_ITU_R_709_2,
                ),
                (
                    kCVImageBufferYCbCrMatrixKey,
                    kCVImageBufferYCbCrMatrix_ITU_R_709_2,
                ),
            ] {
                pixels.set_attachment(key, value, CVAttachmentMode::ShouldPropagate);
            }
        }
        Ok(pixels)
    }

    fn collect(&self, out: &mut Vec<Packet>) -> Result<(), Refused> {
        let mut shelf = self.shelf.lock().unwrap_or_else(PoisonError::into_inner);
        out.append(&mut shelf.packets);
        shelf.failed.map_or(Ok(()), Err)
    }
}

/// Everything the encoder is told before the first picture.
fn set_up(session: &VTCompressionSession, codec: Codec, config: Config) -> Result<(), Refused> {
    let set = |what: &'static str, key: &CFString, value: &CFType| {
        // SAFETY: each key below is given a value of the type its header names.
        check(what, unsafe {
            VTSessionSetProperty(session, key, Some(value))
        })
    };
    // SAFETY: constants of the frameworks, alive as long as the program.
    unsafe {
        let profile = if codec == Codec::H264 {
            kVTProfileLevel_H264_High_AutoLevel
        } else {
            kVTProfileLevel_HEVC_Main10_AutoLevel
        };
        set("a profile", kVTCompressionPropertyKey_ProfileLevel, profile)?;
        set(
            "its pace",
            kVTCompressionPropertyKey_RealTime,
            CFBoolean::new(false),
        )?;
        set(
            "its order",
            kVTCompressionPropertyKey_AllowFrameReordering,
            CFBoolean::new(true),
        )?;
        let rate = CFNumber::new_i32(config.rate.cast_signed());
        set(
            "its rate",
            kVTCompressionPropertyKey_ExpectedFrameRate,
            &rate,
        )?;
        for (key, value) in [
            (
                kVTCompressionPropertyKey_ColorPrimaries,
                kCVImageBufferColorPrimaries_ITU_R_709_2,
            ),
            (
                kVTCompressionPropertyKey_TransferFunction,
                kCVImageBufferTransferFunction_ITU_R_709_2,
            ),
            (
                kVTCompressionPropertyKey_YCbCrMatrix,
                kCVImageBufferYCbCrMatrix_ITU_R_709_2,
            ),
        ] {
            set("its colours", key, value)?;
        }
        let seconds = CFNumber::new_f32(KEY_SECONDS);
        set(
            "its starts",
            kVTCompressionPropertyKey_MaxKeyFrameIntervalDuration,
            &seconds,
        )?;
        match config.aim {
            Aim::Quality(level) => {
                let level = CFNumber::new_f32(f32::from(level.min(100)) / 100.0);
                set("a quality", kVTCompressionPropertyKey_Quality, &level)
            }
            Aim::Bits(bits) => {
                let bits = CFNumber::new_i32(i32::try_from(bits).unwrap_or(i32::MAX));
                set(
                    "a bit rate",
                    kVTCompressionPropertyKey_AverageBitRate,
                    &bits,
                )
            }
        }
    }
}

/// Ends a session that no picture went into.
pub struct Closing<'a>(pub &'a VTCompressionSession);

impl Drop for Closing<'_> {
    fn drop(&mut self) {
        let _ = close(self.0);
    }
}

/// Ends a session. True if every picture that was on its way has been handed
/// out, so that nobody is called any more.
///
/// The framework promises that for finishing them, and not for ending it.
#[must_use]
pub fn close(session: &VTCompressionSession) -> bool {
    // SAFETY: a live session. A time that is none stands for all pictures.
    // Nothing is asked of it afterwards.
    unsafe {
        let all = session.complete_frames(kCMTimeInvalid) == 0;
        session.invalidate();
        all
    }
}

/// Where a plane of a picture lies that is locked, and how many bytes its
/// lines are apart, both even. It has `high` lines of `wide` bytes, or it is
/// refused.
pub fn place(
    pixels: &CVPixelBuffer,
    at: usize,
    (wide, high): (usize, usize),
) -> Result<(NonNull<u8>, usize), Refused> {
    let base = CVPixelBufferGetBaseAddressOfPlane(pixels, at).cast::<u8>();
    let pitch = CVPixelBufferGetBytesPerRowOfPlane(pixels, at);
    let holds = at < CVPixelBufferGetPlaneCount(pixels)
        && pitch >= wide
        && pitch.is_multiple_of(2)
        && base.addr().is_multiple_of(2)
        && CVPixelBufferGetHeightOfPlane(pixels, at) >= high;
    let base = NonNull::new(base).filter(|_| holds);
    base.map(|base| (base, pitch)).ok_or(Refused {
        what: "a picture's memory",
        code: 0,
    })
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
            return Err(Refused {
                what: "another size",
                code: 0,
            });
        }
        let pixels = self.fill(planes)?;
        // SAFETY: a constant of the framework.
        let force = unsafe { kVTEncodeFrameOptionKey_ForceKeyFrame };
        let options = key.then(|| words(&[(force, CFBoolean::new(true))]));
        // SAFETY: a live session and picture. The option has the type its
        // header names, and the two empty places may be empty.
        check("a picture", unsafe {
            self.encoder.encode_frame(
                &pixels,
                CMTime::new(i64::from(ms), CLOCK),
                kCMTimeInvalid,
                options.as_ref().map(|options| options.as_opaque()),
                null_mut(),
                null_mut(),
            )
        })?;
        self.collect(out)
    }

    fn finish(&mut self, out: &mut Vec<Packet>) -> Result<(), Refused> {
        // SAFETY: a live session. Returns after the last call to `ready`.
        check("the end", unsafe {
            self.encoder.complete_frames(kCMTimePositiveInfinity)
        })?;
        self.collect(out)
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        if !close(&self.encoder) {
            // Somebody may still write there.
            std::mem::forget(std::mem::take(&mut self.shelf));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Size, encode::tests::picture};

    /// What the encoder's thread writes to is there until it has written all.
    #[test]
    fn a_session_ends_after_its_last_picture() {
        let size = Size::new(1920, 1080).unwrap();
        for codec in [Codec::H265, Codec::H264] {
            let config = Config {
                size,
                rate: 30,
                aim: Aim::Bits(4_000_000),
            };
            let Ok(session) = Session::open(codec, config) else {
                return;
            };
            let pixels = session.fill(&picture(size, 1)).unwrap();
            for at in 0..12 {
                // SAFETY: as in `push`.
                check("a picture", unsafe {
                    session.encoder.encode_frame(
                        &pixels,
                        CMTime::new(at * 33, CLOCK),
                        kCMTimeInvalid,
                        None,
                        null_mut(),
                        null_mut(),
                    )
                })
                .unwrap();
            }
            let count = || session.shelf.lock().unwrap().packets.len();
            let before = count();
            assert!(close(&session.encoder));
            assert_eq!(count(), 12, "{codec:?}, {before} before");
        }
    }
}
