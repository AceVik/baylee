//! macOS: `AVFoundation`. It decodes what a camera sends by itself and hands
//! out NV12 in memory the encoder can read too, so nothing is copied here.

#![allow(unsafe_code)]

mod run;
mod surface;

use std::{
    ptr::NonNull,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use block2::RcBlock;
use objc2::{
    rc::{Retained, autoreleasepool},
    runtime::{NSObjectProtocol, ProtocolObject},
};
use objc2_av_foundation::{
    AVAuthorizationStatus, AVCaptureDevice, AVCaptureDeviceFormat, AVCaptureDevicePosition,
    AVCaptureDeviceWasConnectedNotification, AVCaptureDeviceWasDisconnectedNotification,
    AVFrameRateRange, AVMediaType, AVMediaTypeVideo,
};
use objc2_core_media::CMVideoFormatDescriptionGetDimensions;
use objc2_foundation::{NSNotification, NSNotificationCenter, NSNotificationName};

pub(crate) use run::Source;
pub(crate) use surface::Surface;

use crate::{Camera, Facing, Mode, Permission};

/// "Pictures", as every question here is about.
fn pictures() -> &'static AVMediaType {
    // SAFETY: a name the framework defines and never changes.
    unsafe { AVMediaTypeVideo }.expect("AVFoundation has a word for pictures")
}

/// Every camera there is. The newer way to ask wants the kinds of cameras by
/// names that differ from one macOS to the next; this one is the same on all
/// we run on.
fn devices() -> Vec<Retained<AVCaptureDevice>> {
    // SAFETY: a question that changes nothing.
    #[allow(deprecated)]
    unsafe { AVCaptureDevice::devicesWithMediaType(pictures()) }.to_vec()
}

pub(crate) fn list() -> Vec<Camera> {
    autoreleasepool(|_| devices().iter().map(|device| camera(device)).collect())
}

fn camera(device: &AVCaptureDevice) -> Camera {
    // SAFETY: questions to a live object, which open nothing.
    let (id, name, position) = unsafe {
        (
            device.uniqueID().to_string(),
            device.localizedName().to_string(),
            device.position(),
        )
    };
    let mut modes: Vec<Mode> = natives(device).iter().map(|native| native.mode).collect();
    crate::modes::sort(&mut modes);
    Camera {
        id,
        name,
        facing: match position {
            AVCaptureDevicePosition::Front => Facing::Front,
            AVCaptureDevicePosition::Back => Facing::Back,
            _ => Facing::Unknown,
        },
        modes,
    }
}

/// A mode in the framework's own words.
struct Native {
    mode: Mode,
    format: Retained<AVCaptureDeviceFormat>,
    range: Retained<AVFrameRateRange>,
}

/// What `mode.pace` is offered as where a camera can do anything between: the
/// usual ones and the fastest.
const USUAL: [f64; 3] = [15., 30., 60.];

fn natives(device: &AVCaptureDevice) -> Vec<Native> {
    let mut natives = vec![];
    // SAFETY: questions to live objects.
    let formats = unsafe { device.formats() };
    for format in formats {
        // SAFETY: as above. A camera's format describes pictures, so its
        // size may be asked for.
        let (size, kind, ranges) = unsafe {
            let about = format.formatDescription();
            (
                CMVideoFormatDescriptionGetDimensions(&about),
                about.media_sub_type(),
                format.videoSupportedFrameRateRanges(),
            )
        };
        let (Ok(wide @ 2..), Ok(high @ 2..)) =
            (u32::try_from(size.width), u32::try_from(size.height))
        else {
            continue;
        };
        for range in ranges {
            // SAFETY: as above.
            let (least, most) = unsafe { (range.minFrameRate(), range.maxFrameRate()) };
            for pace in paces(least, most) {
                natives.push(Native {
                    mode: Mode {
                        wide,
                        high,
                        pace: pace as f32,
                        packed: [*b"dmb1", *b"jpeg", *b"mjpg"].contains(&kind.to_be_bytes()),
                    },
                    format: format.clone(),
                    range: range.clone(),
                });
            }
        }
    }
    natives
}

