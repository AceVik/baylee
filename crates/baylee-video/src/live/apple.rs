//! `VideoToolbox` in its mode for calls: H.265 and H.264 in the media engine.
//!
//! It chooses itself which pictures can be kept and which are loose, and says
//! so afterwards. It has to be told which of them arrived.

#![allow(unsafe_code)]

use std::{
    ffi::c_void,
    ptr::{NonNull, null_mut},
    sync::{Mutex, PoisonError},
};

use objc2_core_foundation::{
    CFArray, CFBoolean, CFDictionary, CFNumber, CFRetained, CFString, CFType,
};
use objc2_core_media::{
    CMGetAttachment, CMSampleBuffer, CMTime, kCMSampleAttachmentKey_IsDependedOnByOthers,
    kCMSampleAttachmentKey_NotSync, kCMTimeInvalid, kCMVideoCodecType_H264, kCMVideoCodecType_HEVC,
};
use objc2_core_video::{
    CVAttachmentMode, CVPixelBuffer, CVPixelBufferLockBaseAddress, CVPixelBufferLockFlags,
    CVPixelBufferPool, CVPixelBufferUnlockBaseAddress, kCVImageBufferColorPrimaries_ITU_R_709_2,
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
    kVTCompressionPropertyKey_BaseLayerFrameRateFraction, kVTCompressionPropertyKey_ColorPrimaries,
    kVTCompressionPropertyKey_EnableLTR, kVTCompressionPropertyKey_ExpectedFrameRate,
    kVTCompressionPropertyKey_MaxKeyFrameInterval, kVTCompressionPropertyKey_ProfileLevel,
    kVTCompressionPropertyKey_RealTime, kVTCompressionPropertyKey_TransferFunction,
    kVTCompressionPropertyKey_YCbCrMatrix, kVTEncodeFrameOptionKey_AcknowledgedLTRTokens,
    kVTEncodeFrameOptionKey_ForceKeyFrame, kVTEncodeFrameOptionKey_ForceLTRRefresh,
    kVTProfileLevel_H264_High_AutoLevel, kVTProfileLevel_HEVC_Main_AutoLevel,
    kVTProfileLevel_HEVC_Main10_AutoLevel, kVTSampleAttachmentKey_RequireLTRAcknowledgementToken,
    kVTVideoEncoderSpecification_EnableLowLatencyRateControl,
    kVTVideoEncoderSpecification_RequireHardwareAcceleratedVideoEncoder,
};

use super::{Aim, Coder, From, How, Made};
use crate::{
    Codec,
    encode::{
        Refused,
        apple::{Closing, check, close, headers, mark, place, words},
    },
};

/// How many it is asked to keep: as many as the others can.
const KEPT: usize = 2;

const fn missing(what: &'static str) -> Refused {
    Refused { what, code: 0 }
}

/// What the encoder's own thread leaves for ours.
#[derive(Default)]
struct Shelf {
    coded: Vec<u8>,
    key: bool,
    loose: bool,
    /// Its own name for it, if it is kept.
    token: Option<i64>,
    failed: Option<Refused>,
}

pub(super) struct Session {
    codec: Codec,
    aim: Aim,
    deep: bool,
    number: i64,
    /// Every second picture was asked to be loose, and how many were not since
    /// the last one.
    halves: bool,
    solid: u32,
    /// The names of those that are kept.
    kept: [Option<i64>; KEPT],
    /// The one that the encoder was told of last.
    told: Option<i64>,
    gear: Gear,
}

// SAFETY: a compression session may be used from any thread, one at a time,
// and `&mut self` is all that reaches it. The shelf is behind its own lock.
unsafe impl Send for Session {}

/// What one size needs.
struct Gear {
    encoder: CFRetained<VTCompressionSession>,
    pool: CFRetained<CVPixelBufferPool>,
    /// The encoder's thread has its address until every picture is out.
    shelf: Box<Mutex<Shelf>>,
}

impl Drop for Gear {
    fn drop(&mut self) {
        if !close(&self.encoder) {
            // Somebody may still write there.
            std::mem::forget(std::mem::take(&mut self.shelf));
        }
    }
}

