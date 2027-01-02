//! A picture in the system's own memory, which its encoder reads as well.

use std::ptr::NonNull;

use objc2_core_foundation::{CFRetained, CFString};
use objc2_core_video::{
    CVPixelBuffer, CVPixelBufferGetBaseAddressOfPlane, CVPixelBufferGetBytesPerRowOfPlane,
    CVPixelBufferGetHeight, CVPixelBufferGetPixelFormatType, CVPixelBufferGetWidth,
    CVPixelBufferLockBaseAddress, CVPixelBufferLockFlags, CVPixelBufferUnlockBaseAddress,
    kCVImageBufferYCbCrMatrix_ITU_R_709_2, kCVImageBufferYCbCrMatrix_ITU_R_2020,
    kCVImageBufferYCbCrMatrixKey, kCVPixelFormatType_420YpCbCr8BiPlanarFullRange,
    kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange,
};

use crate::{Colours, Matrix, Plane};

/// Held and locked for reading until it is dropped.
pub(crate) struct Surface {
    pixels: CFRetained<CVPixelBuffer>,
    bright: Place,
    colour: Place,
}

/// Where a plane lies.
struct Place {
    at: NonNull<u8>,
    stride: usize,
    len: usize,
}

// SAFETY: a counted reference, whose count is for all threads. The memory is
// locked, so nobody changes it, and it is only read here.
unsafe impl Send for Surface {}
// SAFETY: as above, and `&Surface` gives out nothing but bytes to read.
unsafe impl Sync for Surface {}

impl Drop for Surface {
    fn drop(&mut self) {
        // SAFETY: locked once by `new`, and no slice of it is left: they
        // borrow this.
        unsafe { CVPixelBufferUnlockBaseAddress(&self.pixels, CVPixelBufferLockFlags::ReadOnly) };
    }
}

impl Surface {
    /// Its size comes with it. Nothing if it is not NV12.
    pub(super) fn new(pixels: CFRetained<CVPixelBuffer>) -> Option<(Self, (u32, u32), Colours)> {
        let kind = CVPixelBufferGetPixelFormatType(&pixels);
        let full = kind == kCVPixelFormatType_420YpCbCr8BiPlanarFullRange;
        if !full && kind != kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange {
            return None;
        }
        let size = (
            CVPixelBufferGetWidth(&pixels) & !1,
            CVPixelBufferGetHeight(&pixels) & !1,
        );
        let colours = Colours {
            matrix: matrix(&pixels),
            full,
        };
        // SAFETY: a live buffer. Unlocked by `Drop`, or right here.
        let code =
            unsafe { CVPixelBufferLockBaseAddress(&pixels, CVPixelBufferLockFlags::ReadOnly) };
        if code != 0 {
            return None;
        }
        let place = |plane: usize, high: usize| {
            let at = NonNull::new(CVPixelBufferGetBaseAddressOfPlane(&pixels, plane))?;
            let stride = CVPixelBufferGetBytesPerRowOfPlane(&pixels, plane);
            (stride >= size.0 && size.0 > 0 && high > 0).then(|| Place {
                at: at.cast(),
                stride,
                // The last line has no gap that anybody promised.
                len: stride * (high - 1) + size.0,
            })
        };
        let (bright, colour) = (place(0, size.1), place(1, size.1 / 2));
        let (Some(bright), Some(colour)) = (bright, colour) else {
            // SAFETY: locked above, and nothing of it was given out.
            unsafe { CVPixelBufferUnlockBaseAddress(&pixels, CVPixelBufferLockFlags::ReadOnly) };
            return None;
        };
        let wide = u32::try_from(size.0).ok()?;
        let high = u32::try_from(size.1).ok()?;
        Some((
            Self {
                pixels,
                bright,
                colour,
            },
            (wide, high),
            colours,
        ))
    }

    pub(crate) fn planes(&self) -> (Plane<'_>, Plane<'_>) {
        let plane = |place: &Place| Plane {
            // SAFETY: so many bytes of the plane, which stays where it is and
            // as it is while this holds its lock.
            bytes: unsafe { std::slice::from_raw_parts(place.at.as_ptr(), place.len) },
            stride: place.stride,
        };
        (plane(&self.bright), plane(&self.colour))
    }

