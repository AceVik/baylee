//! A read-only local movie for the Source Reader, with no URL, manifest,
//! custom handlers or original container metadata. Allocate a single
//! stream; both codecs write their checked access units straight to it.
#![allow(unsafe_code)]

use windows::{
    Win32::{
        Foundation::HGLOBAL,
        Media::MediaFoundation::{IMFAttributes, IMFByteStream, MF_BYTESTREAM_CONTENT_TYPE},
        System::Com::{IStream, STREAM_SEEK_SET, StructuredStorage::CreateStreamOnHGlobal},
    },
    core::{Interface, w},
};

use super::{api::Runtime, reader::checked};
use crate::{Bounds, Error, Track};

fn write(stream: &IStream, bytes: &[u8]) -> Result<(), Error> {
    let count = u32::try_from(bytes.len()).map_err(|_| Error::TooLarge(bytes.len()))?;
    let mut written = 0;
    // SAFETY: count fits the live input slice; the memory stream copies it
    // synchronously. The output count is a separate writable u32.
    checked(unsafe { stream.Write(bytes.as_ptr().cast(), count, Some(&raw mut written)) }.ok())?;
    if written != count {
        return Err(Error::Decode("short memory stream write"));
    }
    Ok(())
}

pub(super) fn movie(
    runtime: &Runtime,
    header: &[u8],
    bytes: &[u8],
    track: &Track,
) -> Result<IMFByteStream, Error> {
    let size = track
        .samples
        .iter()
        .try_fold(header.len(), |sum, s| sum.checked_add(s.len))
        .ok_or(Error::TooLarge(bytes.len()))?;
    if size > Bounds::SHIPPED_LOOP.max_bytes + 256 * 1024 {
        return Err(Error::TooLarge(size));
    }
    // SAFETY: a null initial HGLOBAL requests an empty allocation, which
    // the stream owns until its last COM reference goes away.
    let stream = checked(unsafe { CreateStreamOnHGlobal(HGLOBAL::default(), true) })?;
    // SAFETY: this new, privately owned stream has no concurrent readers.
    checked(unsafe { stream.SetSize(size as u64) })?;
    write(&stream, header)?;
    for s in &track.samples {
        let data = bytes
            .get(s.offset..)
            .and_then(|b| b.get(..s.len))
            .ok_or(Error::Truncated("hardware decoder sample"))?;
        write(&stream, data)?;
    }
    // SAFETY: rewind before transferring control to Media Foundation.
    checked(unsafe { stream.Seek(0, STREAM_SEEK_SET, None) })?;
    let stream = runtime.stream(&stream)?;
    if let Ok(attrs) = stream.cast::<IMFAttributes>() {
        // SAFETY: static, NUL-terminated MIME type and a live COM object.
        checked(unsafe { attrs.SetString(&MF_BYTESTREAM_CONTENT_TYPE, w!("video/mp4")) })?;
    }
    Ok(stream)
}