/// Called on a thread of the encoder's.
unsafe extern "C-unwind" fn ready(
    shelf: *mut c_void,
    _: *mut c_void,
    status: i32,
    _: VTEncodeInfoFlags,
    sample: *mut CMSampleBuffer,
) {
    // SAFETY: the address `Gear::new` handed over, of a box that is dropped
    // only after `close` has had every picture handed out, this one among them,
    // or after nothing went in. If that is not certain it is never dropped.
    let shelf = unsafe { &*shelf.cast::<Mutex<Shelf>>() };
    let mut shelf = shelf.lock().unwrap_or_else(PoisonError::into_inner);
    // SAFETY: on success the sample is alive during this call, or null for a
    // picture that was left out.
    let took = check("a picture", status)
        .and_then(|()| unsafe { sample.as_ref() }.map_or(Ok(()), |sample| shelf.take(sample)));
    if let Err(refused) = took {
        shelf.failed = Some(refused);
    }
}

/// What a sample says of itself under this name.
fn said(sample: &CMSampleBuffer, key: &CFString) -> Option<CFRetained<CFType>> {
    // SAFETY: plain questions to a live sample. It has one picture, so the
    // array, whose owner it stays, has one dictionary of its words.
    unsafe {
        let all = sample.sample_attachments_array(false)?;
        let all = CFRetained::cast_unchecked::<CFArray<CFDictionary<CFString, CFType>>>(all);
        let found = all.get(0).and_then(|one| one.get(key));
        found.or_else(|| CMGetAttachment(sample, key, null_mut()))
    }
}

impl Shelf {
    fn take(&mut self, sample: &CMSampleBuffer) -> Result<(), Refused> {
        // SAFETY: plain questions to a live sample, and constants.
        let (block, format, not_sync, needed, token) = unsafe {
            (
                sample.data_buffer(),
                sample.format_description(),
                kCMSampleAttachmentKey_NotSync,
                kCMSampleAttachmentKey_IsDependedOnByOthers,
                kVTSampleAttachmentKey_RequireLTRAcknowledgementToken,
            )
        };
        let (Some(block), Some(format)) = (block, format) else {
            return Err(missing("a picture without data"));
        };
        let flag = |key| {
            let word = said(sample, key)?;
            Some(word.downcast::<CFBoolean>().ok()?.as_bool())
        };
        self.key = flag(not_sync) != Some(true);
        self.loose = flag(needed) == Some(false);
        self.token = said(sample, token)
            .and_then(|word| word.downcast::<CFNumber>().ok())
            .and_then(|word| word.as_i64());
        if self.key {
            self.coded = headers(&format)?;
        }
        let start = self.coded.len();
        // SAFETY: a plain question to a live block.
        let len = unsafe { block.data_length() };
        self.coded.resize(start + len, 0);
        if let Some(to) = NonNull::new(self.coded[start..].as_mut_ptr().cast::<c_void>()) {
            // SAFETY: `len` bytes from the block's start, into as many of ours.
            check("the picture's data", unsafe {
                block.copy_data_bytes(0, len, to)
            })?;
        }
        mark(&mut self.coded[start..])
    }
}

impl Gear {
    fn new(codec: Codec, aim: Aim, deep: bool, halves: bool) -> Result<Self, Refused> {
        let kind = match codec {
            Codec::H265 => kCMVideoCodecType_HEVC,
            Codec::H264 => kCMVideoCodecType_H264,
            Codec::Av1 => return Err(missing("AV1")),
        };
        let yes = CFBoolean::new(true);
        // SAFETY: constants of the frameworks, alive as long as the program.
        let (wishes, source) = unsafe {
            (
                words(&[
                    (
                        kVTVideoEncoderSpecification_RequireHardwareAcceleratedVideoEncoder,
                        yes,
                    ),
                    (
                        kVTVideoEncoderSpecification_EnableLowLatencyRateControl,
                        yes,
                    ),
                ]),
                [
                    kCVPixelBufferPixelFormatTypeKey,
                    kCVPixelBufferWidthKey,
                    kCVPixelBufferHeightKey,
                    kCVPixelBufferIOSurfacePropertiesKey,
                ],
            )
        };
        let (wide, high) = (aim.size.wide.cast_signed(), aim.size.high.cast_signed());
        let format = if deep {
            kCVPixelFormatType_420YpCbCr10BiPlanarVideoRange
        } else {
            kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange
        };
        let [format, across, down] = [format.cast_signed(), wide, high].map(CFNumber::new_i32);
        let surface = words(&[]);
        let pixels = words(&[
            (source[0], &format),
            (source[1], &across),
            (source[2], &down),
            (source[3], &surface),
        ]);
        let shelf = Box::new(Mutex::new(Shelf::default()));
        let mut session = null_mut();
        // SAFETY: both dictionaries hold what their keys ask for. The callback
        // has the type the call wants, and the shelf stays where it is until
        // `drop` has had every picture handed out. `session` is a place of
        // ours.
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
        let session = NonNull::new(session).ok_or(missing("a session"))?;
        // SAFETY: a session that was just created, with its one reference ours.
        let session = unsafe { CFRetained::from_raw(session) };
        let closing = Closing(&session);
        set_up(&session, codec, deep, halves)?;
        spend(&session, aim)?;
        // SAFETY: a live session.
        check("its settings", unsafe {
            session.prepare_to_encode_frames()
        })?;
        // SAFETY: a live session.
        let pool = unsafe { session.pixel_buffer_pool() };
        let pool = pool.ok_or(missing("pictures of its own"))?;
        std::mem::forget(closing);
        Ok(Self {
            encoder: session,
            pool,
            shelf,
        })
    }

