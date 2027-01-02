//! A camera that runs: a capture session with one input and one output.

use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
        mpsc::{Receiver, RecvTimeoutError, Sender, channel},
    },
    time::{Duration, Instant},
};

use block2::RcBlock;
use dispatch2::{DispatchQueue, DispatchQueueAttr, DispatchRetained};
use objc2::{
    AnyThread, DefinedClass, define_class, msg_send,
    rc::{Retained, autoreleasepool},
    runtime::{AnyObject, Bool, NSObject, NSObjectProtocol, ProtocolObject},
};
use objc2_av_foundation::{
    AVCaptureConnection, AVCaptureDevice, AVCaptureDeviceInput,
    AVCaptureDeviceWasDisconnectedNotification, AVCaptureOutput, AVCaptureSession,
    AVCaptureSessionErrorKey, AVCaptureSessionRuntimeErrorNotification, AVCaptureVideoDataOutput,
    AVCaptureVideoDataOutputSampleBufferDelegate, AVError,
};
use objc2_core_media::{CMClock, CMSampleBuffer, CMTime};
use objc2_core_video::{
    kCVPixelBufferPixelFormatTypeKey, kCVPixelFormatType_420YpCbCr8BiPlanarFullRange,
    kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange,
};
use objc2_foundation::{NSDictionary, NSError, NSNotification, NSNumber, NSString};

use super::{Listener, Native, devices, natives, permission, pictures, surface::Surface};
use crate::{
    Mode, Permission, Picture, Refused, Turned, Wish,
    desk::Desk,
    modes::ranked,
    picture::{Memory, taken},
    shelf::Shelf,
    worker,
};

/// At the latest after so long the thread looks whether the camera still runs.
const GLANCE: Duration = Duration::from_secs(2);
/// After so many starts without a picture it is given up.
const TRIES: u32 = 3;

/// What the system's threads have to say to ours.
enum Word {
    Woken,
    Gone,
    Broke(Refused),
}

pub(crate) struct Source {
    session: Retained<AVCaptureSession>,
    device: Retained<AVCaptureDevice>,
    output: Retained<AVCaptureVideoDataOutput>,
    /// The output only knows where it is, so it has to stay there.
    _taker: Retained<Taker>,
    words: Receiver<Word>,
    say: Sender<Word>,
    wish: Wish,
    /// The place of the running mode among the device's.
    runs: Option<usize>,
    tries: u32,
    /// How many pictures had come when it was started.
    before: u64,
    _listeners: [Listener; 2],
}

/// What takes the pictures, on a queue of the system's.
struct Takes {
    shelf: Arc<Shelf>,
    /// The number of the last one.
    last: AtomicU64,
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and `Taker`
    // implements no `Drop`.
    #[unsafe(super = NSObject)]
    #[name = "BayleeCameraTaker"]
    #[ivars = Takes]
    struct Taker;

    // SAFETY: `NSObjectProtocol` has no safety requirements.
    unsafe impl NSObjectProtocol for Taker {}

    // SAFETY: both methods have the protocol's signatures. They are called
    // one after the other on one queue, and what they reach is for any thread.
    unsafe impl AVCaptureVideoDataOutputSampleBufferDelegate for Taker {
        #[unsafe(method(captureOutput:didOutputSampleBuffer:fromConnection:))]
        fn came(&self, _: &AVCaptureOutput, sample: &CMSampleBuffer, _: &AVCaptureConnection) {
            self.take(sample);
        }

        #[unsafe(method(captureOutput:didDropSampleBuffer:fromConnection:))]
        fn dropped(&self, _: &AVCaptureOutput, _: &CMSampleBuffer, _: &AVCaptureConnection) {
            self.ivars().shelf.skip(1);
        }
    }
);

impl Taker {
    fn new(shelf: Arc<Shelf>) -> Retained<Self> {
        let this = Self::alloc().set_ivars(Takes {
            shelf,
            last: AtomicU64::new(0),
        });
        // SAFETY: NSObject's `init` has this signature.
        unsafe { msg_send![super(this), init] }
    }

    fn take(&self, sample: &CMSampleBuffer) {
        let Takes { shelf, last } = self.ivars();
        // SAFETY: questions to a live sample. The buffer is then held by us.
        let (pixels, then) = unsafe { (sample.image_buffer(), sample.presentation_time_stamp()) };
        let Some((surface, size, colours)) = pixels.and_then(Surface::new) else {
            shelf.spoilt();
            return;
        };
        let picture = Picture {
            wide: size.0,
            high: size.1,
            at: when(then),
            // A Mac's cameras stand as they are.
            turned: Turned::No,
            colours,
            memory: Memory::Apple(surface),
        };
        shelf.put(last.fetch_add(1, Ordering::Relaxed) + 1, picture);
    }
}

