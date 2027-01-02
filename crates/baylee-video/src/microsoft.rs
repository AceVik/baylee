//! Media Foundation and the graphics card, as far as videos need them.
//!
//! Media Foundation's libraries are found while the program runs: the editions
//! of Windows without media features do not have them, and there the game
//! starts all the same. Only those of the system's own folder are taken. They
//! are started once and stay, as their threads do: only the helper process
//! uses them, and it ends with its video.

#![allow(unsafe_code)]

pub(crate) mod card;
pub(crate) mod lines;

use std::{ffi::c_void, sync::OnceLock};

use windows::{
    Win32::{
        Media::MediaFoundation::{
            IMFActivate, IMFAttributes, IMFByteStream, IMFDXGIDeviceManager, IMFMediaBuffer,
            IMFMediaType, IMFSample, IMFSourceReader, MF_BYTESTREAM_CONTENT_TYPE, MF_MT_MAJOR_TYPE,
            MF_MT_SUBTYPE, MF_VERSION, MFMediaType_Audio, MFMediaType_Video, MFSTARTUP_NOSOCKET,
            MFT_CATEGORY_AUDIO_ENCODER, MFT_ENUM_FLAG, MFT_REGISTER_TYPE_INFO,
        },
        System::{
            Com::{CoIncrementMTAUsage, CoTaskMemFree, IStream},
            LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW},
        },
    },
    core::{Error, GUID, HRESULT, HSTRING, Interface, Result, s, w},
};

use crate::{Codec, encode::Refused};

/// Steps of Media Foundation's clock in a millisecond.
pub(crate) const STEPS: i64 = 10_000;

/// What the system said about `what`.
pub(crate) fn failed(what: &'static str) -> impl FnOnce(Error) -> Refused {
    move |error| Refused {
        what,
        code: error.code().0,
    }
}

// The signatures of the system's headers. `Option` of an interface is the
// pointer they write, which may be none.
type Startup = unsafe extern "system" fn(u32, u32) -> HRESULT;
type Manager = unsafe extern "system" fn(*mut u32, *mut Option<IMFDXGIDeviceManager>) -> HRESULT;
type Kind = unsafe extern "system" fn(*mut Option<IMFMediaType>) -> HRESULT;
type Sample = unsafe extern "system" fn(*mut Option<IMFSample>) -> HRESULT;
type Buffer = unsafe extern "system" fn(u32, *mut Option<IMFMediaBuffer>) -> HRESULT;
type Attributes = unsafe extern "system" fn(*mut Option<IMFAttributes>, u32) -> HRESULT;
type Bytes = unsafe extern "system" fn(*mut c_void, *mut Option<IMFByteStream>) -> HRESULT;
type Reader =
    unsafe extern "system" fn(*mut c_void, *mut c_void, *mut Option<IMFSourceReader>) -> HRESULT;
type Transforms = unsafe extern "system" fn(
    GUID,
    MFT_ENUM_FLAG,
    *const MFT_REGISTER_TYPE_INFO,
    *const MFT_REGISTER_TYPE_INFO,
    *mut *mut Option<IMFActivate>,
    *mut u32,
) -> HRESULT;

/// Media Foundation, once it was started.
pub(crate) struct Media {
    manager: Manager,
    kind: Kind,
    sample: Sample,
    buffer: Buffer,
    attributes: Attributes,
    bytes: Bytes,
    reader: Reader,
    transforms: Transforms,
}

/// The one of this process.
pub(crate) fn media() -> std::result::Result<&'static Media, Refused> {
    static MEDIA: OnceLock<Result<Media>> = OnceLock::new();
    MEDIA
        .get_or_init(Media::start)
        .as_ref()
        .map_err(|error| Refused {
            what: "Media Foundation",
            code: error.code().0,
        })
}

/// An object that a call wrote, if it said that it did.
fn made<T>(code: HRESULT, object: Option<T>) -> Result<T> {
    code.ok()?;
    object.ok_or_else(Error::empty)
}

