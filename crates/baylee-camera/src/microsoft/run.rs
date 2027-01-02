//! A camera that runs: a source reader that is asked for one picture after
//! the other and answers on threads of the system's.

use std::{
    convert::Infallible,
    sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel},
    time::{Duration, Instant},
};

use windows::{
    Win32::Media::{
        DirectShow::{CameraControl_Flags_Manual, IAMCameraControl},
        KernelStreaming::KSPROPERTY_CAMERACONTROL_AUTO_EXPOSURE_PRIORITY,
        MediaFoundation::{
            IMFActivate, IMFSample, IMFSourceReader, MF_MT_DEFAULT_STRIDE,
            MF_MT_VIDEO_NOMINAL_RANGE, MF_MT_VIDEO_ROTATION, MF_MT_YUV_MATRIX,
            MF_SOURCE_READER_ALL_STREAMS, MF_SOURCE_READER_FIRST_VIDEO_STREAM,
            MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED, MF_SOURCE_READERF_ENDOFSTREAM,
            MF_SOURCE_READERF_ERROR, MFNominalRange_0_255,
            MFSampleExtension_DeviceReferenceSystemTime, MFVideoTransferMatrix_BT709,
            MFVideoTransferMatrix_BT2020_10, MFVideoTransferMatrix_BT2020_12,
        },
    },
    core::{HRESULT, Interface, Result},
};

use super::{
    JPEG, Native, id,
    media::{Media, Opened},
    memory::Locked,
    natives, refused,
    taker::{Handed, Word, taker},
};
use crate::{
    Colours, Matrix, Mode, Refused, Turned, Wish,
    desk::{About, Desk, Raw},
    modes::ranked,
    picture::taken,
    pixels::Layout,
    worker,
};

/// At the latest after so long the thread looks up from its wait.
const GLANCE: Duration = Duration::from_millis(500);
/// A camera that says nothing for so long is started again.
const SILENT: Duration = Duration::from_secs(4);
/// And after so many times without a picture it is given up.
const TRIES: usize = 3;
/// How long the system may take to let go of what it was asked for.
const LETS_GO: Duration = Duration::from_secs(1);
/// The stream every question to the reader is about.
const PICTURES: u32 = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;

pub(crate) struct Source {
    // In this order: what came of the system goes before the system, and a
    // word may still have a picture with it.
    run: Option<Run>,
    words: Receiver<Word>,
    media: Media,
    id: String,
    say: Sender<Word>,
    wish: Wish,
    /// Counts the starts, so that an old one's words are known.
    starts: u32,
    heard: Instant,
    tries: usize,
}

/// A reader and its camera.
struct Run {
    reader: Option<IMFSourceReader>,
    opened: Opened,
    /// What keeps the pace in the dark, if the camera has it, and what it was.
    slow: Option<(IAMCameraControl, i32, i32)>,
    here: Receiver<Infallible>,
    start: u32,
    natives: Vec<Native>,
    /// Which of them runs.
    at: usize,
    shape: Shape,
}

/// How the system lays a picture down.
#[derive(Clone, Copy)]
struct Shape {
    kind: [u8; 4],
    size: (u32, u32),
    /// Bytes from one line to the next, where the memory does not say it.
    stride: usize,
    turned: Turned,
    colours: Colours,
}

impl worker::Source for Source {
    fn open(id: &str, wish: Wish, desk: &mut Desk) -> std::result::Result<Self, Refused> {
        let media = Media::start()?;
        let (say, words) = channel();
        let mut source = Self {
            run: None,
            words,
            media,
            id: id.to_owned(),
            say,
            wish,
            starts: 0,
            heard: Instant::now(),
            tries: 0,
        };
        source.start(desk)?;
        Ok(source)
    }

    fn waker(&self) -> Box<dyn Fn() + Send + Sync> {
        let say = self.say.clone();
        Box::new(move || {
            let _ = say.send(Word::Woken);
        })
    }

