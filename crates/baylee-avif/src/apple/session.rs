//! Synchronous hardware-only decode. `CoreMedia` owns each packet while the
//! Apple decoder can use it. Only a retained pixel buffer escapes the call.
#![allow(unsafe_code)]

use std::{
    ffi::{CStr, c_void},
    ptr::null_mut,
    sync::atomic::{AtomicPtr, Ordering},
};

use super::ffi::{self, Object};
use crate::Error;

pub(super) const HEVC: u32 = u32::from_be_bytes(*b"hvc1");
pub(super) const AV1: u32 = u32::from_be_bytes(*b"av01");
pub(super) const VIDEO_NV12: u32 = u32::from_be_bytes(*b"420v");

// These public VideoToolbox constants are available starting with iOS 17.
// Resolve the two data symbols lazily so older devices can still load Baylee
// and use the software decoder. Their values are process-lifetime CFStrings.
fn hardware_keys() -> Option<(Object, Object)> {
    // SAFETY: both callers pass a name from VTDecompressionProperties.h
    // declared "const CFStringRef". The framework stays linked throughout.
    unsafe fn key(name: &CStr) -> Option<Object> {
        // SAFETY: the name is NUL-terminated, RTLD_DEFAULT searches loaded images.
        let address = unsafe { libc::dlsym(libc::RTLD_DEFAULT, name.as_ptr()) };
        // SAFETY: only dereference a successfully resolved data symbol matching
        // the immutable, pointer-sized CFStringRef constant guaranteed above.
        (!address.is_null()).then(|| unsafe { address.cast::<Object>().read() })
    }
    // SAFETY: both symbols have the documented constant type above.
    unsafe {
        Some((
            key(c"kVTVideoDecoderSpecification_RequireHardwareAcceleratedVideoDecoder")?,
            key(c"kVTDecompressionPropertyKey_UsingHardwareAcceleratedVideoDecoder")?,
        ))
    }
}

pub(super) fn available(codec: u32) -> bool {
    // SAFETY: codec is a by-value fourcc, the query owns no resources.
    hardware_keys().is_some() && unsafe { ffi::VTIsHardwareDecodeSupported(codec) != 0 }
}

/// One +1 reference from a Create, Copy or Retain call.
struct Owned(Object);

impl Owned {
    fn new(raw: Object) -> Result<Self, Error> {
        if raw.is_null() {
            Err(Error::Decode("missing Apple media object"))
        } else {
            Ok(Self(raw))
        }
    }

    fn from_call(
        reason: &'static str,
        create: impl FnOnce(*mut Object) -> ffi::Status,
    ) -> Result<Self, Error> {
        let mut output = null_mut();
        if create(&raw mut output) != 0 {
            return Err(Error::Decode(reason));
        }
        Self::new(output)
    }

    fn dictionary(key: Object, value: Object) -> Result<Self, Error> {
        // SAFETY: callers supply two live CF objects. The single-element
        // pointer arrays live for this call and standard callbacks retain both.
        Self::new(unsafe {
            ffi::CFDictionaryCreate(
                null_mut(),
                &raw const key,
                &raw const value,
                1,
                &raw const ffi::kCFTypeDictionaryKeyCallBacks,
                &raw const ffi::kCFTypeDictionaryValueCallBacks,
            )
        })
    }
}

impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: one non-null reference is owned by this non-cloneable guard.
        unsafe { ffi::CFRelease(self.0) };
    }
}

pub(super) struct Pixel(Owned);

impl Pixel {
    pub(super) fn raw(&self) -> Object {
        self.0.0
    }
}

// SAFETY: this callback is registered only for one-sample submissions with
// a live AtomicPtr as source. Neither async nor delayed output is requested.
unsafe extern "C" fn decoded(
    _: Object,
    source: Object,
    status: ffi::Status,
    info: u32,
    image: Object,
    _: ffi::Time,
    _: ffi::Time,
) {
    const DROPPED: u32 = 1 << 1;
    if status != 0 || info & DROPPED != 0 || image.is_null() || source.is_null() {
        return;
    }
    // SAFETY: decode() sets sourceFrameRefCon to a live shared AtomicPtr,
    // VT guarantees the callback finishes before decode returns. On success
    // the CVImageBuffer is valid at least until this callback returns.
    let (slot, retained) = unsafe { (&*source.cast::<AtomicPtr<c_void>>(), ffi::CFRetain(image)) };
    if slot
        .compare_exchange(null_mut(), retained, Ordering::Release, Ordering::Relaxed)
        .is_err()
    {
        // SAFETY: balance this callback's retain if a second image appears.
        unsafe { ffi::CFRelease(retained) };
    }
}

pub(super) struct Session {
    session: Owned,
    format: Owned,
}

impl Session {
    pub(super) fn hevc(sets: &[Vec<u8>; 3], width: u32, height: u32) -> Result<Self, Error> {
        let pointers = sets.each_ref().map(Vec::as_ptr);
        let lengths = sets.each_ref().map(Vec::len);
        let format = Owned::from_call("invalid HEVC parameter sets", |out| {
            // SAFETY: the parser supplied exactly three non-empty VPS/SPS/PPS
            // NALs. Both arrays and their backing slices live through the call.
            unsafe {
                ffi::CMVideoFormatDescriptionCreateFromHEVCParameterSets(
                    null_mut(),
                    sets.len(),
                    pointers.as_ptr(),
                    lengths.as_ptr(),
                    4,
                    null_mut(),
                    out,
                )
            }
        })?;
        Self::new(format, width, height)
    }

