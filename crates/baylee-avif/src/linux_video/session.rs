//! Native ownership boundary. Only complete checked access units go in.
//! CPU frames, unexpected geometry and negative/padded row overruns fail
//! before any picture data is read.
#![allow(unsafe_code)]

use super::abi::{Api, Hardware, Packet, Picture, Ptr};
use super::{Destination, Error, Result};
use std::ffi::{CStr, c_int};
use std::mem::{align_of, offset_of, size_of};
use std::ptr::{null, null_mut};

const END: c_int = -(i32::from_le_bytes(*b"EOF "));

pub(super) fn devices() -> impl Iterator<Item = (&'static CStr, &'static CStr)> {
    // Enumerate concrete render nodes. A hybrid laptop can have a dGPU
    // supporting AV1 when its default display adapter only supports HEVC.
    [
        (c"vaapi", c"/dev/dri/renderD128"),
        (c"vaapi", c"/dev/dri/renderD129"),
        (c"vaapi", c"/dev/dri/renderD130"),
        (c"vaapi", c"/dev/dri/renderD131"),
        (c"cuda", c"0"),
        (c"cuda", c"1"),
    ]
    .into_iter()
    .filter(|&(device, node)| {
        let path = if device == c"cuda" {
            if node == c"0" {
                "/dev/nvidia0"
            } else {
                "/dev/nvidia1"
            }
        } else {
            node.to_str().unwrap_or_default()
        };
        std::path::Path::new(path).exists()
    })
}

/// Verify both ends of the public hardware field group without copying the
/// large, version-dependent leading portion of `AVCodecContext`. All three
/// offsets come from the *loaded* library's `AVClass`, never from the media.
fn device_offset(error: usize, flags: usize, extra: usize) -> Option<usize> {
    let start = error
        .checked_add(size_of::<c_int>())?
        .checked_next_multiple_of(align_of::<Hardware>())?;
    if error == 0
        || start.checked_add(offset_of!(Hardware, flags))? != flags
        || start.checked_add(offset_of!(Hardware, extra))? != extra
    {
        return None;
    }
    start.checked_add(offset_of!(Hardware, device))
}

/// Own one padded, immutable `FFmpeg` packet across all loop iterations.
pub(super) struct AccessUnit {
    api: &'static Api,
    packet: Ptr,
}

impl Drop for AccessUnit {
    fn drop(&mut self) {
        // SAFETY: this is our sole packet. The decoder owns its own
        // reference if it still needs data, even on an early error.
        unsafe { (self.api.av_packet_free)(&raw mut self.packet) };
    }
}

impl AccessUnit {
    pub(super) fn new(api: &'static Api, data: &[u8]) -> Result<Self> {
        let len = c_int::try_from(data.len()).map_err(|_| Error::TooLarge(data.len()))?;
        // SAFETY: the allocator takes no arguments and returns a fresh
        // packet or null. Both states can be dropped with av_packet_free.
        let packet = unsafe { (api.av_packet_alloc)() };
        let unit = Self { api, packet };
        // SAFETY: a blank packet receives len writable bytes with the
        // required zero padding. The drop guard covers allocation failure.
        if packet.is_null() || unsafe { (api.av_new_packet)(packet, len) } < 0 {
            return Err(Error::Decode("hardware packet allocation"));
        }
        // SAFETY: success populated the AVPacket prefix. The source is
        // external to this fresh AVBuffer. Do not touch the zero padding.
        unsafe {
            let packet = &*packet.cast::<Packet>();
            if packet.size != len || packet.data.is_null() {
                return Err(Error::Decode("hardware packet size"));
            }
            std::ptr::copy_nonoverlapping(data.as_ptr(), packet.data, data.len());
        }
        Ok(unit)
    }
}

pub(super) struct Session {
    api: &'static Api,
    context: Ptr,
    surface: Ptr,
    host: Ptr,
    width: u32,
    height: u32,
    hardware: c_int,
    nv12: c_int,
}

impl Drop for Session {
    fn drop(&mut self) {
        // SAFETY: all three allocation APIs free and null their own outputs.
        // All accept NULL objects, including after partial setup failure.
        unsafe {
            (self.api.av_frame_free)(&raw mut self.host);
            (self.api.av_frame_free)(&raw mut self.surface);
            (self.api.avcodec_free_context)(&raw mut self.context);
        }
    }
}

