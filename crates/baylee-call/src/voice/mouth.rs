//! From the microphone to the packets: takes the own loudspeaker out of what
//! the microphone hears, then the noise, keeps the voice equally loud, and
//! has it coded.

use baylee_audio::{
    denoise::{Denoiser, Strength},
    echo::{Canceller, Learning, Rest, Weighing},
    level::Leveller,
};
use opurs::Error;

use super::{FRAME, Plan, STEP, Speaker};

/// How long after it was played an echo may still be heard, in steps of 10 ms.
const ECHO: usize = 32;

/// What is done to the voice before it goes out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Treatment {
    /// The loudspeaker may reach the microphone. Off with headphones.
    pub echo: bool,
    /// How much noise is taken out.
    pub noise: Strength,
    /// What the microphone needed the last time, in dB ([`Mouth::gain`]).
    pub gain: f32,
}

impl Default for Treatment {
    fn default() -> Self {
        Self {
            echo: true,
            noise: Strength::Full,
            gain: 0.0,
        }
    }
}

/// The way of the own voice up to its packets.
pub struct Mouth {
    echo: Option<(Box<Canceller>, Box<Rest>)>,
    clean: Denoiser,
    level: Leveller,
    speaker: Speaker,
    /// The next packet, and whether its first half is there.
    frame: Box<[f32; FRAME]>,
    half: bool,
    mute: bool,
    speech: f32,
}

impl Mouth {
    /// # Errors
    /// The library refuses a setting.
    pub fn new(treatment: Treatment, plan: Plan) -> Result<Self, Error> {
        let echo = treatment.echo.then(|| {
            (
                Box::new(Canceller::new(ECHO, Learning::default())),
                Box::new(Rest::new(Weighing::default())),
            )
        });
        Ok(Self {
            echo,
            clean: Denoiser::new(treatment.noise),
            level: Leveller::new(treatment.gain),
            speaker: Speaker::new(plan)?,
            frame: Box::new([0.0; FRAME]),
            half: false,
            mute: false,
            speech: -15.0,
        })
    }

    /// Goes by `plan` from now on.
    ///
    /// # Errors
    /// The library refuses a setting.
    pub fn suit(&mut self, plan: Plan) -> Result<(), Error> {
        self.speaker.suit(plan)
    }

    /// Whether the microphone is off. Packets of silence go out then, so that
    /// the other side can tell quiet from gone.
    pub fn mute(&mut self, mute: bool) {
        self.mute = mute;
    }

    /// What the voice is lifted by now, in dB.
    #[must_use]
    pub fn gain(&self) -> f32 {
        self.level.gain()
    }

    /// Whether somebody speaks into the microphone, be it off or not.
    #[must_use]
    pub fn speaks(&self) -> bool {
        self.speech > 5.0
    }

    /// Takes 10 ms of the microphone, and the 10 ms that the loudspeaker
    /// played meanwhile. Every other time there is a packet.
    ///
    /// # Errors
    /// The library gives up.
    pub fn hear(
        &mut self,
        heard: &mut [f32; STEP],
        played: &[f32; STEP],
    ) -> Result<Option<&[u8]>, Error> {
        self.speech = match &mut self.echo {
            Some((echo, rest)) => {
                let found = echo.run(played, heard);
                self.clean.run_after(rest, &found, heard)
            }
            None => self.clean.run(heard),
        };
        self.level.run(heard, self.speech);
        let (first, second) = self.frame.split_at_mut(STEP);
        let place = if self.half { second } else { first };
        if self.mute {
            place.fill(0.0);
        } else {
            place.copy_from_slice(heard);
        }
        self.half = !self.half;
        if self.half {
            return Ok(None);
        }
        self.speaker.say(&self.frame).map(Some)
    }
}
