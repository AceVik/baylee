//! Media Foundation's encoders: those of the graphics card's driver, and for
//! H.264 the system's own on the processor, which nearly every machine has.
//!
//! How good a picture is, is said as the number the standard itself counts
//! in. It means the same whoever makes the stream, so the table is the one of
//! VA-API, which asks in the same way.

#![allow(unsafe_code)]

use std::{
    mem::ManuallyDrop,
    time::{Duration, Instant},
};

use windows::{
    Win32::{
        Media::MediaFoundation::{
            CODECAPI_AVEncCommonMaxBitRate, CODECAPI_AVEncCommonMeanBitRate,
            CODECAPI_AVEncCommonQualityVsSpeed, CODECAPI_AVEncCommonRateControlMode,
            CODECAPI_AVEncMPVDefaultBPictureCount, CODECAPI_AVEncMPVGOPSize,
            CODECAPI_AVEncVideoEncodeQP, CODECAPI_AVEncVideoForceKeyFrame, ICodecAPI, IMFActivate,
            IMFMediaEventGenerator, IMFMediaType, IMFShutdown, IMFTransform,
            METransformDrainComplete, METransformHaveOutput, METransformNeedInput,
            MF_E_NO_EVENTS_AVAILABLE, MF_E_NOTACCEPTING, MF_E_TRANSFORM_NEED_MORE_INPUT,
            MF_E_TRANSFORM_STREAM_CHANGE, MF_EVENT_FLAG_NO_WAIT, MF_MT_AVG_BITRATE,
            MF_MT_DEFAULT_STRIDE, MF_MT_FRAME_RATE, MF_MT_FRAME_SIZE, MF_MT_INTERLACE_MODE,
            MF_MT_MPEG_SEQUENCE_HEADER, MF_MT_PIXEL_ASPECT_RATIO, MF_MT_TRANSFER_FUNCTION,
            MF_MT_VIDEO_NOMINAL_RANGE, MF_MT_VIDEO_PRIMARIES, MF_MT_VIDEO_PROFILE,
            MF_MT_YUV_MATRIX, MF_TRANSFORM_ASYNC_UNLOCK, MFNominalRange_16_235,
            MFT_CATEGORY_VIDEO_ENCODER, MFT_ENUM_FLAG, MFT_ENUM_FLAG_HARDWARE,
            MFT_ENUM_FLAG_SORTANDFILTER, MFT_ENUM_FLAG_SYNCMFT, MFT_MESSAGE_COMMAND_DRAIN,
            MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, MFT_MESSAGE_NOTIFY_END_OF_STREAM,
            MFT_MESSAGE_NOTIFY_START_OF_STREAM, MFT_MESSAGE_TYPE, MFT_OUTPUT_DATA_BUFFER,
            MFT_OUTPUT_STREAM_CAN_PROVIDE_SAMPLES, MFT_OUTPUT_STREAM_PROVIDES_SAMPLES,
            MFVideoFormat_NV12, MFVideoFormat_P010, MFVideoInterlace_Progressive,
            MFVideoPrimaries_BT709, MFVideoTransFunc_709, MFVideoTransferMatrix_BT709,
            eAVEncAV1VProfile_Main_420_8, eAVEncAV1VProfile_Main_420_10,
            eAVEncCommonRateControlMode_PeakConstrainedVBR, eAVEncCommonRateControlMode_Quality,
            eAVEncH264VProfile_High, eAVEncH265VProfile_Main_420_8, eAVEncH265VProfile_Main_420_10,
        },
        System::Variant::VARIANT,
    },
    core::{Error, GUID, Interface, Result},
};

use super::{Aim, Config, Encoder, Packet, Refused};
use crate::{
    Codec, Planes, Setup,
    frame::shallow,
    microsoft::{STEPS, both, failed, form, lines::Locked, media},
};