    fn next(&mut self, desk: &mut Desk) -> std::result::Result<(), Refused> {
        match self.words.recv_timeout(GLANCE) {
            Ok(Word::Came(start, code, flags, sample)) if start == self.starts => {
                self.came(code, flags, sample, desk)
            }
            Ok(_) => Ok(()),
            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => {
                if self.heard.elapsed() > SILENT {
                    self.again(Refused::Lost, desk)
                } else {
                    Ok(())
                }
            }
        }
    }

    fn change(&mut self, wish: Wish, desk: &mut Desk) -> std::result::Result<(), Refused> {
        self.wish = wish;
        self.tries = 0;
        if let Some(run) = &mut self.run
            && let Some(at) = ranked(&run.modes(), wish).first().copied()
            && (at == run.at || run.swap(at, &self.words))
        {
            self.heard = Instant::now();
            desk.runs(run.natives[run.at].mode, wish);
            return Ok(());
        }
        self.start(desk)
    }
}

impl Source {
    /// Starts it in the best mode that works, whatever ran before.
    fn start(&mut self, desk: &mut Desk) -> std::result::Result<(), Refused> {
        // Goes first, as a camera need not run twice.
        self.run = None;
        self.starts += 1;
        let devices = self.media.devices();
        let device = devices
            .map_err(|error| refused("the cameras", error.code()))?
            .into_iter()
            .find(|device| id(device).as_deref() == Some(&self.id))
            // One that ran before is gone.
            .ok_or(if self.starts == 1 {
                Refused::Missing
            } else {
                Refused::Lost
            })?;
        let run = Run::start(
            &self.media,
            device,
            self.wish,
            // What the cable could not carry, or the camera not do, shows only
            // when no picture comes.
            self.tries,
            (self.starts, &self.say),
        )?;
        self.heard = Instant::now();
        desk.runs(run.natives[run.at].mode, self.wish);
        self.run = Some(run);
        Ok(())
    }

    /// Starts it once more, or gives up for this reason.
    fn again(&mut self, why: Refused, desk: &mut Desk) -> std::result::Result<(), Refused> {
        self.tries += 1;
        if self.tries > TRIES {
            return Err(why);
        }
        self.start(desk)
    }

    fn came(
        &mut self,
        code: HRESULT,
        flags: u32,
        sample: Option<Handed>,
        desk: &mut Desk,
    ) -> std::result::Result<(), Refused> {
        let is = |flag: i32| flags & flag as u32 != 0;
        if code.is_err() || is(MF_SOURCE_READERF_ERROR.0) {
            return match refused("pictures", code) {
                why @ (Refused::Denied | Refused::Lost) => Err(why),
                // Too much for the cable sounds the same as in use.
                why => self.again(why, desk),
            };
        }
        if is(MF_SOURCE_READERF_ENDOFSTREAM.0) {
            return Err(Refused::Lost);
        }
        let Some(run) = &mut self.run else {
            return Ok(());
        };
        if is(MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED.0) {
            run.look();
        }
        // Before the work, so that the camera never waits for us.
        let asked = run.ask();
        if let Some(Handed(sample)) = sample {
            (self.heard, self.tries) = (Instant::now(), 0);
            run.picture(&sample, self.media.now(), desk);
        }
        asked.map_err(|error| refused("the next picture", error.code()))
    }
}

