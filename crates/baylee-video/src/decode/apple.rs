//! `VideoToolbox`: the media engine where it knows the codec, and for H.265
//! and H.264 Apple's own decoder otherwise. The coded pictures are read in a
//! process of the system's, not in this one.

#![allow(unsafe_code)]

use std::{
    ffi::c_void,
    ptr::{NonNull, null, null_mut},
    sync::{Mutex, PoisonError},
};

use objc2_core_foundation::{
    CFBoolean, CFData, CFDictionary, CFNumber, CFRetained, CFString, CFType, Type,
};
use objc2_core_media::{
    CMBlockBuffer, CMFormatDescription, CMSampleBuffer, CMTime, CMVideoFormatDescriptionCreate,
    CMVideoFormatDescriptionCreateFromH264ParameterSets,
    CMVideoFormatDescriptionCreateFromHEVCParameterSets,
    kCMFormatDescriptionColorPrimaries_ITU_R_709_2, kCMFormatDescriptionExtension_ColorPrimaries,
    kCMFormatDescriptionExtension_SampleDescriptionExtensionAtoms,
    kCMFormatDescriptionExtension_TransferFunction, kCMFormatDescriptionExtension_YCbCrMatrix,
    kCMFormatDescriptionTransferFunction_ITU_R_709_2, kCMFormatDescriptionYCbCrMatrix_ITU_R_709_2,
    kCMVideoCodecType_AV1,
};
use objc2_core_video::{
    CVImageBuffer, CVPixelBuffer, CVPixelBufferGetBaseAddressOfPlane,
    CVPixelBufferGetBytesPerRowOfPlane, CVPixelBufferGetHeight, CVPixelBufferGetHeightOfPlane,
    CVPixelBufferGetPixelFormatType, CVPixelBufferGetPlaneCount, CVPixelBufferGetWidth,
    CVPixelBufferGetWidthOfPlane, CVPixelBufferLockBaseAddress, CVPixelBufferLockFlags,
    CVPixelBufferUnlockBaseAddress, kCVPixelBufferPixelFormatTypeKey,
    kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange,
    kCVPixelFormatType_420YpCbCr10BiPlanarVideoRange,
};
use objc2_video_toolbox::{
    VTDecodeFrameFlags, VTDecodeInfoFlags, VTDecompressionOutputCallbackRecord,
    VTDecompressionSession, VTSessionSetProperty, kVTDecompressionPropertyKey_RealTime,
};

use super::{Refused, Use};
use crate::{
    Setup,
    stream::Shape,
    view::{Colour, Plane, Samples, Surface, UPPER},
};

fn check(what: &'static str, code: i32) -> Result<(), Refused> {
    if code == 0 {
        Ok(())
    } else {
        Err(Refused { what, code })
    }
}

const fn missing(what: &'static str) -> Refused {
    Refused { what, code: 0 }
}

type Picture = (u32, CFRetained<CVPixelBuffer>);

/// What the decoder's own thread leaves for ours.
#[derive(Default)]
struct Shelf {
    pictures: Vec<Picture>,
    failed: Option<Refused>,
}

// SAFETY: a picture of the system's may be handed from thread to thread and is
// only read. The shelf is behind a lock.
unsafe impl Send for Shelf {}

pub(super) struct Session {
    decoder: CFRetained<VTDecompressionSession>,
    format: CFRetained<CMFormatDescription>,
    /// The decoder's thread holds its address until the session is gone.
    shelf: Box<Mutex<Shelf>>,
    /// The sequence header, which goes before a picture to start with.
    header: Vec<u8>,
    setup: Setup,
    shape: Shape,
    /// What went in and was not taken yet.
    sent: Vec<u32>,
}

// SAFETY: a decompression session may be used from any thread, one at a time,
// and `&mut self` is all that reaches it.
unsafe impl Send for Session {}

/// Called for one picture after the other, before or after the call that
/// brought its data returns.
unsafe extern "C-unwind" fn ready(
    shelf: *mut c_void,
    ms: *mut c_void,
    status: i32,
    _: VTDecodeInfoFlags,
    image: *mut CVImageBuffer,
    _: CMTime,
    _: CMTime,
) {
    // SAFETY: the address `open` handed over, of a box that is dropped only
    // after `drop` has waited for every picture, this one among them.
    let shelf = unsafe { &*shelf.cast::<Mutex<Shelf>>() };
    let mut shelf = shelf.lock().unwrap_or_else(PoisonError::into_inner);
    // SAFETY: on success the picture is alive during this call, or null for
    // one that was left out.
    match (check("a picture", status), unsafe { image.as_ref() }) {
        (Ok(()), Some(image)) => {
            // A time, not an address: `push` put it there.
            let ms = u32::try_from(ms.addr()).unwrap_or(u32::MAX);
            shelf.pictures.push((ms, image.retain()));
        }
        (Ok(()), None) => {
            shelf.failed.get_or_insert(missing("an empty picture"));
        }
        (Err(refused), _) => {
            shelf.failed.get_or_insert(refused);
        }
    }
}

