//! Keep a read-only lock exactly while accessing the two NV12 planes.
//! Neither pitch padding nor inter-frame `IOSurface` storage leaves this module.
#![allow(unsafe_code)]

use super::{
    ffi,
    session::{Pixel, VIDEO_NV12},
};
use crate::{Error, nv12::Destination};
use std::ptr::NonNull;

const READ_ONLY: u64 = 1;

impl Pixel {
    pub(super) fn check(&self, width: usize, height: usize) -> Result<(), Error> {
        let image = self.raw();
        // SAFETY: this is a retained CVPixelBuffer from the successful
        // decompression callback. Only metadata is queried before locking.
        let valid = unsafe {
            ffi::CVPixelBufferGetPixelFormatType(image) == VIDEO_NV12
                && ffi::CVPixelBufferGetWidth(image) == width
                && ffi::CVPixelBufferGetHeight(image) == height
                && ffi::CVPixelBufferGetPlaneCount(image) == 2
                && ffi::CVPixelBufferGetWidthOfPlane(image, 0) == width
                && ffi::CVPixelBufferGetWidthOfPlane(image, 1) == width / 2
                && ffi::CVPixelBufferGetHeightOfPlane(image, 0) == height
                && ffi::CVPixelBufferGetHeightOfPlane(image, 1) == height / 2
        };
        if !valid {
            return Err(Error::Decode("wrong hardware pixel format or dimensions"));
        }
        Ok(())
    }
}

struct ReadLock<'a>(&'a Pixel);

impl Drop for ReadLock<'_> {
    fn drop(&mut self) {
        // SAFETY: this guard exists only after a successful read lock. Its
        // borrow prevents release until unlocking once with the same flags.
        unsafe { ffi::CVPixelBufferUnlockBaseAddress(self.0.raw(), READ_ONLY) };
    }
}

impl ReadLock<'_> {
    fn copy_rows(
        &self,
        plane: usize,
        width: usize,
        rows: usize,
        mut consume: impl FnMut(usize, &[u8]) -> Result<(), Error>,
    ) -> Result<(), Error> {
        let image = self.0.raw();
        // SAFETY: the retained buffer is locked, and only the two verified
        // plane indices (0 and 1) can reach this private function.
        let (pitch, address) = unsafe {
            (
                ffi::CVPixelBufferGetBytesPerRowOfPlane(image, plane),
                ffi::CVPixelBufferGetBaseAddressOfPlane(image, plane),
            )
        };
        let base =
            NonNull::new(address.cast::<u8>()).ok_or(Error::Decode("missing hardware plane"))?;
        if pitch < width
            || pitch
                .checked_mul(rows)
                .is_none_or(|n| n > isize::MAX as usize)
        {
            return Err(Error::Decode("bad hardware stride"));
        }
        for row in 0..rows {
            // SAFETY: Pixel::check validated a width-by-height 420v buffer.
            // Y has one byte per pixel and UV two per half-width pixel.
            // Both have width bytes of visible samples in each pitched row.
            // The bound above prevents offset overflow. Never read or expose
            // padding, mutable access, or a reference outliving this lock.
            let bytes =
                unsafe { std::slice::from_raw_parts(base.as_ptr().add(row * pitch), width) };
            consume(row, bytes)?;
        }
        Ok(())
    }
}

impl Pixel {
    pub(super) fn copy(
        &self,
        width: usize,
        height: usize,
        mut out: Destination<'_>,
    ) -> Result<(), Error> {
        self.check(width, height)?;
        // SAFETY: a retained NV12 pixel buffer, locked read-only. ReadLock
        // pairs every successful lock with an unlock, including error paths.
        if unsafe { ffi::CVPixelBufferLockBaseAddress(self.raw(), READ_ONLY) } != 0 {
            return Err(Error::Decode("cannot lock hardware picture"));
        }
        let lock = ReadLock(self);
        lock.copy_rows(0, width, height, |row, pixels| out.row_y(row, pixels))?;
        lock.copy_rows(1, width, height / 2, |row, chroma| out.row_uv(row, chroma))
    }
}