impl Run {
    fn start(
        media: &Media,
        device: IMFActivate,
        wish: Wish,
        worse: usize,
        (start, say): (u32, &Sender<Word>),
    ) -> std::result::Result<Self, Refused> {
        let failed = |what| move |error: windows::core::Error| refused(what, error.code());
        let opened = Opened::new(device).map_err(failed("the camera"))?;
        let (taker, here) = taker(start, say);
        let reader = media
            .reader(&opened.source, &taker)
            .map_err(failed("its pictures"))?;
        // Only the reader has it now, or `drop` would wait for us.
        drop(taker);
        let types = (0..).map_while(|at| {
            // SAFETY: a question to a live object, which says when the numbers
            // end.
            unsafe { reader.GetNativeMediaType(PICTURES, at) }.ok()
        });
        let natives = natives(types);
        let mut run = Self {
            slow: fast(&opened),
            reader: Some(reader),
            opened,
            here,
            start,
            natives,
            at: 0,
            shape: Shape {
                kind: JPEG,
                size: (0, 0),
                stride: 0,
                turned: Turned::No,
                colours: colours(0, 0),
            },
        };
        // SAFETY: a live object and streams it has.
        unsafe {
            let reader = run.reader();
            let _ = reader.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false);
            reader.SetStreamSelection(PICTURES, true)
        }
        .map_err(failed("its pictures"))?;
        let ranked = ranked(&run.modes(), wish);
        let mut why = Refused::failed("a picture we can read", 0);
        for at in ranked
            .iter()
            .copied()
            .skip(worse.min(ranked.len().saturating_sub(1)))
        {
            match run.set(at).and_then(|()| run.ask()) {
                Ok(()) => return Ok(run),
                Err(error) => why = refused("this size", error.code()),
            }
        }
        Err(why)
    }

    fn reader(&self) -> &IMFSourceReader {
        self.reader.as_ref().expect("only taken by `drop`")
    }

    fn modes(&self) -> Vec<Mode> {
        self.natives.iter().map(|native| native.mode).collect()
    }

    /// Takes this mode, while no picture is asked for.
    fn set(&mut self, at: usize) -> Result<()> {
        // SAFETY: a live object and one of the kinds it offered itself.
        unsafe {
            self.reader()
                .SetCurrentMediaType(PICTURES, None, &self.natives[at].of)
        }?;
        self.at = at;
        self.look();
        Ok(())
    }

    /// Changes the mode without closing the camera, if it can do that.
    fn swap(&mut self, at: usize, words: &Receiver<Word>) -> bool {
        // SAFETY: a live object. It answers with `OnFlush`.
        if unsafe { self.reader().Flush(PICTURES) }.is_err() {
            return false;
        }
        let end = Instant::now() + LETS_GO;
        loop {
            // A wake is for the worker's note, which it reads after this.
            match words.recv_timeout(end.saturating_duration_since(Instant::now())) {
                Ok(Word::Flushed(start)) if start == self.start => break,
                // What was under way has the old size.
                Ok(_) => {}
                Err(_) => return false,
            }
        }
        self.set(at).and_then(|()| self.ask()).is_ok()
    }

    /// Learns how the pictures are laid down from now on.
    fn look(&mut self) {
        // SAFETY: a question to a live object.
        let now = unsafe { self.reader().GetCurrentMediaType(PICTURES) };
        if let Some(native) = now.ok().and_then(Native::new) {
            self.shape = Shape::new(&native);
        }
    }

    /// Asks for the next picture, which comes as a word.
    fn ask(&self) -> Result<()> {
        // SAFETY: a live object. It writes nothing here, as it answers by the
        // callback.
        unsafe {
            self.reader()
                .ReadSample(PICTURES, 0, None, None, None, None)
        }
    }

    fn picture(&self, sample: &IMFSample, now: i64, desk: &mut Desk) {
        let about = About {
            size: self.shape.size,
            at: when(sample, now),
            turned: self.shape.turned,
            colours: self.shape.colours,
        };
        let packed = self.shape.kind == JPEG;
        let locked = Locked::new(sample, packed, self.shape.stride);
        let raw = locked.as_ref().ok().and_then(|locked| {
            let (bytes, stride) = (locked.bytes(), locked.stride);
            if packed {
                Some(Raw::Jpeg(bytes))
            } else {
                Layout::of(self.shape.kind, bytes, stride, self.shape.size.1 as usize)
                    .map(Raw::Plain)
            }
        });
        match raw {
            Some(raw) => desk.take(&raw, about),
            None => desk.shelf.spoilt(),
        }
    }
}