/// At the latest after so many seconds a file can be entered.
const KEY_SECONDS: u32 = 5;
/// No picture of ours is larger once it is coded.
const MOST_CODED: usize = 32 << 20;
/// A driver that says nothing for so long has failed.
const LONG: Duration = Duration::from_secs(10);
/// How often one is asked that works for itself.
const SOON: Duration = Duration::from_micros(300);
/// As often the system may change its mind about a stream at one picture.
const CHANGES: usize = 4;

pub(super) struct Session {
    transform: IMFTransform,
    settings: ICodecAPI,
    /// How a driver's encoder says what it wants and has. The system's own
    /// only answers.
    events: Option<IMFMediaEventGenerator>,
    /// Pictures it has asked for.
    wants: usize,
    /// Bytes a coded picture needs, if the room for it has to come from us.
    room: Option<u32>,
    codec: Codec,
    config: Config,
    deep: bool,
    /// It has made a picture already.
    began: bool,
}

impl Drop for Session {
    fn drop(&mut self) {
        // A driver's encoder has threads of its own and wants to be told.
        if let Ok(end) = self.transform.cast::<IMFShutdown>() {
            // SAFETY: a live object that is not used any more.
            let _ = unsafe { end.Shutdown() };
        }
    }
}

impl Session {
    pub(super) fn open(codec: Codec, config: Config) -> std::result::Result<Self, Refused> {
        let of = |how: MFT_ENUM_FLAG| {
            let how = MFT_ENUM_FLAG(how.0 | MFT_ENUM_FLAG_SORTANDFILTER.0);
            media()?
                .transforms(MFT_CATEGORY_VIDEO_ENCODER, how, None, Some(form(codec)))
                .map_err(failed("the system's encoders"))
        };
        let mut all = of(MFT_ENUM_FLAG_HARDWARE)?;
        if codec == Codec::H264 {
            all.extend(of(MFT_ENUM_FLAG_SYNCMFT)?);
        }
        let mut last = Refused {
            what: "an encoder of the system's",
            code: 0,
        };
        // H.264 in ten bits is decoded by next to nothing, and older cards
        // make none of H.265 either.
        let depths: &[bool] = if codec == Codec::H264 {
            &[false]
        } else {
            &[true, false]
        };
        for one in &all {
            for deep in depths {
                match Self::with(one, codec, config, *deep) {
                    Ok(session) => return Ok(session),
                    Err(error) => last = failed("an encoder of the system's")(error),
                }
            }
        }
        Err(last)
    }

    fn with(one: &IMFActivate, codec: Codec, config: Config, deep: bool) -> Result<Self> {
        // SAFETY: a live object that makes encoders, and a name of the
        // system's for what one of a driver's has to be told before all else.
        // It has events then, and the system's own has none.
        let (transform, events) = unsafe {
            let transform: IMFTransform = one.ActivateObject()?;
            let events = transform.cast::<IMFMediaEventGenerator>().ok();
            if events.is_some() {
                transform
                    .GetAttributes()?
                    .SetUINT32(&MF_TRANSFORM_ASYNC_UNLOCK, 1)?;
            }
            (transform, events)
        };
        let mut session = Self {
            settings: transform.cast()?,
            transform,
            events,
            wants: 0,
            room: None,
            codec,
            config,
            deep,
            began: false,
        };
        session.aim()?;
        session.agree()?;
        session.say(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING)?;
        session.say(MFT_MESSAGE_NOTIFY_START_OF_STREAM)?;
        Ok(session)
    }

    fn set(&self, name: &GUID, value: impl Into<VARIANT>) -> Result<()> {
        // SAFETY: a name of the system's for a live object, and a value that
        // says what it is.
        unsafe { self.settings.SetValue(name, &value.into()) }
    }

    /// For what not every driver knows.
    fn wish(&self, name: &GUID, value: impl Into<VARIANT>) {
        let _ = self.set(name, value);
    }