impl Session {
    pub(super) fn open(
        api: &'static Api,
        codec: &CStr,
        device: &CStr,
        node: &CStr,
        width: u32,
        height: u32,
    ) -> Result<Self> {
        // SAFETY: all three identifiers are constant C strings. The
        // selected library stays loaded for the life of this process.
        let (codec, kind, hardware, nv12) = unsafe {
            (
                (api.avcodec_find_decoder_by_name)(codec.as_ptr()),
                (api.av_hwdevice_find_type_by_name)(device.as_ptr()),
                (api.av_get_pix_fmt)(device.as_ptr()),
                (api.av_get_pix_fmt)(c"nv12".as_ptr()),
            )
        };
        if codec.is_null() || kind <= 0 || hardware < 0 || nv12 < 0 {
            return Err(Error::Decode("missing hardware codec"));
        }
        // SAFETY: codec was just verified and each owned object goes to
        // the Session drop guard before any fallible operation.
        let session = unsafe {
            Self {
                api,
                context: (api.avcodec_alloc_context3)(codec),
                surface: (api.av_frame_alloc)(),
                host: (api.av_frame_alloc)(),
                width,
                height,
                hardware,
                nv12,
            }
        };
        if [session.context, session.surface, session.host]
            .iter()
            .any(|p| p.is_null())
        {
            return Err(Error::Decode("video allocation failed"));
        }
        let ctx = session.context;
        // Allow coded block padding, but verify exact display size below.
        let limit =
            i64::from(width.next_multiple_of(128)) * i64::from(height.next_multiple_of(128));
        // SAFETY: unopened private context, public integer AVOptions,
        // default search scope (never child or codec-private options).
        if unsafe {
            (api.av_opt_set_int)(ctx, c"max_pixels".as_ptr(), limit, 0) < 0
                || (api.av_opt_set_int)(ctx, c"threads".as_ptr(), 1, 0) < 0
        } {
            return Err(Error::Decode("cannot bound hardware codec"));
        }
        let slot = session.device_slot()?;
        // SAFETY: slot is the verified, currently-null hw_device_ctx.
        // libavutil returns an owned AVBufferRef or NULL. From this point
        // avcodec_free_context owns that reference on all paths. The
        // default get_format selects the supplied device if supported.
        if unsafe {
            (api.av_hwdevice_ctx_create)(slot, kind, node.as_ptr(), null_mut(), 0) < 0
                || (api.avcodec_open2)(ctx, codec, null_mut()) < 0
        } {
            return Err(Error::Decode("hardware device unavailable"));
        }
        Ok(session)
    }

    fn device_slot(&self) -> Result<*mut Ptr> {
        let incompatible = || Error::Decode("unsupported hardware ABI");
        let offset = |key: &CStr| {
            // SAFETY: context is an allocated AVCodecContext. No recursive
            // option search: offsets belong to this exact public object.
            let field = unsafe {
                (self.api.av_opt_find)(self.context, key.as_ptr(), null(), 0, 0).as_ref()
            }?;
            usize::try_from(field.offset).ok()
        };
        let at = device_offset(
            offset(c"err_detect").ok_or_else(incompatible)?,
            offset(c"hwaccel_flags").ok_or_else(incompatible)?,
            offset(c"extra_hw_frames").ok_or_else(incompatible)?,
        )
        .ok_or_else(incompatible)?;
        // SAFETY: the three AVClass offsets identify a complete, aligned
        // hardware block inside this allocation on ABI 61–63. The public
        // hw_device_ctx field immediately precedes hwaccel_flags, and is
        // settable by the caller before avcodec_open2. It starts as NULL.
        let slot = unsafe { self.context.byte_add(at).cast::<Ptr>() };
        // SAFETY: the field is initialized and nobody else owns the context.
        if !unsafe { slot.read() }.is_null() {
            return Err(incompatible());
        }
        Ok(slot)
    }

    pub(super) fn send(&mut self, unit: Option<&AccessUnit>) -> Result<()> {
        let packet = unit.map_or(null_mut(), |unit| unit.packet);
        // SAFETY: NULL drains, otherwise this is a live AVPacket from our
        // single system API. send_packet does not write to the packet and
        // keeps its own reference to the buffer if needed after returning.
        let status = unsafe { (self.api.avcodec_send_packet)(self.context, packet) };
        if status != 0 {
            return Err(Error::Decode("hardware packet refused"));
        }
        Ok(())
    }