/// A time of the system's clock as one of ours.
fn when(then: CMTime) -> Instant {
    // SAFETY: the clock all cameras are timed by, and numbers.
    let ago = unsafe { CMClock::host_time_clock().time().seconds() - then.seconds() };
    let now = Instant::now();
    // A time that is none is no number, and becomes 0.
    taken(now, (ago * 1e6) as i64)
}

/// Asks the person, if nobody did, and waits for the answer.
fn ask() -> Result<(), Refused> {
    if permission() == Permission::Unasked {
        let (tell, told) = channel();
        let answer = RcBlock::new(move |_: Bool| {
            let _ = tell.send(());
        });
        // SAFETY: the system copies the block, which owns all it needs, and
        // calls it once on a thread of its own.
        unsafe {
            AVCaptureDevice::requestAccessForMediaType_completionHandler(pictures(), &answer);
        }
        // Only the system holds the other end now, and lets it go in any case.
        drop(answer);
        let _ = told.recv();
    }
    if permission() == Permission::Given {
        Ok(())
    } else {
        Err(Refused::Denied)
    }
}

/// What an error of the framework's means.
fn refused(what: &'static str, error: &NSError) -> Refused {
    match AVError(error.code()) {
        AVError::ApplicationIsNotAuthorizedToUseDevice | AVError::ApplicationIsNotAuthorized => {
            Refused::Denied
        }
        AVError::DeviceInUseByAnotherApplication
        | AVError::DeviceAlreadyUsedByAnotherSession
        | AVError::DeviceLockedForConfigurationByAnotherProcess => Refused::Busy,
        AVError::DeviceWasDisconnected | AVError::DeviceNotConnected => Refused::Lost,
        AVError(code) => Refused::failed(what, i32::try_from(code).unwrap_or(0)),
    }
}

impl worker::Source for Source {
    fn open(id: &str, wish: Wish, desk: &mut Desk) -> Result<Self, Refused> {
        autoreleasepool(|_| {
            ask()?;
            // SAFETY: questions to live objects.
            let device = devices()
                .into_iter()
                .find(|device| unsafe { device.uniqueID() }.to_string() == id)
                .ok_or(Refused::Missing)?;
            // SAFETY: as above.
            if unsafe { device.isInUseByAnotherApplication() } {
                return Err(Refused::Busy);
            }
            let mut source = Self::new(device, wish, desk)?;
            source.start(desk)?;
            Ok(source)
        })
    }

    fn waker(&self) -> Box<dyn Fn() + Send + Sync> {
        let say = self.say.clone();
        Box::new(move || {
            let _ = say.send(Word::Woken);
        })
    }

    fn next(&mut self, desk: &mut Desk) -> Result<(), Refused> {
        // The pictures go to the shelf without this thread.
        let broke = match self.words.recv_timeout(GLANCE) {
            Ok(Word::Woken) => false,
            Ok(Word::Gone) => return Err(Refused::Lost),
            Ok(Word::Broke(why @ (Refused::Denied | Refused::Lost | Refused::Busy))) => {
                return Err(why);
            }
            Ok(Word::Broke(_)) => true,
            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => {
                // SAFETY: questions to a live object. A session the system
                // interrupted goes on by itself.
                unsafe { !self.session.isRunning() && !self.session.isInterrupted() }
            }
        };
        if !broke {
            return Ok(());
        }
        if desk.shelf.count().came > self.before {
            self.tries = 0;
        }
        self.tries += 1;
        if self.tries > TRIES {
            return Err(Refused::Lost);
        }
        autoreleasepool(|_| self.start(desk))
    }

    fn change(&mut self, wish: Wish, desk: &mut Desk) -> Result<(), Refused> {
        self.wish = wish;
        autoreleasepool(|_| self.start(desk))
    }
}