    pub(crate) fn pixels(&self) -> &CVPixelBuffer {
        &self.pixels
    }
}

/// What the system says the numbers stand for, or what it takes for granted.
#[allow(deprecated, reason = "the newer one is not in macOS 11")]
fn matrix(pixels: &CVPixelBuffer) -> Matrix {
    // SAFETY: names the framework defines, a live buffer, and no place for
    // what is not asked.
    let (said, hd, uhd) = unsafe {
        (
            pixels.get_attachment(kCVImageBufferYCbCrMatrixKey, std::ptr::null_mut()),
            kCVImageBufferYCbCrMatrix_ITU_R_709_2,
            kCVImageBufferYCbCrMatrix_ITU_R_2020,
        )
    };
    let said = said.and_then(|said| said.downcast::<CFString>().ok());
    match said {
        Some(said) if *said == *hd => Matrix::Bt709,
        Some(said) if *said == *uhd => Matrix::Bt2020,
        _ => Matrix::Bt601,
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use objc2_core_video::{CVAttachmentMode, CVPixelBufferCreate};

    /// A buffer of the system's own, without a camera.
    pub(in crate::apple) fn buffer(size: (usize, usize), kind: u32) -> CFRetained<CVPixelBuffer> {
        let mut made = std::ptr::null_mut();
        // SAFETY: a place of ours for the new buffer, which is then ours.
        unsafe {
            let code =
                CVPixelBufferCreate(None, size.0, size.1, kind, None, NonNull::from(&mut made));
            assert_eq!(code, 0);
            CFRetained::from_raw(NonNull::new(made).unwrap())
        }
    }

    fn fill(pixels: &CVPixelBuffer, high: usize) {
        let flags = CVPixelBufferLockFlags(0);
        // SAFETY: locked for writing while the lines of both planes, which are
        // as long as it says, are written.
        unsafe {
            assert_eq!(CVPixelBufferLockBaseAddress(pixels, flags), 0);
            for (plane, high) in [(0, high), (1, high / 2)] {
                let at = CVPixelBufferGetBaseAddressOfPlane(pixels, plane).cast::<u8>();
                let stride = CVPixelBufferGetBytesPerRowOfPlane(pixels, plane);
                for y in 0..high {
                    at.add(y * stride)
                        .write_bytes((100 * plane + y) as u8, stride);
                }
            }
            CVPixelBufferUnlockBaseAddress(pixels, flags);
        }
    }

    #[test]
    fn both_planes_are_where_the_system_put_them() {
        let pixels = buffer((322, 50), kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange);
        fill(&pixels, 50);
        // SAFETY: the system's own words for it.
        unsafe {
            pixels.set_attachment(
                kCVImageBufferYCbCrMatrixKey,
                kCVImageBufferYCbCrMatrix_ITU_R_709_2,
                CVAttachmentMode::ShouldPropagate,
            );
        }
        let (surface, size, colours) = Surface::new(pixels.clone()).unwrap();
        assert_eq!(size, (322, 50));
        assert_eq!(
            colours,
            Colours {
                matrix: Matrix::Bt709,
                full: false
            }
        );
        let (bright, colour) = surface.planes();
        for (plane, high, first) in [(bright, 50, 0), (colour, 25, 100)] {
            let lines = plane.lines(322, high).unwrap();
            for (y, line) in lines.enumerate() {
                assert!(line.iter().all(|&byte| usize::from(byte) == first + y));
            }
        }
        drop(surface);
        // Given back: it may be written again.
        fill(&pixels, 50);
    }

    #[test]
    fn what_is_not_nv12_is_refused() {
        let pixels = buffer((64, 64), u32::from_be_bytes(*b"BGRA"));
        assert!(Surface::new(pixels).is_none());
        let pixels = buffer((64, 64), kCVPixelFormatType_420YpCbCr8BiPlanarFullRange);
        let (_, _, colours) = Surface::new(pixels).unwrap();
        assert!(colours.full);
        assert_eq!(colours.matrix, Matrix::Bt601);
    }
}
