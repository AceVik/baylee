//! Windows: Media Foundation.
//!
//! Since Windows 10 a service of the system has the cameras, and hands their
//! pictures to every program that may see them.
#![allow(unsafe_code)]

mod device;
mod media;
mod memory;
mod run;
mod taker;

use windows::Win32::{
    Foundation::{
        E_ACCESSDENIED, ERROR_BAD_COMMAND, ERROR_BUSY, ERROR_DEVICE_IN_USE,
        ERROR_DEVICE_NOT_CONNECTED, ERROR_DEVICE_REMOVED, ERROR_GEN_FAILURE,
        ERROR_NO_SYSTEM_RESOURCES, ERROR_SHARING_VIOLATION, WIN32_ERROR,
    },
    Media::MediaFoundation::{
        IMFActivate, IMFMediaType, MF_DEVSOURCE_ATTRIBUTE_FRIENDLY_NAME,
        MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK,
        MF_E_HW_MFT_FAILED_START_STREAMING, MF_E_VIDEO_RECORDING_DEVICE_INVALIDATED,
        MF_E_VIDEO_RECORDING_DEVICE_PREEMPTED, MF_MT_FRAME_RATE, MF_MT_FRAME_SIZE, MF_MT_SUBTYPE,
        MFVideoFormat_Base,
    },
};
use windows::core::{GUID, HRESULT};

pub(crate) use device::{Watch, permission};
pub(crate) use run::Source;

use crate::{Camera, Mode, Permission, Refused};
use media::{Media, Opened, text};

pub(crate) fn list() -> Vec<Camera> {
    // COM belongs to a thread, and the one that draws has another kind of it.
    std::thread::spawn(|| {
        let Ok(media) = Media::start() else {
            return vec![];
        };
        let devices = media.devices().unwrap_or_default();
        devices.into_iter().filter_map(camera).collect()
    })
    .join()
    .unwrap_or_default()
}

fn camera(device: IMFActivate) -> Option<Camera> {
    let id = id(&device)?;
    let name = text(&device, &MF_DEVSOURCE_ATTRIBUTE_FRIENDLY_NAME).unwrap_or_else(|| id.clone());
    let modes = match Opened::new(device) {
        Ok(opened) => {
            let mut modes: Vec<Mode> = natives(opened.types())
                .iter()
                .map(|native| native.mode)
                .collect();
            if modes.is_empty() {
                // One for faces in the dark, say, whose pictures nobody can
                // look at.
                return None;
            }
            crate::modes::sort(&mut modes);
            modes
        }
        // Said all the same, so that whoever opens it learns why not.
        Err(_) => vec![],
    };
    Some(Camera {
        facing: device::facing(&id),
        id,
        name,
        modes,
    })
}

/// Its name among all devices.
fn id(device: &IMFActivate) -> Option<String> {
    text(
        device,
        &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK,
    )
}

/// A mode in the system's own words.
struct Native {
    mode: Mode,
    /// Four letters, as Linux writes them.
    kind: [u8; 4],
    of: IMFMediaType,
}

const JPEG: [u8; 4] = *b"MJPG";

fn natives(types: impl IntoIterator<Item = IMFMediaType>) -> Vec<Native> {
    types.into_iter().filter_map(Native::new).collect()
}

impl Native {
    /// What we can read, if it is that.
    fn new(of: IMFMediaType) -> Option<Self> {
        // SAFETY: questions to a live object about words it may not have.
        let (sub, size, pace) = unsafe {
            (
                of.GetGUID(&MF_MT_SUBTYPE).ok()?,
                of.GetUINT64(&MF_MT_FRAME_SIZE).ok()?,
                of.GetUINT64(&MF_MT_FRAME_RATE).ok()?,
            )
        };
        let (kind, (wide, high), (pictures, seconds)) = (kind(sub)?, two(size), two(pace));
        if wide < 2 || high < 2 || pictures == 0 || seconds == 0 {
            return None;
        }
        Some(Self {
            mode: Mode {
                wide,
                high,
                pace: pictures as f32 / seconds as f32,
                packed: kind == JPEG,
            },
            kind,
            of,
        })
    }
}

/// Two numbers Media Foundation keeps in one.
const fn two(both: u64) -> (u32, u32) {
    ((both >> 32) as u32, both as u32)
}