fn paces(least: f64, most: f64) -> Vec<f64> {
    let between = |pace: &f64| *pace >= least && *pace < most - 0.5;
    let mut paces: Vec<_> = USUAL.into_iter().filter(between).collect();
    paces.push(most);
    paces
}

pub(crate) fn permission() -> Permission {
    // SAFETY: a question about one of the two kinds it may be asked about.
    let status = unsafe { AVCaptureDevice::authorizationStatusForMediaType(pictures()) };
    match status {
        AVAuthorizationStatus::Authorized => Permission::Given,
        AVAuthorizationStatus::NotDetermined => Permission::Unasked,
        _ => Permission::Denied,
    }
}

/// Somebody who is called with every notification of one kind, until dropped.
struct Listener(Retained<ProtocolObject<dyn NSObjectProtocol>>);

// SAFETY: a token that is only given back, which any thread may do: the
// notification centre is one of the system's objects for all threads.
unsafe impl Send for Listener {}

impl Listener {
    fn new(
        to: &NSNotificationName,
        from: Option<&objc2::runtime::AnyObject>,
        does: impl Fn(&NSNotification) + Send + Sync + 'static,
    ) -> Self {
        let block = RcBlock::new(move |note: NonNull<NSNotification>| {
            // SAFETY: alive during the call.
            does(unsafe { note.as_ref() });
        });
        // SAFETY: the centre keeps a copy of the block, which owns all it
        // needs and may be called on any thread.
        let token = unsafe {
            NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(
                Some(to),
                from,
                None,
                &block,
            )
        };
        Self(token)
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        // SAFETY: the token the centre gave out.
        unsafe { NSNotificationCenter::defaultCenter().removeObserver(self.0.as_ref()) };
    }
}

pub(crate) struct Watch {
    changed: Arc<AtomicBool>,
    _listeners: [Listener; 2],
}

impl Watch {
    pub(crate) fn new() -> Self {
        let changed = Arc::<AtomicBool>::default();
        // SAFETY: names the framework defines and never changes.
        let names = unsafe {
            [
                AVCaptureDeviceWasConnectedNotification,
                AVCaptureDeviceWasDisconnectedNotification,
            ]
        };
        let listeners = names.map(|name| {
            let changed = changed.clone();
            Listener::new(name, None, move |_| changed.store(true, Ordering::Relaxed))
        });
        // The framework looks for cameras only once it was asked for them.
        autoreleasepool(|_| drop(devices()));
        Self {
            changed,
            _listeners: listeners,
        }
    }

    pub(crate) fn changed(&mut self) -> bool {
        self.changed.swap(false, Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_camera_that_can_do_any_pace_offers_the_usual_ones() {
        assert_eq!(paces(1., 30.), [15., 30.]);
        assert_eq!(paces(15., 60.), [15., 30., 60.]);
        // Two words for the same pace are one.
        assert_eq!(paces(1., 30.000_03), [15., 30.000_03]);
        assert_eq!(paces(24., 24.), [24.]);
    }

    /// Only asks, which opens nothing: a build machine may have no camera.
    #[test]
    fn asking_for_cameras_and_the_permission_opens_none() {
        let before = permission();
        for camera in list() {
            assert!(!camera.id.is_empty() && !camera.name.is_empty());
            assert!(camera.modes.iter().all(|mode| mode.pace > 0.));
        }
        assert_eq!(permission(), before);
    }

    #[test]
    fn a_camera_that_comes_is_told_once() {
        let mut watch = Watch::new();
        watch.changed();
        // SAFETY: a name of the framework's, sent as the framework does. No
        // camera is opened, and nobody else here listens.
        unsafe {
            NSNotificationCenter::defaultCenter()
                .postNotificationName_object(AVCaptureDeviceWasConnectedNotification, None);
        }
        assert!(watch.changed());
        assert!(!watch.changed());
    }
}