    pub(super) fn av1(config: &[u8], width: u32, height: u32) -> Result<Self, Error> {
        const UTF8: u32 = 0x0800_0100;
        // SAFETY: the key is a NUL-terminated UTF-8 literal. CFDataCreate
        // copies exactly the bytes in the configuration slice. The extension
        // constant is a process-lifetime CFStringRef from CoreMedia.
        let (key, data, extensions_key) = unsafe {
            (
                Owned::new(ffi::CFStringCreateWithCString(
                    null_mut(),
                    c"av1C".as_ptr(),
                    UTF8,
                ))?,
                Owned::new(ffi::CFDataCreate(
                    null_mut(),
                    config.as_ptr(),
                    config.len().cast_signed(),
                ))?,
                ffi::kCMFormatDescriptionExtension_SampleDescriptionExtensionAtoms,
            )
        };
        let atoms = Owned::dictionary(key.0, data.0)?;
        let extensions = Owned::dictionary(extensions_key, atoms.0)?;
        let format = Owned::from_call("invalid AV1 format", |out| {
            // SAFETY: dimensions are bounded to 3840. All extensions are
            // retained property-list objects. CoreMedia fills the out pointer.
            unsafe {
                ffi::CMVideoFormatDescriptionCreate(
                    null_mut(),
                    AV1,
                    width.cast_signed(),
                    height.cast_signed(),
                    extensions.0,
                    out,
                )
            }
        })?;
        Self::new(format, width, height)
    }

    fn new(format: Owned, width: u32, height: u32) -> Result<Self, Error> {
        let (require, using) =
            hardware_keys().ok_or(Error::Decode("missing hardware decoder keys"))?;
        // SAFETY: the format is a live CMVideoFormatDescription. Both
        // exported constants are immutable CF objects.
        let (dimensions, yes, pixel_key) = unsafe {
            (
                ffi::CMVideoFormatDescriptionGetDimensions(format.0),
                ffi::kCFBooleanTrue,
                ffi::kCVPixelBufferPixelFormatTypeKey,
            )
        };
        if dimensions.width != width.cast_signed() || dimensions.height != height.cast_signed() {
            return Err(Error::Decode("coded dimensions disagree with track"));
        }
        let spec = Owned::dictionary(require, yes)?;
        let nv12 = VIDEO_NV12.cast_signed();
        // SAFETY: kCFNumberSInt32Type (3) reads exactly one live i32 by copy.
        let kind =
            Owned::new(unsafe { ffi::CFNumberCreate(null_mut(), 3, (&raw const nv12).cast()) })?;
        let attributes = Owned::dictionary(pixel_key, kind.0)?;
        let callback = ffi::Callback {
            call: decoded,
            context: null_mut(),
        };
        let session = Owned::from_call("hardware decoder unavailable", |out| {
            // SAFETY: all references are live, and VideoToolbox copies the
            // callback record with a static function and no captured state.
            unsafe {
                ffi::VTDecompressionSessionCreate(
                    null_mut(),
                    format.0,
                    spec.0,
                    attributes.0,
                    &raw const callback,
                    out,
                )
            }
        })?;
        let decoder = Self { session, format };
        let active = Owned::from_call("cannot verify hardware decode", |out| {
            // SAFETY: a valid session and property key. A successful Copy
            // returns an owned CFBoolean through this writable pointer.
            unsafe { ffi::VTSessionCopyProperty(decoder.session.0, using, null_mut(), out) }
        })?;
        if active.0 != yes {
            return Err(Error::Decode("software fallback inside VideoToolbox"));
        }
        Ok(decoder)
    }

    pub(super) fn decode(&mut self, data: &[u8]) -> Result<Pixel, Error> {
        let len = data.len();
        let block = Owned::from_call("CoreMedia packet allocation", |out| {
            // SAFETY: the null block and allocator request owned storage from
            // CoreMedia. The full block is the sample, with no offset.
            unsafe {
                ffi::CMBlockBufferCreateWithMemoryBlock(
                    null_mut(),
                    null_mut(),
                    len,
                    null_mut(),
                    null_mut(),
                    0,
                    len,
                    0,
                    out,
                )
            }
        })?;
        // SAFETY: copy from this entire live slice into the equally sized
        // block before submitting. No borrowed data backs a retained object.
        if unsafe { ffi::CMBlockBufferReplaceDataBytes(data.as_ptr().cast(), block.0, 0, len) } != 0
        {
            return Err(Error::Decode("CoreMedia packet copy"));
        }
        let sample = Owned::from_call("CoreMedia sample construction", |out| {
            // SAFETY: the live block contains one sample of size len. Timing
            // is optional; the parent applies its verified presentation order.
            unsafe {
                ffi::CMSampleBufferCreateReady(
                    null_mut(),
                    block.0,
                    self.format.0,
                    1,
                    0,
                    null_mut(),
                    1,
                    &raw const len,
                    out,
                )
            }
        })?;
        let pixel = AtomicPtr::<c_void>::new(null_mut());
        // SAFETY: sample and session are alive. Per VTDecompressionSession.h,
        // zero flags guarantee that the callback has returned before the
        // function exits, including when another thread executes the callback.
        let status = unsafe {
            ffi::VTDecompressionSessionDecodeFrame(
                self.session.0,
                sample.0,
                0,
                (&raw const pixel).cast_mut().cast(),
                null_mut(),
            )
        };
        let image = Owned::new(pixel.load(Ordering::Acquire))?;
        if status != 0 {
            return Err(Error::Decode("hardware sample decode"));
        }
        Ok(Pixel(image))
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        // SAFETY: our session still holds its +1 reference and no asynchronous
        // work is outstanding. The Owned guard subsequently releases it.
        unsafe { ffi::VTDecompressionSessionInvalidate(self.session.0) };
    }
}