/// What the stream is, for the system.
/// That the colours are those of every file here, whether its headers say so
/// or not: what is not said the system guesses from the size, and changes them.
fn colours(
    atoms: Option<&CFDictionary<CFString, CFData>>,
) -> CFRetained<CFDictionary<CFString, CFType>> {
    // SAFETY: constants of the framework.
    let (mut keys, mut values): (Vec<&CFString>, Vec<&CFType>) = unsafe {
        (
            vec![
                kCMFormatDescriptionExtension_ColorPrimaries,
                kCMFormatDescriptionExtension_TransferFunction,
                kCMFormatDescriptionExtension_YCbCrMatrix,
            ],
            vec![
                kCMFormatDescriptionColorPrimaries_ITU_R_709_2.as_ref(),
                kCMFormatDescriptionTransferFunction_ITU_R_709_2.as_ref(),
                kCMFormatDescriptionYCbCrMatrix_ITU_R_709_2.as_ref(),
            ],
        )
    };
    if let Some(atoms) = atoms {
        // SAFETY: another one.
        keys.push(unsafe { kCMFormatDescriptionExtension_SampleDescriptionExtensionAtoms });
        values.push(atoms.as_ref());
    }
    CFDictionary::from_slices(&keys, &values)
}

fn describe(setup: &Setup, shape: Shape) -> Result<CFRetained<CMFormatDescription>, Refused> {
    let mut out: *const CMFormatDescription = null();
    let place = NonNull::from(&mut out);
    let sets = |sets: &[Vec<u8>]| -> (Vec<NonNull<u8>>, Vec<usize>) {
        sets.iter()
            .map(|set| (NonNull::from(set.as_slice()).cast(), set.len()))
            .unzip()
    };
    let code = match setup {
        Setup::Av1(header) => {
            let mut record = shape.profile[..3].to_vec();
            record.push(0);
            record.extend(header);
            let data = CFData::from_bytes(&record);
            let atoms = CFDictionary::<CFString, CFData>::from_slices(
                &[&*CFString::from_static_str("av1C")],
                &[&*data],
            );
            // SAFETY: a constant of the framework. Numbers, and a dictionary
            // that holds what its one key asks for.
            unsafe {
                let extensions = colours(Some(&atoms));
                CMVideoFormatDescriptionCreate(
                    None,
                    kCMVideoCodecType_AV1,
                    shape.size.0.cast_signed(),
                    shape.size.1.cast_signed(),
                    Some(extensions.as_opaque()),
                    place,
                )
            }
        }
        Setup::H265(all) => {
            let (mut sets, mut sizes) = sets(all);
            let extensions = colours(None);
            // SAFETY: as many places as there are sets, each with its length,
            // all alive until the call returns. Lengths before units have four
            // bytes.
            unsafe {
                CMVideoFormatDescriptionCreateFromHEVCParameterSets(
                    None,
                    sets.len(),
                    NonNull::from(sets.as_mut_slice()).cast(),
                    NonNull::from(sizes.as_mut_slice()).cast(),
                    4,
                    Some(extensions.as_opaque()),
                    place,
                )
            }
        }
        Setup::H264(all) => {
            let (mut sets, mut sizes) = sets(all);
            // SAFETY: the same.
            unsafe {
                CMVideoFormatDescriptionCreateFromH264ParameterSets(
                    None,
                    sets.len(),
                    NonNull::from(sets.as_mut_slice()).cast(),
                    NonNull::from(sizes.as_mut_slice()).cast(),
                    4,
                    place,
                )
            }
        }
    };
    check("the headers", code)?;
    let out = NonNull::new(out.cast_mut()).ok_or(missing("the headers"))?;
    // SAFETY: a description that was just created, with its one reference ours.
    Ok(unsafe { CFRetained::from_raw(out) })
}