    /// How it decides what a picture may cost.
    fn aim(&self) -> Result<()> {
        let mode = |mode: i32| self.set(&CODECAPI_AVEncCommonRateControlMode, mode.cast_unsigned());
        match self.config.aim {
            Aim::Quality(level) => {
                mode(eAVEncCommonRateControlMode_Quality.0)?;
                self.set(&CODECAPI_AVEncVideoEncodeQP, step(self.codec, level))?;
            }
            Aim::Bits(bits) => {
                mode(eAVEncCommonRateControlMode_PeakConstrainedVBR.0)?;
                self.set(&CODECAPI_AVEncCommonMeanBitRate, bits)?;
                self.wish(&CODECAPI_AVEncCommonMaxBitRate, bits.saturating_mul(3) / 2);
            }
        }
        self.wish(&CODECAPI_AVEncMPVGOPSize, self.config.rate * KEY_SECONDS);
        self.wish(&CODECAPI_AVEncMPVDefaultBPictureCount, 0u32);
        if self.events.is_some() {
            // From 0 to 100. On the processor the middle is slow enough.
            self.wish(&CODECAPI_AVEncCommonQualityVsSpeed, 80u32);
        }
        Ok(())
    }

    /// What goes in and what comes out.
    fn agree(&mut self) -> Result<()> {
        let media = media().map_err(|_| Error::empty())?;
        let coded = media.pictures(&form(self.codec))?;
        let profile = match (self.codec, self.deep) {
            (Codec::Av1, true) => eAVEncAV1VProfile_Main_420_10.0,
            (Codec::Av1, false) => eAVEncAV1VProfile_Main_420_8.0,
            (Codec::H265, true) => eAVEncH265VProfile_Main_420_10.0,
            (Codec::H265, false) => eAVEncH265VProfile_Main_420_8.0,
            (Codec::H264, _) => eAVEncH264VProfile_High.0,
        };
        let pictures = media.pictures(if self.deep {
            &MFVideoFormat_P010
        } else {
            &MFVideoFormat_NV12
        })?;
        let wide = self.config.size.wide * if self.deep { 2 } else { 1 };
        // Every encoder wants to hear a number, also where quality decides.
        let bits = match self.config.aim {
            Aim::Bits(bits) => bits,
            Aim::Quality(_) => {
                let second = self.config.size.area() * u64::from(self.config.rate);
                u32::try_from(second / 10).unwrap_or(u32::MAX)
            }
        };
        // SAFETY: names of the system's for live objects, with values of the
        // types they ask for. First what comes out, as all encoders want it.
        let about = unsafe {
            for kind in [&coded, &pictures] {
                self.describe(kind)?;
            }
            coded.SetUINT32(&MF_MT_AVG_BITRATE, bits)?;
            coded.SetUINT32(&MF_MT_VIDEO_PROFILE, profile.cast_unsigned())?;
            pictures.SetUINT32(&MF_MT_DEFAULT_STRIDE, wide)?;
            self.transform.SetOutputType(0, &coded, 0)?;
            self.transform.SetInputType(0, &pictures, 0)?;
            self.transform.GetOutputStreamInfo(0)?
        };
        let gives = MFT_OUTPUT_STREAM_PROVIDES_SAMPLES.0 | MFT_OUTPUT_STREAM_CAN_PROVIDE_SAMPLES.0;
        let gives = about.dwFlags & gives.cast_unsigned() != 0;
        self.room = (!gives).then(|| about.cbSize.clamp(1 << 20, MOST_CODED as u32));
        Ok(())
    }