impl Source {
    /// Puts it together. The camera stays off.
    fn new(device: Retained<AVCaptureDevice>, wish: Wish, desk: &Desk) -> Result<Self, Refused> {
        let (say, words) = channel();
        // SAFETY: both new and ours. The output calls the taker on a queue of
        // one thing at a time, and `drop` ends that.
        let (session, output, taker) = unsafe {
            let session = AVCaptureSession::new();
            let output = AVCaptureVideoDataOutput::new();
            output.setAlwaysDiscardsLateVideoFrames(true);
            let taker = Taker::new(desk.shelf.clone());
            let queue: DispatchRetained<DispatchQueue> =
                DispatchQueue::new("camera pictures", DispatchQueueAttr::SERIAL);
            output.setSampleBufferDelegate_queue(
                Some(ProtocolObject::from_ref(&*taker)),
                Some(&queue),
            );
            (session, output, taker)
        };
        let (gone, broke) = (say.clone(), say.clone());
        // SAFETY: names the framework defines and never changes.
        let (leaves, breaks) = unsafe {
            (
                AVCaptureDeviceWasDisconnectedNotification,
                AVCaptureSessionRuntimeErrorNotification,
            )
        };
        let listeners = [
            Listener::new(leaves, Some(&device), move |_| {
                let _ = gone.send(Word::Gone);
            }),
            Listener::new(breaks, Some(&session), move |note| {
                let _ = broke.send(Word::Broke(reason(note)));
            }),
        ];
        // Before the session has the camera, so that a failure leaves nothing.
        // SAFETY: a live device. This opens it, and the person allowed that.
        let input = unsafe { AVCaptureDeviceInput::deviceInputWithDevice_error(&device) }
            .map_err(|error| refused("the camera", &error))?;
        // SAFETY: both are new and belong to no other session, and it takes
        // only what it said it can.
        let fits = unsafe {
            session.beginConfiguration();
            let fits = session.canAddInput(&input) && session.canAddOutput(&output);
            if fits {
                session.addInput(&input);
                session.addOutput(&output);
            }
            session.commitConfiguration();
            fits
        };
        if !fits {
            return Err(Refused::failed("a session with it", 0));
        }
        Ok(Self {
            session,
            device,
            output,
            _taker: taker,
            words,
            say,
            wish,
            runs: None,
            tries: 0,
            before: 0,
            _listeners: listeners,
        })
    }

    /// Lets it run in the best mode, whether it runs already or not.
    fn start(&mut self, desk: &mut Desk) -> Result<(), Refused> {
        let natives = natives(&self.device);
        let modes: Vec<Mode> = natives.iter().map(|native| native.mode).collect();
        let at = *ranked(&modes, self.wish)
            .first()
            .ok_or(Refused::failed("a picture we can read", 0))?;
        // SAFETY: a question to a live object.
        let running = unsafe { self.session.isRunning() };
        desk.runs(modes[at], self.wish);
        if running && self.runs == Some(at) {
            return Ok(());
        }
        self.before = desk.shelf.count().came;
        // SAFETY: a live device, unlocked below. The session takes back a mode
        // that is not locked while it starts.
        unsafe { self.device.lockForConfiguration() }
            .map_err(|error| refused("its settings", &error))?;
        self.set(&natives[at]);
        // SAFETY: the session is put together, and the lock is ours.
        unsafe {
            if !running {
                self.session.startRunning();
            }
            self.device.unlockForConfiguration();
        }
        self.runs = Some(at);
        // SAFETY: a question to a live object.
        if unsafe { self.session.isRunning() } {
            return Ok(());
        }
        // It said why, or will in a moment.
        match self.words.recv_timeout(GLANCE) {
            Ok(Word::Gone) => Err(Refused::Lost),
            Ok(Word::Broke(why)) => Err(why),
            _ => Err(Refused::failed("pictures", 0)),
        }
    }

    fn set(&self, native: &Native) {
        // SAFETY: the format and the times are the device's own, or between
        // its own, and the device is locked. Full numbers only where the
        // camera has them, so that nothing is reckoned twice.
        unsafe {
            self.session.beginConfiguration();
            self.device.setActiveFormat(&native.format);
            let pace = native.mode.pace;
            let most = native.range.maxFrameRate() as f32;
            let time = if pace >= most {
                native.range.minFrameDuration()
            } else {
                CMTime::new(1, pace.round() as i32)
            };
            // Both the same: dim light must not slow it.
            self.device.setActiveVideoMinFrameDuration(time);
            self.device.setActiveVideoMaxFrameDuration(time);
            let kind = native.format.formatDescription().media_sub_type();
            let kind = if kind == kCVPixelFormatType_420YpCbCr8BiPlanarFullRange {
                kind
            } else {
                kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange
            };
            let kind = NSNumber::new_u32(kind);
            let key: &NSString = kCVPixelBufferPixelFormatTypeKey.as_ref();
            let settings = NSDictionary::<NSString, AnyObject>::from_slices(&[key], &[&kind]);
            self.output.setVideoSettings(Some(&settings));
            self.session.commitConfiguration();
        }
    }
}