impl Session {
    pub(super) fn open(setup: &Setup, shape: Shape, of: Use) -> Result<Self, Refused> {
        let format = describe(setup, shape)?;
        let pixels = if shape.deep {
            kCVPixelFormatType_420YpCbCr10BiPlanarVideoRange
        } else {
            kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange
        };
        let pixels = CFNumber::new_i32(pixels.cast_signed());
        // SAFETY: a constant of the framework.
        let key = unsafe { kCVPixelBufferPixelFormatTypeKey };
        let wishes = CFDictionary::<CFString, CFType>::from_slices(&[key], &[&pixels]);
        let shelf = Box::new(Mutex::new(Shelf::default()));
        let told = VTDecompressionOutputCallbackRecord {
            decompressionOutputCallback: Some(ready),
            decompressionOutputRefCon: (&raw const *shelf).cast_mut().cast(),
        };
        let mut session = null_mut();
        // SAFETY: a live description, and a dictionary that holds what its key
        // asks for. The callback has the type the call wants, and its address
        // stays valid until `drop` has invalidated the session. The record is
        // copied, and `session` is a place of ours.
        check("a session", unsafe {
            VTDecompressionSession::create(
                None,
                &format,
                None,
                Some(wishes.as_opaque()),
                &raw const told,
                NonNull::from(&mut session),
            )
        })?;
        let session = NonNull::new(session).ok_or(missing("a session"))?;
        // SAFETY: a session that was just created, with its one reference ours.
        let decoder = unsafe { CFRetained::from_raw(session) };
        if of == Use::Live {
            // A wish: a session that does not know it decodes as well.
            // SAFETY: a live session, a constant of the framework and a value
            // of the type that it asks for.
            unsafe {
                let yes = CFBoolean::new(true);
                let _ = VTSessionSetProperty(
                    &decoder,
                    kVTDecompressionPropertyKey_RealTime,
                    Some(yes.as_ref()),
                );
            }
        }
        Ok(Self {
            decoder,
            format,
            shelf,
            header: match setup {
                Setup::Av1(header) => header.clone(),
                _ => Vec::new(),
            },
            setup: setup.clone(),
            shape,
            sent: Vec::new(),
        })
    }

    fn shelf(&self) -> std::sync::MutexGuard<'_, Shelf> {
        self.shelf.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The data of one picture, in memory of the system's.
fn sample(
    parts: [&[u8]; 2],
    format: &CMFormatDescription,
) -> Result<CFRetained<CMSampleBuffer>, Refused> {
    let len = parts[0].len() + parts[1].len();
    let mut block = null_mut();
    // SAFETY: no memory of ours is handed over: the system sets `len` bytes
    // aside, at once. `block` is a place of ours.
    check("a picture's memory", unsafe {
        CMBlockBuffer::create_with_memory_block(
            None,
            null_mut(),
            len,
            None,
            null(),
            0,
            len,
            objc2_core_media::kCMBlockBufferAssureMemoryNowFlag,
            NonNull::from(&mut block),
        )
    })?;
    let block = NonNull::new(block).ok_or(missing("a picture's memory"))?;
    // SAFETY: a block that was just created, with its one reference ours.
    let block = unsafe { CFRetained::from_raw(block) };
    let mut at = 0;
    for part in parts {
        if part.is_empty() {
            continue;
        }
        // SAFETY: as many bytes as the slice has, into a block that is as long
        // as both together.
        check("a picture's data", unsafe {
            CMBlockBuffer::replace_data_bytes(NonNull::from(part).cast(), &block, at, part.len())
        })?;
        at += part.len();
    }
    let mut sample = null_mut();
    // SAFETY: a live block that holds the one sample of `len` bytes, without
    // times: its own travels beside it. `sample` is a place of ours.
    check("a picture's data", unsafe {
        CMSampleBuffer::create_ready(
            None,
            Some(&block),
            Some(format),
            1,
            0,
            null(),
            1,
            &raw const len,
            NonNull::from(&mut sample),
        )
    })?;
    let sample = NonNull::new(sample).ok_or(missing("a picture's data"))?;
    // SAFETY: a sample that was just created, with its one reference ours.
    Ok(unsafe { CFRetained::from_raw(sample) })
}

impl super::Decoder for Session {
    fn push(&mut self, coded: &[u8], ms: u32) -> Result<(), Refused> {
        let header = if self.setup.starts(coded) {
            self.header.as_slice()
        } else {
            &[]
        };
        let sample = sample([header, coded], &self.format)?;
        // SAFETY: a live session and sample. What travels with it is a number,
        // which `ready` does not take for an address, and the last place may
        // be empty.
        check("a picture", unsafe {
            self.decoder.decode_frame(
                &sample,
                VTDecodeFrameFlags::Frame_EnableAsynchronousDecompression,
                std::ptr::without_provenance_mut(ms as usize),
                null_mut(),
            )
        })?;
        self.sent.push(ms);
        Ok(())
    }