fn kind(sub: GUID) -> Option<[u8; 4]> {
    let rest = GUID { data1: 0, ..sub };
    let letters = sub.data1.to_le_bytes();
    match &letters {
        _ if rest != MFVideoFormat_Base => None,
        b"NV12" | b"UYVY" | b"MJPG" => Some(letters),
        b"YUY2" => Some(*b"YUYV"),
        b"I420" | b"IYUV" => Some(*b"YU12"),
        _ => None,
    }
}

/// What an error of the system's means.
fn refused(what: &'static str, code: HRESULT) -> Refused {
    match meaning(what, code) {
        // Which error the privacy settings give differs from one Windows to
        // the next. What they say does not.
        Refused::Denied => Refused::Denied,
        _ if permission() == Permission::Denied => Refused::Denied,
        why => why,
    }
}

fn meaning(what: &'static str, code: HRESULT) -> Refused {
    let any = |of: &[WIN32_ERROR]| of.iter().any(|error| error.to_hresult() == code);
    if code == E_ACCESSDENIED {
        Refused::Denied
    } else if [
        MF_E_HW_MFT_FAILED_START_STREAMING,
        MF_E_VIDEO_RECORDING_DEVICE_PREEMPTED,
    ]
    .contains(&code)
        || any(&[
            ERROR_BUSY,
            ERROR_DEVICE_IN_USE,
            ERROR_SHARING_VIOLATION,
            ERROR_NO_SYSTEM_RESOURCES,
        ])
    {
        Refused::Busy
    } else if code == MF_E_VIDEO_RECORDING_DEVICE_INVALIDATED
        || any(&[
            ERROR_BAD_COMMAND,
            ERROR_DEVICE_NOT_CONNECTED,
            ERROR_DEVICE_REMOVED,
            ERROR_GEN_FAILURE,
        ])
    {
        Refused::Lost
    } else {
        Refused::failed(what, code.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Media::MediaFoundation::{
        MFVideoFormat_H264, MFVideoFormat_I420, MFVideoFormat_L8, MFVideoFormat_MJPG,
        MFVideoFormat_NV12, MFVideoFormat_RGB32, MFVideoFormat_UYVY, MFVideoFormat_YUY2,
    };

    #[test]
    fn only_what_we_can_read_has_a_name() {
        let all = [
            (MFVideoFormat_NV12, Some(*b"NV12")),
            (MFVideoFormat_YUY2, Some(*b"YUYV")),
            (MFVideoFormat_UYVY, Some(*b"UYVY")),
            (MFVideoFormat_I420, Some(*b"YU12")),
            (MFVideoFormat_MJPG, Some(JPEG)),
            (MFVideoFormat_H264, None),
            (MFVideoFormat_L8, None),
            (MFVideoFormat_RGB32, None),
            (GUID::zeroed(), None),
        ];
        for (sub, name) in all {
            assert_eq!(kind(sub), name, "{sub:?}");
        }
    }

    #[test]
    fn errors_say_what_happened() {
        let all = [
            (0x8007_0005_u32, Refused::Denied),
            (0xC00D_3704, Refused::Busy),
            (0xC00D_3EA3, Refused::Busy),
            (0x8007_00AA, Refused::Busy),
            (0x8007_0020, Refused::Busy),
            (0x8007_05AA, Refused::Busy),
            (0xC00D_3EA2, Refused::Lost),
            (0x8007_048F, Refused::Lost),
            (0x8007_001F, Refused::Lost),
            (0x8000_4005, Refused::failed("it", 0x8000_4005_u32 as i32)),
        ];
        for (code, why) in all {
            assert_eq!(meaning("it", HRESULT(code as i32)), why, "{code:x}");
        }
    }

    /// Only asks: a build machine may have no camera, and no Media Foundation.
    #[test]
    fn asking_for_cameras_switches_none_on() {
        for camera in list() {
            assert!(!camera.id.is_empty() && !camera.name.is_empty());
            assert!(camera.modes.iter().all(|mode| mode.pace > 0.));
        }
        let why = crate::open("no such camera", crate::Wish::default()).err();
        assert!(why.is_some(), "{why:?}");
    }
}