/// What a broken session says.
fn reason(note: &NSNotification) -> Refused {
    let error = note.userInfo().and_then(|about| {
        // SAFETY: a name the framework defines and never changes.
        let key = unsafe { AVCaptureSessionErrorKey };
        about.objectForKey(key)?.downcast::<NSError>().ok()
    });
    error.map_or(Refused::failed("pictures", 0), |error| {
        refused("pictures", &error)
    })
}

impl Drop for Source {
    fn drop(&mut self) {
        autoreleasepool(|_| {
            // SAFETY: live objects. No picture comes after the first line, and
            // the light goes off with the second, which waits for it.
            unsafe {
                self.output.setSampleBufferDelegate_queue(None, None);
                self.session.stopRunning();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{apple::surface::tests::buffer, shelf::Shelf};
    use objc2_core_foundation::CFRetained;
    use objc2_core_media::{
        CMSampleTimingInfo, CMVideoFormatDescriptionCreateForImageBuffer, kCMTimeInvalid,
    };
    use std::ptr::NonNull;

    /// What a camera's output would hand out, taken so long ago.
    fn sample(size: (usize, usize), kind: u32, ago: f64) -> CFRetained<CMSampleBuffer> {
        let pixels = buffer(size, kind);
        let (mut about, mut sample) = (std::ptr::null(), std::ptr::null_mut());
        // SAFETY: places of ours for what is made, which is then ours, and
        // everything they are made of is alive.
        unsafe {
            let now = CMClock::host_time_clock().time();
            let timing = CMSampleTimingInfo {
                duration: kCMTimeInvalid,
                presentationTimeStamp: CMTime::with_seconds(now.seconds() - ago, 1_000_000_000),
                decodeTimeStamp: kCMTimeInvalid,
            };
            let place = NonNull::from(&mut about);
            let code = CMVideoFormatDescriptionCreateForImageBuffer(None, &pixels, place);
            assert_eq!(code, 0);
            let about = CFRetained::from_raw(NonNull::new(about.cast_mut()).unwrap());
            let code = CMSampleBuffer::create_ready_with_image_buffer(
                None,
                &pixels,
                &about,
                NonNull::from(&timing),
                NonNull::from(&mut sample),
            );
            assert_eq!(code, 0);
            CFRetained::from_raw(NonNull::new(sample).unwrap())
        }
    }

    #[test]
    fn a_sample_becomes_the_newest_picture_with_its_time() {
        let shelf = Shelf::new();
        let taker = Taker::new(shelf.clone());
        let nv12 = kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange;
        taker.take(&sample((640, 480), nv12, 0.5));
        taker.take(&sample((320, 240), nv12, 0.02));
        let picture = shelf.take().unwrap();
        assert_eq!((picture.wide, picture.high), (320, 240));
        assert_eq!(picture.bright().lines(320, 240).unwrap().count(), 240);
        let ago = picture.at.elapsed().as_secs_f32();
        assert!((0.019..0.4).contains(&ago), "{ago}");
        assert!(shelf.take().is_none());
        taker.take(&sample((320, 240), u32::from_be_bytes(*b"BGRA"), 0.));
        let count = shelf.count();
        assert_eq!((count.came, count.skipped, count.spoilt), (3, 1, 1));
    }

    #[test]
    fn a_time_that_is_none_is_now() {
        let begun = Instant::now();
        // SAFETY: a number the framework defines.
        let at = when(unsafe { kCMTimeInvalid });
        assert!(at >= begun);
    }

    #[test]
    fn the_frameworks_errors_say_what_happened() {
        let all = [
            (-11852, Refused::Denied),
            (-11815, Refused::Busy),
            (-11804, Refused::Busy),
            (-11808, Refused::Lost),
            (-11814, Refused::Lost),
            (-11800, Refused::failed("it", -11800)),
        ];
        for (code, why) in all {
            let domain = NSString::from_str("AVFoundationErrorDomain");
            // SAFETY: a name and a number, and nothing else said.
            let error = unsafe { NSError::errorWithDomain_code_userInfo(&domain, code, None) };
            assert_eq!(refused("it", &error), why);
        }
    }

    #[test]
    fn a_camera_that_is_not_there_is_missing_or_not_allowed() {
        // Nobody is asked here: on a machine that was not, there is no test.
        if permission() == Permission::Unasked {
            return;
        }
        let why = crate::open("no such camera", Wish::default()).err();
        assert!(matches!(why, Some(Refused::Missing | Refused::Denied)));
    }
}