impl Drop for Run {
    fn drop(&mut self) {
        // Another program finds the camera as it was.
        if let Some((control, was, flags)) = &self.slow {
            // SAFETY: a live object and the numbers it gave.
            let _ = unsafe { control.Set(SLOW_IN_THE_DARK, *was, *flags) };
        }
        self.slow = None;
        // The light first. Then the reader, which lets go of the callback when
        // its last thread is done: only then Media Foundation may end.
        self.opened.close();
        self.reader = None;
        let _ = self.here.recv_timeout(LETS_GO);
    }
}

const SLOW_IN_THE_DARK: i32 = KSPROPERTY_CAMERACONTROL_AUTO_EXPOSURE_PRIORITY.0;

/// Has the camera keep its pace in dim light. Gives what undoes it.
fn fast(opened: &Opened) -> Option<(IAMCameraControl, i32, i32)> {
    let control: IAMCameraControl = opened.source.cast().ok()?;
    let (mut was, mut flags) = (0, 0);
    // SAFETY: a live object, and places of ours for two numbers.
    unsafe {
        control
            .Get(SLOW_IN_THE_DARK, &raw mut was, &raw mut flags)
            .ok()?;
        if was == 0 {
            return None;
        }
        control
            .Set(SLOW_IN_THE_DARK, 0, CameraControl_Flags_Manual.0)
            .ok()?;
    }
    Some((control, was, flags))
}

/// When the camera took it.
fn when(sample: &IMFSample, now: i64) -> Instant {
    let here = Instant::now();
    // SAFETY: questions to a live object.
    let then = unsafe {
        sample
            .GetUINT64(&MFSampleExtension_DeviceReferenceSystemTime)
            .map(u64::cast_signed)
            // Counts from the start with some cameras, which then is too long
            // ago to be believed.
            .or_else(|_| sample.GetSampleTime())
    };
    taken(here, then.map_or(0, |then| now.saturating_sub(then) / 10))
}

impl Shape {
    fn new(native: &Native) -> Self {
        // SAFETY: a question to a live object about a word it may not have.
        let word = |which| unsafe { native.of.GetUINT32(which) }.unwrap_or(0);
        let least = Layout::line(native.kind, native.mode.wide as usize);
        Self {
            kind: native.kind,
            size: (native.mode.wide, native.mode.high),
            // From the last line to the first is never said of such pictures.
            stride: usize::try_from(word(&MF_MT_DEFAULT_STRIDE).cast_signed())
                .map_or(least, |stride| stride.max(least)),
            turned: turned(word(&MF_MT_VIDEO_ROTATION)),
            colours: colours(
                word(&MF_MT_YUV_MATRIX).cast_signed(),
                word(&MF_MT_VIDEO_NOMINAL_RANGE).cast_signed(),
            ),
        }
    }
}

/// The system says how far it was turned the other way round, which is how far
/// it has to be turned back.
const fn turned(back: u32) -> Turned {
    match back {
        90 => Turned::Quarter,
        180 => Turned::Half,
        270 => Turned::ThreeQuarters,
        _ => Turned::No,
    }
}

fn colours(matrix: i32, range: i32) -> Colours {
    Colours {
        matrix: if matrix == MFVideoTransferMatrix_BT709.0 {
            Matrix::Bt709
        } else if matrix == MFVideoTransferMatrix_BT2020_10.0
            || matrix == MFVideoTransferMatrix_BT2020_12.0
        {
            Matrix::Bt2020
        } else {
            Matrix::Bt601
        },
        full: range == MFNominalRange_0_255.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_system_says_of_a_picture_is_understood() {
        let is = |matrix, full| Colours { matrix, full };
        assert_eq!(colours(0, 0), is(Matrix::Bt601, false));
        assert_eq!(colours(2, 1), is(Matrix::Bt601, true));
        assert_eq!(colours(1, 2), is(Matrix::Bt709, false));
        assert_eq!(colours(4, 0), is(Matrix::Bt2020, false));
        assert_eq!(turned(90), Turned::Quarter);
        assert_eq!(turned(270), Turned::ThreeQuarters);
        assert_eq!(turned(1), Turned::No);
    }
}
