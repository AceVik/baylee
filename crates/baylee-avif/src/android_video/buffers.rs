//! JNI addresses are borrowed only while a synchronous `MediaCodec` slot
//! is dequeued. The NIO view may have a shorter limit than its allocation.
//! `YUV_420_888` exposes three planes, including on NV12 and NV21 devices.

#![allow(unsafe_code)]

#[cfg(target_os = "android")]
use super::decoder::Output;
use super::{Attempt, Failed};
use crate::nv12::Destination;
#[cfg(target_os = "android")]
use jni::{
    Env, jni_sig, jni_str,
    objects::{JByteBuffer, JObject, JObjectArray},
};

#[cfg(target_os = "android")]
fn limits(env: &mut Env, buffer: &JByteBuffer) -> Attempt<(usize, usize)> {
    let capacity = env.get_direct_buffer_capacity(buffer)?;
    let position = env
        .call_method(buffer, jni_str!("position"), jni_sig!("()I"), &[])?
        .i()?;
    let limit = env
        .call_method(buffer, jni_str!("limit"), jni_sig!("()I"), &[])?
        .i()?;
    if position < 0 || limit < position || limit as usize > capacity {
        return Err(Failed);
    }
    Ok((position as usize, limit as usize))
}

#[cfg(target_os = "android")]
pub(super) fn write(env: &mut Env, handle: JObject, coded: &[u8]) -> Attempt<()> {
    let buffer = env.cast_local::<JByteBuffer>(handle)?;
    let (position, limit) = limits(env, &buffer)?;
    if position != 0
        || env
            .call_method(&buffer, jni_str!("isReadOnly"), jni_sig!("()Z"), &[])?
            .z()?
    {
        return Err(Failed);
    }
    let base = env.get_direct_buffer_address(&buffer)?;
    // SAFETY: This is the writable direct input buffer for the current
    // dequeued index. Its address remains live until queueInputBuffer,
    // called only after this copy. The compressed slice belongs to a
    // distinct Rust allocation; limit was checked against the direct view.
    unsafe { fill_input(base, limit, coded) }
}

/// # Safety
/// The caller controls a writable allocation spanning `limit` bytes at
/// `base` that does not overlap `coded`.
unsafe fn fill_input(base: *mut u8, limit: usize, coded: &[u8]) -> Attempt<()> {
    if coded.is_empty() || coded.len() > limit {
        return Err(Failed);
    }
    // SAFETY: The entire source slice fits the exclusive input allocation.
    unsafe {
        std::ptr::copy_nonoverlapping(coded.as_ptr(), base, coded.len());
    }
    Ok(())
}

#[derive(Clone, Copy)]
struct Layout {
    position: usize,
    limit: usize,
    stride: usize,
    step: usize,
}

impl Layout {
    fn check(self, width: usize, height: usize) -> Attempt<()> {
        if width == 0 || height == 0 || !(1..=2).contains(&self.step) {
            return Err(Failed);
        }
        let row = (width - 1)
            .checked_mul(self.step)
            .and_then(|n| n.checked_add(1))
            .ok_or(Failed)?;
        let end = (height - 1)
            .checked_mul(self.stride)
            .and_then(|n| n.checked_add(self.position))
            .and_then(|n| n.checked_add(row))
            .ok_or(Failed)?;
        if self.stride < row || end > self.limit || end > isize::MAX as usize {
            return Err(Failed);
        }
        Ok(())
    }

    /// # Safety
    /// The caller holds the direct plane's allocation through this call.
    /// The bytes at pixel positions inside the declared view are initialized
    /// and do not overlap the Rust destination.
    unsafe fn copy(
        self,
        base: *const u8,
        plane: usize,
        height: usize,
        dest: &mut Destination<'_>,
    ) -> Attempt<()> {
        let width = dest.row_mut(plane, 0).map_err(|_| Failed)?.len();
        self.check(width, height)?;
        for row in 0..height {
            let out = dest.row_mut(plane, row).map_err(|_| Failed)?;
            let start = self.position + row * self.stride;
            // SAFETY: check places every visible sample, through the last
            // byte of the final row, within the plane. All destination rows
            // have the same visible width. Gaps and padding are never read.
            unsafe {
                let ptr = base.add(start);
                if self.step == 1 {
                    std::ptr::copy_nonoverlapping(ptr, out.as_mut_ptr(), width);
                } else {
                    for (i, pixel) in out.iter_mut().enumerate() {
                        *pixel = ptr.add(2 * i).read();
                    }
                }
            }
        }
        Ok(())
    }
}

#[cfg(target_os = "android")]
fn visible_size(env: &mut Env, image: &JObject, width: u32, height: u32) -> Attempt<()> {
    let format = env
        .call_method(image, jni_str!("getFormat"), jni_sig!("()I"), &[])?
        .i()?;
    if format != 35 {
        // Android ImageFormat.YUV_420_888
        return Err(Failed);
    }
    // Permit a padded coded height but never a shifted crop. In particular
    // some HEVC decoders round a 720-row track up to a larger CTU boundary.
    let crop = env
        .call_method(
            image,
            jni_str!("getCropRect"),
            jni_sig!("()Landroid/graphics/Rect;"),
            &[],
        )?
        .l()?;
    if env.get_field(&crop, jni_str!("left"), jni_sig!("I"))?.i()? != 0
        || env.get_field(&crop, jni_str!("top"), jni_sig!("I"))?.i()? != 0
        || env
            .get_field(&crop, jni_str!("right"), jni_sig!("I"))?
            .i()?
            != width as i32
        || env
            .get_field(&crop, jni_str!("bottom"), jni_sig!("I"))?
            .i()?
            != height as i32
    {
        return Err(Failed);
    }
    Ok(())
}

