//! One's own voice, as packets.

use opurs::{
    Application, Bitrate, Channels, Complexity, DredDuration, Encoder, Error, InbandFec,
    PacketLoss, RateControl, SampleRate,
};

use super::FRAME;

/// How a voice goes out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    /// Bits a second for one telling of the voice.
    pub bits: u32,
    /// The share of packets the encoder takes for lost.
    pub loss: f32,
    /// Each packet says the one before it again, roughly and within `bits`.
    pub near: bool,
    /// Each packet takes the two before it along whole. The line does that
    /// ([`crate::wire::Wire::repeat`]).
    pub copies: bool,
    /// Each packet sketches as many 10 ms before it, within `bits`.
    pub sketch: u8,
}

/// Makes packets of 20 ms out of a voice.
pub struct Speaker {
    encoder: Encoder,
    packet: Vec<u8>,
}

impl Speaker {
    /// # Errors
    /// The library refuses a setting.
    pub fn new(plan: Plan) -> Result<Self, Error> {
        let mut encoder = Encoder::new(SampleRate::Hz48000, Channels::Mono, Application::Voip)?;
        encoder.set_rate_control(RateControl::Vbr);
        encoder.set_complexity(Complexity::try_from(9)?);
        let mut speaker = Self {
            encoder,
            packet: vec![0; 1275],
        };
        speaker.suit(plan)?;
        Ok(speaker)
    }

    /// Goes by `plan` from now on.
    ///
    /// # Errors
    /// The library refuses a setting.
    pub fn suit(&mut self, plan: Plan) -> Result<(), Error> {
        self.encoder.set_bitrate(Bitrate::try_from(plan.bits)?);
        let percent = (plan.loss * 100.).round().clamp(0., 100.) as u8;
        self.encoder.set_packet_loss(PacketLoss::try_from(percent)?);
        self.encoder.set_inband_fec(if plan.near {
            InbandFec::Enabled
        } else {
            InbandFec::Disabled
        });
        self.encoder
            .set_dred_duration(DredDuration::try_from(plan.sketch)?);
        Ok(())
    }

    /// The packet for the next 20 ms.
    ///
    /// # Errors
    /// The library gives up.
    pub fn say(&mut self, frame: &[f32; FRAME]) -> Result<&[u8], Error> {
        let length = self.encoder.encode_float(frame, &mut self.packet)?;
        Ok(&self.packet[..length])
    }
}