    /// A picture of the encoder's own with ours in it.
    fn fill(
        &self,
        nv12: &[u8],
        aim: Aim,
        deep: bool,
    ) -> Result<CFRetained<CVPixelBuffer>, Refused> {
        let mut pixels = null_mut();
        // SAFETY: a live pool and a place of ours.
        check("a picture's memory", unsafe {
            CVPixelBufferPool::create_pixel_buffer(None, &self.pool, NonNull::from(&mut pixels))
        })?;
        let pixels = NonNull::new(pixels).ok_or(missing("a picture's memory"))?;
        // SAFETY: a picture that was just created, with its one reference ours.
        let pixels = unsafe { CFRetained::from_raw(pixels) };
        let none = CVPixelBufferLockFlags::empty();
        // SAFETY: a live picture, unlocked again below.
        check("writing a picture", unsafe {
            CVPixelBufferLockBaseAddress(&pixels, none)
        })?;
        let wide = aim.size.wide as usize;
        let (light, colours) = nv12.split_at(wide * aim.size.high as usize);
        for (plane, lines) in [light, colours].into_iter().enumerate() {
            let each = if deep { 2 } else { 1 };
            let needs = (wide * each, lines.len() / wide);
            let (base, pitch) = place(&pixels, plane, needs)?;
            for (at, line) in lines.chunks_exact(wide).enumerate() {
                // SAFETY: `place` has found this many lines there, `pitch` bytes
                // apart and each long enough, and the picture is locked.
                unsafe {
                    let to = base.as_ptr().add(at * pitch);
                    if deep {
                        let to = std::slice::from_raw_parts_mut(to.cast::<[u8; 2]>(), wide);
                        for (to, from) in to.iter_mut().zip(line) {
                            *to = [0, *from];
                        }
                    } else {
                        std::ptr::copy_nonoverlapping(line.as_ptr(), to, wide);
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
}

fn set(
    session: &VTCompressionSession,
    what: &'static str,
    key: &CFString,
    value: &CFType,
) -> Result<(), Refused> {
    // SAFETY: a live session; every caller gives a key the type of value its
    // header names.
    check(what, unsafe {
        VTSessionSetProperty(session, key, Some(value))
    })
}

/// Everything the encoder is told before the first picture.
fn set_up(
    session: &VTCompressionSession,
    codec: Codec,
    deep: bool,
    halves: bool,
) -> Result<(), Refused> {
    let yes = CFBoolean::new(true);
    // A call asks for a new start itself.
    let never = CFNumber::new_i32(i32::MAX);
    // SAFETY: constants of the frameworks, alive as long as the program.
    let wishes: [(_, _, &CFType); 8] = unsafe {
        let profile = match (codec, deep) {
            (Codec::H264, _) => kVTProfileLevel_H264_High_AutoLevel,
            (_, true) => kVTProfileLevel_HEVC_Main10_AutoLevel,
            (_, false) => kVTProfileLevel_HEVC_Main_AutoLevel,
        };
        [
            ("a profile", kVTCompressionPropertyKey_ProfileLevel, profile),
            ("its pace", kVTCompressionPropertyKey_RealTime, yes),
            (
                "its order",
                kVTCompressionPropertyKey_AllowFrameReordering,
                CFBoolean::new(false),
            ),
            (
                "its colours",
                kVTCompressionPropertyKey_ColorPrimaries,
                kCVImageBufferColorPrimaries_ITU_R_709_2,
            ),
            (
                "its colours",
                kVTCompressionPropertyKey_TransferFunction,
                kCVImageBufferTransferFunction_ITU_R_709_2,
            ),
            (
                "its colours",
                kVTCompressionPropertyKey_YCbCrMatrix,
                kCVImageBufferYCbCrMatrix_ITU_R_709_2,
            ),
            (
                "its starts",
                kVTCompressionPropertyKey_MaxKeyFrameInterval,
                &never,
            ),
            (
                "pictures it keeps",
                kVTCompressionPropertyKey_EnableLTR,
                yes,
            ),
        ]
    };
    for (what, key, value) in wishes {
        set(session, what, key, value)?;
    }
    if halves { halve(session, true) } else { Ok(()) }
}

/// Whether from now on every second picture is one that no other needs.
fn halve(session: &VTCompressionSession, halves: bool) -> Result<(), Refused> {
    let half = CFNumber::new_f32(if halves { 0.5 } else { 1.0 });
    // SAFETY: a constant of the framework.
    let key = unsafe { kVTCompressionPropertyKey_BaseLayerFrameRateFraction };
    set(session, "loose pictures", key, &half)
}

/// How much data there is.
fn spend(session: &VTCompressionSession, aim: Aim) -> Result<(), Refused> {
    let [bits, rate] =
        [aim.bits, aim.rate].map(|n| CFNumber::new_i32(i32::try_from(n).unwrap_or(i32::MAX)));
    // SAFETY: constants of the framework.
    let (many, often) = unsafe {
        (
            kVTCompressionPropertyKey_AverageBitRate,
            kVTCompressionPropertyKey_ExpectedFrameRate,
        )
    };
    set(session, "its rate", often, &rate)?;
    set(session, "a bit rate", many, &bits)
}

impl Session {
    pub(super) fn open(codec: Codec, aim: Aim) -> Result<Self, Refused> {
        // H.264 in ten bits is decoded by next to nothing. In H.265 they gain
        // half a decibel to a whole one.
        let mut deep = codec == Codec::H265;
        let gear = Gear::new(codec, aim, deep, false).or_else(|refused| {
            if !std::mem::take(&mut deep) {
                return Err(refused);
            }
            Gear::new(codec, aim, false, false)
        })?;
        let mut session = Self {
            codec,
            aim,
            deep,
            number: 0,
            halves: false,
            solid: 0,
            kept: [None; KEPT],
            told: None,
            gear,
        };
        // The first picture takes it ten times as long as any other, so that
        // is none of the camera's. And it has bits of its own, or the camera's
        // first one is left out to make up for it.
        let crate::Size { wide, high } = aim.size;
        let grey = vec![128; crate::view::bytes((wide, high))];
        let bits = aim.bits.saturating_mul(16);
        spend(&session.gear.encoder, Aim { bits, ..aim })?;
        session.code(&grey, How::default(), &mut Vec::new())?;
        spend(&session.gear.encoder, aim)?;
        Ok(session)
    }
}

impl Coder for Session {
    fn code(&mut self, nv12: &[u8], how: How, out: &mut Vec<u8>) -> Result<Made, Refused> {
        if nv12.len() as u64 != self.aim.size.area() * 3 / 2 {
            return Err(missing("another size"));
        }
        let pixels = self.gear.fill(nv12, self.aim, self.deep)?;
        let yes = CFBoolean::new(true);
        // It makes the next one from one that it was told of, and it has to be
        // told once.
        let known = match how.from {
            From::Kept(place) => Some(place),
            _ => how.known,
        };
        let token = known.and_then(|place| self.kept.get(usize::from(place)).copied().flatten());
        let tokens = token
            .filter(|token| self.told != Some(*token))
            .map(|token| {
                self.told = Some(token);
                CFArray::from_retained_objects(&[CFNumber::new_i64(token)])
            });
        // SAFETY: constants of the framework.
        let (begin, arrived, mend) = unsafe {
            (
                kVTEncodeFrameOptionKey_ForceKeyFrame,
                kVTEncodeFrameOptionKey_AcknowledgedLTRTokens,
                kVTEncodeFrameOptionKey_ForceLTRRefresh,
            )
        };
        let fresh =
            how.from == From::Nothing || matches!(how.from, From::Kept(_)) && token.is_none();
        if fresh {
            // Left alone it makes this one four times as large as the others.
            // With less than this it leaves out several behind it.
            let bits = self.aim.bits / 5 * 4;
            spend(&self.gear.encoder, Aim { bits, ..self.aim })?;
        }
        // It decides itself which ones are, so it is told only whether.
        self.solid = if how.loose { 0 } else { self.solid + 1 };
        let halves = self.solid < 2 && (how.loose || self.halves);
        if halves != self.halves {
            self.halves = halves;
            halve(&self.gear.encoder, halves)?;
        }
        let mut wishes: Vec<(&CFString, &CFType)> = Vec::new();
        if let Some(tokens) = &tokens {
            wishes.push((arrived, tokens));
        }
        match how.from {
            _ if fresh => wishes.push((begin, yes)),
            From::Kept(_) => wishes.push((mend, yes)),
            From::Nothing | From::Last => {}
        }
        let options = (!wishes.is_empty()).then(|| words(&wishes));
        // SAFETY: makes a structure of two numbers.
        let at = unsafe { CMTime::new(self.number, self.aim.rate.max(1).cast_signed()) };
        // SAFETY: a live session and picture. The options have the types their
        // headers name, and the two empty places may be empty. The second call
        // returns after the one to `ready` for this picture.
        unsafe {
            check(
                "a picture",
                self.gear.encoder.encode_frame(
                    &pixels,
                    at,
                    kCMTimeInvalid,
                    options.as_ref().map(|options| options.as_opaque()),
                    null_mut(),
                    null_mut(),
                ),
            )?;
            check("a coded picture", self.gear.encoder.complete_frames(at))?;
        }
        if fresh {
            spend(&self.gear.encoder, self.aim)?;
        }
        let done = std::mem::take(
            &mut *self
                .gear
                .shelf
                .lock()
                .unwrap_or_else(PoisonError::into_inner),
        );
        if let Some(refused) = done.failed {
            return Err(refused);
        }
        self.number += 1;
        if done.coded.is_empty() {
            return Ok(Made::default());
        }
        if done.key {
            self.kept = [None; KEPT];
            self.told = None;
        }
        out.extend_from_slice(&done.coded);
        let kept = how.keep.filter(|_| !done.loose).zip(done.token);
        let kept = kept.and_then(|(place, token)| {
            *self.kept.get_mut(usize::from(place))? = Some(token);
            Some(place)
        });
        Ok(Made {
            key: done.key,
            kept,
            loose: done.loose,
        })
    }

    fn aim(&mut self, aim: Aim) -> Result<(), Refused> {
        if aim.size == self.aim.size {
            spend(&self.gear.encoder, aim).inspect_err(|_| {
                // Half of it may be said by now.
                let _ = spend(&self.gear.encoder, self.aim);
            })?;
        } else {
            self.gear = Gear::new(self.codec, aim, self.deep, self.halves)?;
            self.kept = [None; KEPT];
            self.told = None;
        }
        self.aim = aim;
        Ok(())
    }

    fn keeps(&self) -> u8 {
        KEPT as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Size;

    const AIM: Aim = Aim {
        size: Size {
            wide: 1280,
            high: 720,
        },
        rate: 30,
        bits: 1_500_000,
    };

    #[test]
    fn a_picture_is_written_only_where_it_has_room() {
        let Ok(gear) = Gear::new(Codec::H264, AIM, false, false) else {
            return;
        };
        let grey = vec![128; crate::view::bytes((1280, 720))];
        let pixels = gear.fill(&grey, AIM, false).unwrap();
        let none = CVPixelBufferLockFlags::empty();
        let at = |plane, needs| place(&pixels, plane, needs).is_ok();
        // Before it is locked it lies nowhere.
        assert!(!at(0, (1280, 720)));
        // SAFETY: a live picture, unlocked again below.
        check("a lock", unsafe {
            CVPixelBufferLockBaseAddress(&pixels, none)
        })
        .unwrap();
        assert!(at(0, (1280, 720)) && at(1, (1280, 360)));
        assert!(!at(0, (1280 * 2, 720)) && !at(0, (1280, 800)));
        assert!(!at(1, (1280, 720)) && !at(2, (1280, 1)));
        // SAFETY: locked above with the same flags.
        check("a lock", unsafe {
            CVPixelBufferUnlockBaseAddress(&pixels, none)
        })
        .unwrap();
    }

    /// Times count in pictures, so they jump when there are more of them in a
    /// second than before.
    #[test]
    fn another_number_of_pictures_leaves_none_out() {
        let Ok(mut session) = Session::open(Codec::H265, Aim { rate: 15, ..AIM }) else {
            return;
        };
        for (rate, count) in [(15, 20), (30, 20), (20, 20)] {
            session.aim(Aim { rate, ..AIM }).unwrap();
            for light in 0..count {
                let nv12 = vec![100 + light; crate::view::bytes((1280, 720))];
                let mut coded = Vec::new();
                let from = if rate == 15 && light == 0 {
                    From::Nothing
                } else {
                    From::Last
                };
                let how = How {
                    from,
                    ..How::default()
                };
                session.code(&nv12, how, &mut coded).unwrap();
                assert!(!coded.is_empty(), "{rate} {light}");
            }
        }
    }
}