#[cfg(target_os = "android")]
pub(super) fn copy(
    env: &mut Env,
    image: &JObject,
    width: u32,
    height: u32,
    output: &mut Output<'_>,
) -> Attempt<()> {
    if image.is_null() {
        return Err(Failed);
    }
    visible_size(env, image, width, height)?;
    let values = env
        .call_method(
            image,
            jni_str!("getPlanes"),
            jni_sig!("()[Landroid/media/Image$Plane;"),
            &[],
        )?
        .l()?;
    let planes = env.cast_local::<JObjectArray>(values)?;
    if planes.len(env)? != 3 {
        return Err(Failed);
    }
    let mut dest = match output {
        Output::Packed(out) => Destination::frame(out, width, height),
        Output::Aligned(out) => Destination::aligned(out, width, height),
        Output::Discard => return Ok(()),
    };
    for index in 0..3 {
        let plane = planes.get_element(env, index)?;
        let stride = env
            .call_method(&plane, jni_str!("getRowStride"), jni_sig!("()I"), &[])?
            .i()?;
        let step = env
            .call_method(&plane, jni_str!("getPixelStride"), jni_sig!("()I"), &[])?
            .i()?;
        if stride <= 0 || step <= 0 || (index == 0 && step != 1) {
            return Err(Failed);
        }
        let view = env
            .call_method(
                &plane,
                jni_str!("getBuffer"),
                jni_sig!("()Ljava/nio/ByteBuffer;"),
                &[],
            )?
            .l()?;
        let buffer = env.cast_local::<JByteBuffer>(view)?;
        let (position, limit) = limits(env, &buffer)?;
        let base = env.get_direct_buffer_address(&buffer)?;
        let layout = Layout {
            position,
            limit,
            stride: stride as usize,
            step: step as usize,
        };
        let rows = if index == 0 { height } else { height / 2 };
        // SAFETY: Image.Plane.getBuffer returns the direct buffer of a
        // live YUV_420_888 image. We retain the image, plane and buffer
        // while copying. Their lifetime ends at releaseOutputBuffer, after
        // this call. No other thread can release the exclusively held slot.
        // Each populated pixel is read into an independent Rust allocation.
        unsafe {
            layout.copy(base, index, rows as usize, &mut dest)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AlignedPlanes, Frame};

    #[test]
    fn input_never_truncates_an_access_unit_or_writes_outside_the_view() {
        let mut bytes = [0xa5; 7];
        let base = bytes[1..6].as_mut_ptr();
        // SAFETY: The five-byte region is writable and none of the inputs
        // alias it. The surrounding sentinel bytes are outside that region.
        unsafe {
            assert!(fill_input(base, 5, &[]).is_err());
            assert!(fill_input(base, 5, &[0; 6]).is_err());
            fill_input(base, 5, &[1, 2, 3, 4, 5]).unwrap();
        }
        assert_eq!(bytes, [0xa5, 1, 2, 3, 4, 5, 0xa5]);
    }

    #[test]
    fn padded_and_interleaved_views_copy_only_pixels_right_up_to_the_limit() {
        for width in [2, 6, 16, 130, 1280] {
            for plane in 0..3 {
                for step in [1, 2] {
                    let cols = if plane == 0 { width } else { width / 2 };
                    let rows = if plane == 0 { 6 } else { 3 };
                    for extra in [0, 1, 7, 32] {
                        let stride = cols * step + extra;
                        let position = 3;
                        let limit = position + stride * (rows - 1) + (cols - 1) * step + 1;
                        let data: Vec<_> = (0..limit).map(|i| (i % 251) as u8).collect();
                        let layout = Layout {
                            position,
                            limit,
                            stride,
                            step,
                        };
                        assert!(
                            Layout {
                                limit: limit - 1,
                                ..layout
                            }
                            .check(cols, rows)
                            .is_err()
                        );
                        let mut packed = Frame::default();
                        let mut aligned = AlignedPlanes::default();
                        for mut target in [
                            Destination::frame(&mut packed, width as u32, 6),
                            Destination::aligned(&mut aligned, width as u32, 6),
                        ] {
                            // SAFETY: The immutable, initialized test buffer
                            // is exactly the declared length and stays live.
                            unsafe { layout.copy(data.as_ptr(), plane, rows, &mut target) }
                                .unwrap();
                            for y in 0..rows {
                                let row = target.row_mut(plane, y).unwrap();
                                for (x, pixel) in row.iter().enumerate() {
                                    assert_eq!(*pixel, data[position + y * stride + x * step]);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn offset_stride_and_overflow_are_checked_before_access() {
        let good = Layout {
            position: 0,
            limit: 64,
            stride: 8,
            step: 1,
        };
        for bad in [
            Layout {
                position: 1,
                ..good
            },
            Layout {
                position: usize::MAX,
                ..good
            },
            Layout { stride: 7, ..good },
            Layout {
                stride: usize::MAX,
                ..good
            },
            Layout { step: 0, ..good },
            Layout { step: 2, ..good },
            Layout { step: 3, ..good },
        ] {
            assert!(bad.check(8, 8).is_err());
        }
    }
}