    pub(super) fn receive(&mut self) -> Result<bool> {
        // SAFETY: both objects are live and exclusively owned. A call to
        // receive releases the preceding picture before writing another.
        match unsafe { (self.api.avcodec_receive_frame)(self.context, self.surface) } {
            0 => {
                // SAFETY: success initialized the public video frame prefix.
                let surface = unsafe { &*self.surface.cast::<Picture>() };
                if !self.matches(surface, self.hardware) {
                    return Err(Error::Decode("missing hardware surface"));
                }
                Ok(true)
            }
            n if n == -libc::EAGAIN => Ok(false),
            _ => Err(Error::Decode("hardware stream ended early")),
        }
    }

    pub(super) fn rewind(&mut self) -> Result<()> {
        // SAFETY: only called after all declared frames and the drain
        // signal. Refuse extra frames and reset references before the IDR.
        unsafe {
            if (self.api.avcodec_receive_frame)(self.context, self.surface) != END {
                return Err(Error::Decode("hardware decoder did not drain"));
            }
            (self.api.avcodec_flush_buffers)(self.context);
        }
        Ok(())
    }

    fn matches(&self, image: &Picture, format: c_int) -> bool {
        image.width == self.width as c_int
            && image.height == self.height as c_int
            && image.format == format
    }

    pub(super) fn download(&mut self) -> Result<()> {
        // SAFETY: receive succeeded with the exact device pixel format.
        // Transfer into an unreferenced frame allocated by the same API.
        unsafe {
            (self.api.av_frame_unref)(self.host);
            if (self.api.av_hwframe_transfer_data)(self.host, self.surface, 0) != 0
                || !self.matches(&*self.host.cast::<Picture>(), self.nv12)
            {
                return Err(Error::Decode("hardware NV12 transfer"));
            }
        }
        Ok(())
    }

    pub(super) fn copy(&self, mut out: Destination<'_>) -> Result<()> {
        // SAFETY: download returned a live 8-bit NV12 frame of this exact
        // size, retained until the next exclusive decoder operation.
        let frame = unsafe { &*self.host.cast::<Picture>() };
        let width = self.width as usize;
        for plane in 0..2 {
            let rows = (self.height as usize) >> plane;
            let bad = || Error::Decode("invalid hardware plane");
            let pitch = usize::try_from(frame.stride[plane]).map_err(|_| bad())?;
            let base = frame.data[plane];
            // SAFETY: only NV12 luma and interleaved chroma are requested.
            // The borrowed AVBufferRef stays alive along with the picture.
            let buffer =
                unsafe { (self.api.av_frame_get_plane_buffer)(self.host, plane as c_int).as_ref() }
                    .ok_or_else(bad)?;
            let start = base
                .addr()
                .checked_sub(buffer.data.addr())
                .ok_or_else(bad)?;
            if base.is_null()
                || buffer.data.is_null()
                || pitch < width
                || !fits(start, pitch, width, rows, buffer.size)
            {
                return Err(bad());
            }
            for row in 0..rows {
                // SAFETY: checked the entire visible span against its
                // containing buffer, including the last row. Each NV12
                // plane has width initialized bytes per row. Skip padding.
                let data = unsafe { std::slice::from_raw_parts(base.add(row * pitch), width) };
                if plane == 0 {
                    out.row_y(row, data)?;
                } else {
                    out.row_uv(row, data)?;
                }
            }
        }
        Ok(())
    }
}

fn fits(start: usize, pitch: usize, width: usize, rows: usize, size: usize) -> bool {
    rows.checked_sub(1)
        .and_then(|n| n.checked_mul(pitch))
        .and_then(|n| n.checked_add(width))
        .and_then(|n| n.checked_add(start))
        .is_some_and(|end| end <= size && isize::try_from(end).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_three_public_layout_anchors_must_agree() {
        let error = 128;
        let start = (error + 4_usize).next_multiple_of(align_of::<Hardware>());
        let flags = start + 4 * size_of::<Ptr>();
        assert_eq!(
            device_offset(error, flags, flags + 4),
            Some(flags - size_of::<Ptr>())
        );
        assert_eq!(device_offset(error + 8, flags, flags + 4), None);
        assert_eq!(device_offset(error, flags, flags + 8), None);
        assert_eq!(device_offset(usize::MAX, flags, flags + 4), None);
    }

    #[test]
    fn offsets_and_last_row_are_checked_without_reading_padding() {
        assert!(fits(2, 8, 6, 3, 24));
        assert!(!fits(2, 8, 6, 3, 23));
        assert!(!fits(2, 8, 6, 0, 24));
        assert!(!fits(usize::MAX, 1, 1, 1, 1));
        assert!(!fits(0, usize::MAX, 1, 2, usize::MAX));
        assert!(!fits(0, 1, 1, isize::MAX as usize + 1, usize::MAX));
    }
}
