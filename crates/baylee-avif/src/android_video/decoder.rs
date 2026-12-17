//! The activity initializes jni-rs's VM before `android_main`. All
//! per-frame references are local to one worker attachment.
use super::{
    Attempt, Failed,
    codec::Codec,
    packets::{self, Packets},
};
use crate::{AlignedPlanes, Error, Frame, Hevc, Track};
use jni::{Env, JavaVM};
use std::time::{Duration, Instant};

impl From<jni::errors::Error> for Failed {
    fn from(_: jni::errors::Error) -> Self {
        Self
    }
}

pub(super) fn attached<T>(action: impl FnOnce(&mut Env) -> Attempt<T>) -> Result<T, Error> {
    let vm = JavaVM::singleton().map_err(|_| Error::Decode("no Android VM"))?;
    vm.attach_current_thread(|env| {
        let result = action(env);
        if env.exception_check() {
            env.exception_clear();
            return Err(Failed);
        }
        result
    })
    .map_err(|_| Error::Decode("Android hardware video unavailable"))
}

pub(super) enum Output<'a> {
    Packed(&'a mut Frame),
    Aligned(&'a mut AlignedPlanes),
    Discard,
}

/// One codec, used from one worker. The platform returns decoded images
/// in presentation order, even when the input contains reordered pictures.
pub(crate) struct Decoder {
    codec: Codec,
    packets: Packets,
    submitted: u64,
    presented: u64,
}

impl Decoder {
    pub(crate) fn av1(bytes: &[u8], track: &Track, av1c: &[u8]) -> Result<Self, Error> {
        Self::open(bytes, track, None, "video/av01", av1c)
    }

    pub(crate) fn hevc(bytes: &[u8], hevc: &Hevc) -> Result<Self, Error> {
        let config = packets::parameter_sets(&hevc.parameter_sets)?;
        Self::open(
            bytes,
            &hevc.track,
            Some(&hevc.presentation),
            "video/hevc",
            &config,
        )
    }

    fn open(
        bytes: &[u8],
        track: &Track,
        order: Option<&[usize]>,
        mime: &str,
        config: &[u8],
    ) -> Result<Self, Error> {
        let codec = attached(|env| Codec::open(env, track, mime, config))?;
        let packets = Packets::new(bytes, track, order)?;
        Ok(Self {
            codec,
            packets,
            submitted: 0,
            presented: 0,
        })
    }

    pub(crate) fn advance(&mut self, frame: &mut Frame) -> Result<(), Error> {
        self.next(Output::Packed(frame))
    }

    pub(crate) fn advance_aligned(&mut self, planes: &mut AlignedPlanes) -> Result<(), Error> {
        self.next(Output::Aligned(planes))
    }

    pub(crate) fn discard(&mut self) -> Result<(), Error> {
        self.next(Output::Discard)
    }

    fn next(&mut self, mut output: Output<'_>) -> Result<(), Error> {
        // Queue the next IDR before draining the previous pass. Monotonic
        // timestamps avoid EOS, flush and a second decoder at the seam.
        let start = Instant::now();
        let wanted = self.packets.time(self.presented)?;
        attached(|env| {
            for _ in 0..512 {
                if start.elapsed() >= Duration::from_secs(2) {
                    break;
                }
                // A codec may need several inputs before it releases the
                // first image. Bound both the lead and all JNI temporaries.
                let ready = env.with_local_frame(48, |env| {
                    let mut fed = false;
                    if self.submitted - self.presented < 32 {
                        let packet = self.packets.get(self.submitted)?;
                        if self
                            .codec
                            .feed(env, &packet, self.submitted == self.presented)?
                        {
                            self.submitted += 1;
                            fed = true;
                        }
                    }
                    if self.submitted == self.presented {
                        return Ok(false);
                    }
                    self.codec.receive(env, wanted, &mut output, fed)
                })?;
                if ready {
                    self.presented += 1;
                    return Ok(());
                }
            }
            Err(Failed)
        })
    }
}
