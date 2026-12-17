//! The small C ABI subset used by this decoder. All objects passed by
//! reference are opaque, including immutable CF objects. `OSStatus` and
//! `CVReturn` are i32. `CFIndex` and `CMItemCount` are signed pointer-sized.
#![allow(unsafe_code)]

use std::ffi::{c_char, c_void};

pub(super) type Object = *mut c_void;
pub(super) type Status = i32;

// CoreMedia's CMTime.h and VideoToolbox's VTDecompressionSession.h each use
// `#pragma pack(push, 4)`. CMTime is passed by value even with no timestamps.
#[repr(C, packed(4))]
pub(super) struct Time {
    value: i64,
    scale: i32,
    flags: u32,
    epoch: i64,
}

#[repr(C, packed(4))]
pub(super) struct Callback {
    pub(super) call: unsafe extern "C" fn(Object, Object, Status, u32, Object, Time, Time),
    pub(super) context: Object,
}

#[repr(C)]
pub(super) struct Size {
    pub(super) width: i32,
    pub(super) height: i32,
}

// SAFETY: declarations follow CFBase, CFDictionary, CFData, CFString,
// CFNumber and CFBoolean. The opaque callback tables are only used by address.
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    pub(super) static kCFBooleanTrue: Object;
    pub(super) static kCFTypeDictionaryKeyCallBacks: c_void;
    pub(super) static kCFTypeDictionaryValueCallBacks: c_void;
    pub(super) fn CFRelease(value: Object);
    pub(super) fn CFRetain(value: Object) -> Object;
    pub(super) fn CFDictionaryCreate(
        allocator: Object,
        keys: *const Object,
        values: *const Object,
        count: isize,
        key_callbacks: *const c_void,
        value_callbacks: *const c_void,
    ) -> Object;
    pub(super) fn CFNumberCreate(allocator: Object, kind: isize, value: *const c_void) -> Object;
    pub(super) fn CFStringCreateWithCString(
        allocator: Object,
        bytes: *const c_char,
        encoding: u32,
    ) -> Object;
    pub(super) fn CFDataCreate(allocator: Object, bytes: *const u8, size: isize) -> Object;
}

// SAFETY: mirrors the declarations in CMFormatDescription.h,
// CMBlockBuffer.h and CMSampleBuffer.h. Unused optional types are opaque.
#[link(name = "CoreMedia", kind = "framework")]
unsafe extern "C" {
    pub(super) static kCMFormatDescriptionExtension_SampleDescriptionExtensionAtoms: Object;
    pub(super) fn CMVideoFormatDescriptionCreateFromHEVCParameterSets(
        allocator: Object,
        count: usize,
        sets: *const *const u8,
        lengths: *const usize,
        length_size: i32,
        extensions: Object,
        format: *mut Object,
    ) -> Status;
    pub(super) fn CMVideoFormatDescriptionCreate(
        allocator: Object,
        codec: u32,
        width: i32,
        height: i32,
        extensions: Object,
        format: *mut Object,
    ) -> Status;
    pub(super) fn CMVideoFormatDescriptionGetDimensions(format: Object) -> Size;
    pub(super) fn CMBlockBufferCreateWithMemoryBlock(
        allocator: Object,
        memory: Object,
        length: usize,
        block_allocator: Object,
        custom_source: Object,
        offset: usize,
        data_length: usize,
        flags: u32,
        block: *mut Object,
    ) -> Status;
    pub(super) fn CMBlockBufferReplaceDataBytes(
        src: *const c_void,
        block: Object,
        offset: usize,
        size: usize,
    ) -> Status;
    pub(super) fn CMSampleBufferCreateReady(
        allocator: Object,
        block: Object,
        format: Object,
        samples: isize,
        timing_count: isize,
        timing: Object,
        size_count: isize,
        sizes: *const usize,
        buffer: *mut Object,
    ) -> Status;
}

// SAFETY: as declared in VTDecompressionSession.h and VTSession.h.
// Decode flags and info flags are UInt32 and Boolean is an unsigned byte.
#[link(name = "VideoToolbox", kind = "framework")]
unsafe extern "C" {
    pub(super) fn VTIsHardwareDecodeSupported(codec: u32) -> u8;
    pub(super) fn VTDecompressionSessionCreate(
        allocator: Object,
        format: Object,
        specification: Object,
        attributes: Object,
        callback: *const Callback,
        output: *mut Object,
    ) -> Status;
    pub(super) fn VTSessionCopyProperty(
        session: Object,
        key: Object,
        allocator: Object,
        output: *mut Object,
    ) -> Status;
    pub(super) fn VTDecompressionSessionDecodeFrame(
        session: Object,
        sample: Object,
        flags: u32,
        context: Object,
        info: *mut u32,
    ) -> Status;
    pub(super) fn VTDecompressionSessionInvalidate(session: Object);
}

// SAFETY: follows CVPixelBuffer.h. CVPixelBufferLockFlags is CVOptionFlags
// (uint64_t), plane indices and byte pitches are size_t.
#[link(name = "CoreVideo", kind = "framework")]
unsafe extern "C" {
    pub(super) static kCVPixelBufferPixelFormatTypeKey: Object;
    pub(super) fn CVPixelBufferGetWidth(image: Object) -> usize;
    pub(super) fn CVPixelBufferGetHeight(image: Object) -> usize;
    pub(super) fn CVPixelBufferGetPixelFormatType(image: Object) -> u32;
    pub(super) fn CVPixelBufferGetPlaneCount(image: Object) -> usize;
    pub(super) fn CVPixelBufferGetWidthOfPlane(image: Object, index: usize) -> usize;
    pub(super) fn CVPixelBufferGetHeightOfPlane(image: Object, index: usize) -> usize;
    pub(super) fn CVPixelBufferLockBaseAddress(image: Object, flags: u64) -> Status;
    pub(super) fn CVPixelBufferUnlockBaseAddress(image: Object, flags: u64) -> Status;
    pub(super) fn CVPixelBufferGetBytesPerRowOfPlane(image: Object, index: usize) -> usize;
    pub(super) fn CVPixelBufferGetBaseAddressOfPlane(image: Object, index: usize) -> Object;
}