    /// Size, pace and colours, which are the same on both sides.
    fn describe(&self, kind: &IMFMediaType) -> Result<()> {
        let size = self.config.size;
        // SAFETY: names of the system's for a live object, with values of the
        // types they ask for.
        unsafe {
            kind.SetUINT64(&MF_MT_FRAME_SIZE, both(size.wide, size.high))?;
            kind.SetUINT64(&MF_MT_FRAME_RATE, both(self.config.rate, 1))?;
            kind.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, both(1, 1))?;
            for (name, value) in [
                (&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0),
                (&MF_MT_VIDEO_PRIMARIES, MFVideoPrimaries_BT709.0),
                (&MF_MT_TRANSFER_FUNCTION, MFVideoTransFunc_709.0),
                (&MF_MT_YUV_MATRIX, MFVideoTransferMatrix_BT709.0),
                (&MF_MT_VIDEO_NOMINAL_RANGE, MFNominalRange_16_235.0),
            ] {
                kind.SetUINT32(name, value.cast_unsigned())?;
            }
        }
        Ok(())
    }

    fn say(&self, what: MFT_MESSAGE_TYPE) -> Result<()> {
        // SAFETY: a live object, and a message without anything beside it.
        unsafe { self.transform.ProcessMessage(what, 0) }
    }

    /// Hears what a driver's encoder says next, and takes what it has. `wait`
    /// is for whoever cannot go on before. None if it said nothing, and else
    /// whether it has given everything.
    fn hear(
        &mut self,
        events: &IMFMediaEventGenerator,
        wait: bool,
        out: &mut Vec<Packet>,
    ) -> Result<Option<bool>> {
        let since = Instant::now();
        loop {
            // SAFETY: a question to a live object, which does not wait.
            match unsafe { events.GetEvent(MF_EVENT_FLAG_NO_WAIT) } {
                Ok(event) => {
                    // SAFETY: questions to a live object. It can also say that
                    // something failed.
                    let what = unsafe {
                        event.GetStatus()?.ok()?;
                        event.GetType()?
                    };
                    let what =
                        windows::Win32::Media::MediaFoundation::MF_EVENT_TYPE(what.cast_signed());
                    if what == METransformNeedInput {
                        self.wants += 1;
                    } else if what == METransformHaveOutput {
                        self.pull(out)?;
                    }
                    return Ok(Some(what == METransformDrainComplete));
                }
                Err(error) if error.code() != MF_E_NO_EVENTS_AVAILABLE => return Err(error),
                Err(_) if !wait => return Ok(None),
                Err(error) if since.elapsed() > LONG => return Err(error),
                Err(_) => std::thread::sleep(SOON),
            }
        }
    }

    /// Takes one coded picture out of it, or says that there is none.
    fn pull(&mut self, out: &mut Vec<Packet>) -> Result<bool> {
        for _ in 0..CHANGES {
            let mine = self
                .room
                .map(|room| media().map_err(|_| Error::empty())?.room(room))
                .transpose()?;
            let mut one = [MFT_OUTPUT_DATA_BUFFER {
                dwStreamID: 0,
                pSample: ManuallyDrop::new(mine),
                dwStatus: 0,
                pEvents: ManuallyDrop::new(None),
            }];
            let mut status = 0;
            // SAFETY: one place, with room for a picture if it asked for that.
            let told = unsafe { self.transform.ProcessOutput(0, &mut one, &raw mut status) };
            let [one] = one;
            let sample = ManuallyDrop::into_inner(one.pSample);
            drop(ManuallyDrop::into_inner(one.pEvents));
            match told {
                Ok(()) => {
                    let sample = sample.ok_or_else(Error::empty)?;
                    // SAFETY: a question to a live object.
                    let at = unsafe { sample.GetSampleTime() }?;
                    let memory = Locked::new(&sample, 0)?;
                    let coded = memory.bytes();
                    if coded.is_empty() || coded.len() > MOST_CODED {
                        return Err(Error::empty());
                    }
                    let coded = self.whole(coded);
                    out.push(Packet {
                        ms: u32::try_from((at + STEPS / 2) / STEPS).unwrap_or(0),
                        coded,
                    });
                    return Ok(true);
                }
                Err(error) if error.code() == MF_E_TRANSFORM_NEED_MORE_INPUT => return Ok(false),
                Err(error) if error.code() == MF_E_TRANSFORM_STREAM_CHANGE => {
                    // SAFETY: live objects.
                    unsafe {
                        let kind = self.transform.GetOutputAvailableType(0, 0)?;
                        self.transform.SetOutputType(0, &kind, 0)?;
                    }
                }
                Err(error) => return Err(error),
            }
        }
        Err(Error::empty())
    }

    /// The first picture with its headers, which some keep apart.
    fn whole(&mut self, coded: &[u8]) -> Vec<u8> {
        if std::mem::replace(&mut self.began, true) || Setup::find(self.codec, coded).is_ok() {
            return coded.to_vec();
        }
        // SAFETY: questions to live objects, and a place as long as the answer.
        let headers = unsafe {
            self.transform.GetOutputCurrentType(0).and_then(|kind| {
                let len = kind.GetBlobSize(&MF_MT_MPEG_SEQUENCE_HEADER)?;
                let mut headers = vec![0; len as usize];
                kind.GetBlob(&MF_MT_MPEG_SEQUENCE_HEADER, &mut headers, None)?;
                Ok(headers)
            })
        };
        let mut all = headers.unwrap_or_default();
        all.extend(coded);
        all
    }

    fn give(&mut self, planes: &Planes, ms: u32, key: bool, out: &mut Vec<Packet>) -> Result<()> {
        if let Some(events) = self.events.clone() {
            while self.wants == 0 {
                self.hear(&events, true, out)?;
            }
        }
        if key {
            self.set(&CODECAPI_AVEncVideoForceKeyFrame, 1u32)?;
        }
        let deep = self.deep;
        let size = planes.size();
        let line = size.wide as usize * if deep { 2 } else { 1 };
        let len = line * size.high as usize * 3 / 2;
        let media = media().map_err(|_| Error::empty())?;
        let sample = media.filled(len, i64::from(ms) * STEPS, |to| {
            let lines = planes.bright().chain(planes.colour());
            for (to, from) in to.chunks_exact_mut(line).zip(lines) {
                if deep {
                    for (to, sample) in to.as_chunks_mut::<2>().0.iter_mut().zip(from) {
                        *to = sample.to_le_bytes();
                    }
                } else {
                    shallow(from, to);
                }
            }
        })?;
        // SAFETY: live objects.
        unsafe {
            sample.SetSampleDuration(1000 * STEPS / i64::from(self.config.rate.max(1)))?;
            loop {
                match self.transform.ProcessInput(0, &sample, 0) {
                    Ok(()) => break,
                    // It is full of pictures that are done.
                    Err(error) if error.code() == MF_E_NOTACCEPTING && self.events.is_none() => {
                        if !self.pull(out)? {
                            return Err(error);
                        }
                    }
                    Err(error) => return Err(error),
                }
            }
        }
        if let Some(events) = self.events.clone() {
            self.wants -= 1;
            while self.hear(&events, false, out)?.is_some() {}
        } else {
            while self.pull(out)? {}
        }
        Ok(())
    }

    fn end(&mut self, out: &mut Vec<Packet>) -> Result<()> {
        self.say(MFT_MESSAGE_NOTIFY_END_OF_STREAM)?;
        self.say(MFT_MESSAGE_COMMAND_DRAIN)?;
        if let Some(events) = self.events.clone() {
            while self.hear(&events, true, out)? != Some(true) {}
        } else {
            while self.pull(out)? {}
        }
        Ok(())
    }
}

/// A level of ours as the standards count: `middle` is its 55, and a level
/// more takes `step` hundredths away.
fn step(codec: Codec, level: u8) -> u64 {
    let (middle, step, most) = match codec {
        // The system counts AV1's 256 steps four at a time.
        Codec::Av1 => (25, 105, 63),
        Codec::H265 => (26, 60, 51),
        Codec::H264 => (24, 50, 51),
    };
    let level = i64::from(level.min(100));
    (middle - (level - 55) * step / 100)
        .clamp(1, most)
        .unsigned_abs()
}

impl Encoder for Session {
    fn push(
        &mut self,
        planes: &Planes,
        ms: u32,
        key: bool,
        out: &mut Vec<Packet>,
    ) -> std::result::Result<(), Refused> {
        if planes.size() != self.config.size {
            return Err(Refused {
                what: "a picture of this size",
                code: 0,
            });
        }
        self.give(planes, ms, key, out).map_err(failed("a picture"))
    }

    fn finish(&mut self, out: &mut Vec<Packet>) -> std::result::Result<(), Refused> {
        self.end(out).map_err(failed("the last pictures"))
    }
}