    fn end(&mut self) -> Result<(), Refused> {
        // SAFETY: a live session. Returns after the last call to `ready`.
        check("the end", unsafe {
            self.decoder.wait_for_asynchronous_frames()
        })
    }

    fn take(&mut self, ms: u32, look: &mut dyn FnMut(&Surface<'_>)) -> Result<bool, Refused> {
        let Some(at) = self.sent.iter().position(|sent| *sent == ms) else {
            return Ok(false);
        };
        let picture = loop {
            let mut shelf = self.shelf();
            if let Some(refused) = shelf.failed {
                return Err(refused);
            }
            let there = shelf.pictures.iter().position(|(at, _)| *at == ms);
            if let Some(there) = there {
                break shelf.pictures.swap_remove(there).1;
            }
            let all = shelf.pictures.len() == self.sent.len();
            drop(shelf);
            if all {
                return Err(missing("a picture that went in"));
            }
            self.end()?;
        };
        self.sent.swap_remove(at);
        let only = CVPixelBufferLockFlags::ReadOnly;
        // SAFETY: a live picture, unlocked again below.
        check("reading a picture", unsafe {
            CVPixelBufferLockBaseAddress(&picture, only)
        })?;
        let surface = lay_out(&picture, self.shape);
        if let Ok(surface) = &surface {
            look(surface);
        }
        let seen = surface.map(|_| true);
        // SAFETY: locked above with the same flags, and nobody looks any more.
        check("reading a picture", unsafe {
            CVPixelBufferUnlockBaseAddress(&picture, only)
        })?;
        seen
    }

    fn reset(&mut self) -> Result<(), Refused> {
        self.end()?;
        *self.shelf() = Shelf::default();
        self.sent.clear();
        Ok(())
    }
}

/// Where everything lies in a picture that is locked.
fn lay_out(picture: &CVPixelBuffer, shape: Shape) -> Result<Surface<'_>, Refused> {
    let size = (shape.size.0 as usize, shape.size.1 as usize);
    let format = CVPixelBufferGetPixelFormatType(picture);
    let wanted = if shape.deep {
        kCVPixelFormatType_420YpCbCr10BiPlanarVideoRange
    } else {
        kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange
    };
    let of = (
        CVPixelBufferGetWidth(picture),
        CVPixelBufferGetHeight(picture),
    );
    if format != wanted || of != size || CVPixelBufferGetPlaneCount(picture) != 2 {
        return Err(missing("a picture of this size"));
    }
    let plane = |at: usize| {
        let base = CVPixelBufferGetBaseAddressOfPlane(picture, at);
        let pitch = CVPixelBufferGetBytesPerRowOfPlane(picture, at);
        let (wide, high) = (size.0, size.1 >> at);
        let each = if shape.deep { 2 } else { 1 };
        if base.is_null()
            || pitch < wide * each
            || !pitch.is_multiple_of(each)
            || !base.addr().is_multiple_of(each)
            || CVPixelBufferGetWidthOfPlane(picture, at) != size.0 >> at
            || CVPixelBufferGetHeightOfPlane(picture, at) != high
        {
            return Err(missing("a picture's memory"));
        }
        let len = pitch / each * (high - 1) + wide;
        // SAFETY: the picture is locked for reading as long as the borrow of it
        // lives, see `take`. Each plane has this many lines, `pitch` bytes
        // apart, and the last one at least its samples.
        let samples = unsafe {
            if shape.deep {
                Samples::Ten(std::slice::from_raw_parts(base.cast(), len), UPPER)
            } else {
                Samples::Eight(std::slice::from_raw_parts(base.cast(), len))
            }
        };
        Ok(Plane {
            samples,
            pitch: pitch / each,
        })
    };
    Ok(Surface {
        size,
        bright: plane(0)?,
        colour: Colour::Pairs(plane(1)?),
    })
}

impl Drop for Session {
    fn drop(&mut self) {
        // SAFETY: a live session. Nothing is asked of it afterwards, and
        // `ready` is not called again.
        unsafe {
            self.decoder.wait_for_asynchronous_frames();
            self.decoder.invalidate();
        }
    }
}
