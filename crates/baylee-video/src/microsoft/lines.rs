//! The memory of a picture, where the system left it.

use std::ptr::NonNull;

use windows::{
    Win32::Media::MediaFoundation::{
        IMF2DBuffer2, IMFMediaBuffer, IMFSample, MF2DBuffer_LockFlags_Read,
    },
    core::{Interface, Result},
};

/// The memory of a picture, or of whatever else a sample holds, while we read
/// it.
pub(crate) struct Locked {
    buffer: IMFMediaBuffer,
    /// The same, if it knows about lines.
    flat: Option<IMF2DBuffer2>,
    first: NonNull<u8>,
    len: usize,
    /// Bytes from one line to the next.
    pub(crate) pitch: usize,
}

impl Locked {
    /// `pitch` is for memory that does not know its own.
    pub(crate) fn new(sample: &IMFSample, pitch: usize) -> Result<Self> {
        // SAFETY: questions to a live object.
        let buffer = unsafe {
            if sample.GetBufferCount()? == 1 {
                sample.GetBufferByIndex(0)
            } else {
                sample.ConvertToContiguousBuffer()
            }
        }?;
        if let Some(flat) = buffer.cast::<IMF2DBuffer2>().ok().and_then(lines) {
            let (flat, first, len, pitch) = flat;
            return Ok(Self {
                buffer,
                flat: Some(flat),
                first,
                len,
                pitch,
            });
        }
        let (mut first, mut len) = (std::ptr::null_mut(), 0);
        // SAFETY: places of ours for where the memory is and how much of it
        // was filled. Unlocked by `drop`.
        unsafe { buffer.Lock(&raw mut first, None, Some(&raw mut len)) }?;
        Ok(Self {
            buffer,
            flat: None,
            first: NonNull::new(first).unwrap_or(NonNull::dangling()),
            len: if first.is_null() { 0 } else { len as usize },
            pitch,
        })
    }

    pub(crate) fn bytes(&self) -> &[u8] {
        // SAFETY: as much as the system said, locked for us until `drop`, and
        // nobody writes to a picture that was handed out.
        unsafe { std::slice::from_raw_parts(self.first.as_ptr(), self.len) }
    }
}

/// Locks memory that knows about lines: the first one, all bytes from there
/// on, and how far it is to the next.
fn lines(flat: IMF2DBuffer2) -> Option<(IMF2DBuffer2, NonNull<u8>, usize, usize)> {
    let (mut first, mut pitch) = (std::ptr::null_mut::<u8>(), 0);
    let (mut all, mut len) = (std::ptr::null_mut::<u8>(), 0);
    // SAFETY: places of ours for the answers. Unlocked below or by `drop`.
    unsafe {
        flat.Lock2DSize(
            MF2DBuffer_LockFlags_Read,
            &raw mut first,
            &raw mut pitch,
            &raw mut all,
            &raw mut len,
        )
    }
    .ok()?;
    let rest = first.addr().checked_sub(all.addr());
    let rest = rest.and_then(|before| (len as usize).checked_sub(before));
    if let (Some(first), Some(rest), Ok(pitch @ 1..)) =
        (NonNull::new(first), rest, usize::try_from(pitch))
    {
        return Some((flat, first, rest, pitch));
    }
    // SAFETY: locked above.
    let _ = unsafe { flat.Unlock2D() };
    None
}

impl Drop for Locked {
    fn drop(&mut self) {
        // SAFETY: locked once by `new` in the same way.
        let _ = unsafe {
            match &self.flat {
                Some(flat) => flat.Unlock2D(),
                None => self.buffer.Unlock(),
            }
        };
    }
}