impl Media {
    fn start() -> Result<Self> {
        macro_rules! call {
            ($library:ident, $name:literal, $signature:ty) => {{
                // SAFETY: a library that stays, and a name that ends.
                let found = unsafe { GetProcAddress($library, s!($name)) }
                    .ok_or_else(Error::from_thread)?;
                // SAFETY: the signature above is that of the system's header
                // for this name.
                unsafe {
                    std::mem::transmute::<unsafe extern "system" fn() -> isize, $signature>(found)
                }
            }};
        }
        // SAFETY: a name that ends, looked for in one folder only the system
        // writes to.
        let platform =
            unsafe { LoadLibraryExW(w!("mfplat.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32) }?;
        // SAFETY: the same.
        let reading =
            unsafe { LoadLibraryExW(w!("mfreadwrite.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32) }?;
        let startup = call!(platform, "MFStartup", Startup);
        let media = Self {
            manager: call!(platform, "MFCreateDXGIDeviceManager", Manager),
            kind: call!(platform, "MFCreateMediaType", Kind),
            sample: call!(platform, "MFCreateSample", Sample),
            buffer: call!(platform, "MFCreateMemoryBuffer", Buffer),
            attributes: call!(platform, "MFCreateAttributes", Attributes),
            bytes: call!(platform, "MFCreateMFByteStreamOnStreamEx", Bytes),
            reader: call!(reading, "MFCreateSourceReaderFromByteStream", Reader),
            transforms: call!(platform, "MFTEnumEx", Transforms),
        };
        // SAFETY: objects may be used from every thread of this process from
        // now on, whichever made them. Nobody takes that back.
        unsafe { CoIncrementMTAUsage() }?;
        // SAFETY: two numbers.
        unsafe { startup(MF_VERSION, MFSTARTUP_NOSOCKET) }.ok()?;
        Ok(media)
    }

    /// What lends `card` to somebody who decodes or codes.
    pub(crate) fn manager(&self, card: &card::Card) -> Result<IMFDXGIDeviceManager> {
        let (mut token, mut manager) = (0, None);
        // SAFETY: places of ours for a number and an object that is then ours.
        let manager = made(
            unsafe { (self.manager)(&raw mut token, &raw mut manager) },
            manager,
        )?;
        // SAFETY: a live device, and the number that came with the manager.
        unsafe { manager.ResetDevice(&card.device, token) }?;
        Ok(manager)
    }

    /// An empty description.
    pub(crate) fn kind(&self) -> Result<IMFMediaType> {
        let mut kind = None;
        // SAFETY: a place of ours for an object that is then ours.
        made(unsafe { (self.kind)(&raw mut kind) }, kind)
    }

    /// One of pictures of this form.
    pub(crate) fn pictures(&self, form: &GUID) -> Result<IMFMediaType> {
        self.of(&MFMediaType_Video, form)
    }

    /// One of sound of this form.
    pub(crate) fn sound(&self, form: &GUID) -> Result<IMFMediaType> {
        self.of(&MFMediaType_Audio, form)
    }

    fn of(&self, what: &GUID, form: &GUID) -> Result<IMFMediaType> {
        let kind = self.kind()?;
        // SAFETY: names of the system's for a live object.
        unsafe {
            kind.SetGUID(&MF_MT_MAJOR_TYPE, what)?;
            kind.SetGUID(&MF_MT_SUBTYPE, form)?;
        }
        Ok(kind)
    }

    /// What reads a film out of `stream`, whose bytes are of the kind that
    /// `mime` says. `wishes` are names of the system's for what it is to do
    /// beside that.
    pub(crate) fn reader(
        &self,
        stream: &IStream,
        mime: &HSTRING,
        wishes: &[GUID],
    ) -> Result<IMFSourceReader> {
        let (mut about, mut bytes, mut reader) = (None, None, None);
        // SAFETY: live objects, and places of ours for three that are then
        // ours. Whoever needs one of them longer holds on to it itself.
        unsafe {
            let about = made((self.attributes)(&raw mut about, 4), about)?;
            for wish in wishes {
                about.SetUINT32(wish, 1)?;
            }
            let bytes = made((self.bytes)(stream.as_raw(), &raw mut bytes), bytes)?;
            // Without it the system would go by what the file looks like.
            bytes
                .cast::<IMFAttributes>()?
                .SetString(&MF_BYTESTREAM_CONTENT_TYPE, mime)?;
            made(
                (self.reader)(bytes.as_raw(), about.as_raw(), &raw mut reader),
                reader,
            )
        }
    }

    /// Something with `parts` one behind the other in it, from `ms` on.
    pub(crate) fn sample(&self, parts: &[&[u8]], ms: u32) -> Result<IMFSample> {
        let len = parts.iter().map(|part| part.len()).sum();
        self.filled(len, i64::from(ms) * STEPS, |mut to| {
            for part in parts {
                let (here, rest) = to.split_at_mut(part.len());
                here.copy_from_slice(part);
                to = rest;
            }
        })
    }

    /// Something with so many bytes that `fill` writes, from `at` on.
    pub(crate) fn filled(
        &self,
        len: usize,
        at: i64,
        fill: impl FnOnce(&mut [u8]),
    ) -> Result<IMFSample> {
        let len = u32::try_from(len).map_err(|_| Error::empty())?;
        let (mut sample, mut buffer) = (None, None);
        // SAFETY: places of ours for two objects that are then ours.
        let (sample, buffer) = unsafe {
            (
                made((self.sample)(&raw mut sample), sample)?,
                made((self.buffer)(len, &raw mut buffer), buffer)?,
            )
        };
        let mut to = std::ptr::null_mut();
        // SAFETY: the memory has room for `len` bytes, of which each is one
        // whatever lay there before, and nobody else has it until it is
        // unlocked.
        unsafe {
            buffer.Lock(&raw mut to, None, None)?;
            let there = !to.is_null();
            if there {
                fill(std::slice::from_raw_parts_mut(to, len as usize));
            }
            buffer.Unlock()?;
            if !there {
                return Err(Error::empty());
            }
            buffer.SetCurrentLength(len)?;
            sample.AddBuffer(&buffer)?;
            sample.SetSampleTime(at)?;
        }
        Ok(sample)
    }

    /// Something with room for so many bytes.
    pub(crate) fn room(&self, len: u32) -> Result<IMFSample> {
        let (mut sample, mut buffer) = (None, None);
        // SAFETY: places of ours for two objects that are then ours.
        unsafe {
            let sample = made((self.sample)(&raw mut sample), sample)?;
            let buffer = made((self.buffer)(len, &raw mut buffer), buffer)?;
            sample.AddBuffer(&buffer)?;
            Ok(sample)
        }
    }

    /// Who turns one of these into the other, the best first.
    pub(crate) fn transforms(
        &self,
        what: GUID,
        how: MFT_ENUM_FLAG,
        from: Option<GUID>,
        to: Option<GUID>,
    ) -> Result<Vec<IMFActivate>> {
        let major = if what == MFT_CATEGORY_AUDIO_ENCODER {
            MFMediaType_Audio
        } else {
            MFMediaType_Video
        };
        let info = |form: Option<GUID>| {
            form.map(|form| MFT_REGISTER_TYPE_INFO {
                guidMajorType: major,
                guidSubtype: form,
            })
        };
        let (from, to) = (info(from), info(to));
        let place = |info: &Option<MFT_REGISTER_TYPE_INFO>| {
            info.as_ref().map_or(std::ptr::null(), std::ptr::from_ref)
        };
        let (mut list, mut count) = (std::ptr::null_mut(), 0);
        // SAFETY: two descriptions or none, and places of ours for a list and
        // its length.
        unsafe {
            (self.transforms)(
                what,
                how,
                place(&from),
                place(&to),
                &raw mut list,
                &raw mut count,
            )
        }
        .ok()?;
        if list.is_null() {
            return Ok(Vec::new());
        }
        // SAFETY: as many entries as it said, each taken out once, and then
        // the memory they were in, which is ours to free.
        unsafe {
            let all = (0..count as usize).filter_map(|at| list.add(at).read());
            let all = all.collect();
            CoTaskMemFree(Some(list.cast_const().cast::<c_void>()));
            Ok(all)
        }
    }
}

/// How Media Foundation calls a codec.
pub(crate) const fn form(codec: Codec) -> GUID {
    use windows::Win32::Media::MediaFoundation::{
        MFVideoFormat_AV1, MFVideoFormat_H264, MFVideoFormat_HEVC,
    };
    match codec {
        Codec::Av1 => MFVideoFormat_AV1,
        Codec::H265 => MFVideoFormat_HEVC,
        Codec::H264 => MFVideoFormat_H264,
    }
}

/// Two numbers as Media Foundation keeps them in one.
pub(crate) const fn both(first: u32, second: u32) -> u64 {
    (first as u64) << 32 | second as u64
}

/// Takes them apart again.
pub(crate) const fn halves(both: u64) -> (u32, u32) {
    ((both >> 32) as u32, both as u32)
}
