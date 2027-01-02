//! Hearing the sound of a received file. Both decoders are safe Rust and ask
//! no system: AAC that came from a phone sounds the same everywhere.

use super::{Codec, Refused, Sound, missing};
use crate::file::RATE;

/// What one packet may have: 120 ms of two channels.
const MOST_SAMPLES: usize = 5760 * 2;

/// Decodes all of it: 48,000 samples a second of each channel, channel beside
/// channel, and no more than `ms` milliseconds of them.
///
/// # Errors
///
/// [`Refused`] when a packet is not what its file says.
pub fn decode(codec: Codec, sound: &Sound<'_>, ms: u32) -> Result<Vec<i16>, Refused> {
    let channels = usize::from(sound.channels);
    if !matches!(channels, 1 | 2) {
        return Err(missing("sound"));
    }
    let skip = usize::from(sound.skip) * channels;
    let most = skip + ms as usize * (RATE as usize / 1000) * channels;
    let mut out = Vec::with_capacity(most);
    if codec == Codec::Av1 {
        opus(sound, channels, most, &mut out)?;
    } else {
        aac(sound, channels, most, &mut out)?;
    }
    out.truncate(most);
    out.drain(..skip.min(out.len()));
    Ok(out)
}

fn opus(
    sound: &Sound<'_>,
    channels: usize,
    most: usize,
    out: &mut Vec<i16>,
) -> Result<(), Refused> {
    let wrong = missing("a packet of Opus");
    let mut decoder = opus_decoder::OpusDecoder::new(RATE, channels).map_err(|_| wrong)?;
    let mut piece = vec![0; MOST_SAMPLES];
    for packet in &sound.packets {
        if out.len() >= most {
            break;
        }
        let len = decoder.decode(packet, &mut piece, false);
        let len = len.map_err(|_| wrong)? * channels;
        out.extend(piece.get(..len).ok_or(wrong)?);
    }
    Ok(())
}

fn aac(sound: &Sound<'_>, channels: usize, most: usize, out: &mut Vec<i16>) -> Result<(), Refused> {
    use symphonia_codec_aac::AacDecoder;
    use symphonia_core::{
        audio::{Audio as _, GenericAudioBufferRef, layouts},
        codecs::audio::{
            AudioCodecParameters, AudioDecoder as _, AudioDecoderOptions, well_known::CODEC_ID_AAC,
        },
        packet::PacketRef,
        units::{Duration, Timestamp},
    };

    let wrong = missing("a packet of AAC");
    let mut about = AudioCodecParameters::new();
    about
        .for_codec(CODEC_ID_AAC)
        .with_sample_rate(RATE)
        .with_channels(if channels == 1 {
            layouts::CHANNEL_LAYOUT_MONO
        } else {
            layouts::CHANNEL_LAYOUT_STEREO
        })
        // AAC-LC at this rate.
        .with_extra_data(Box::new([0x11, 0x80 | sound.channels << 3]));
    let mut decoder =
        AacDecoder::try_new(&about, &AudioDecoderOptions::default()).map_err(|_| wrong)?;
    for packet in &sound.packets {
        if out.len() >= most {
            break;
        }
        let packet = PacketRef::new(0, Timestamp::new(0), Duration::new(1024), packet);
        let heard = decoder.decode_ref(&packet).map_err(|_| wrong)?;
        let GenericAudioBufferRef::F32(heard) = heard else {
            return Err(wrong);
        };
        let planes = (heard.plane(0), heard.plane(channels - 1));
        let (Some(left), Some(right)) = planes else {
            return Err(wrong);
        };
        let whole = |sample: f32| (sample * 32_768.).round().clamp(-32_768., 32_767.) as i16;
        if channels == 1 {
            out.extend(left.iter().map(|s| whole(*s)));
        } else {
            out.extend(
                left.iter()
                    .zip(right)
                    .flat_map(|(l, r)| [whole(*l), whole(*r)]),
            );
        }
    }
    Ok(())
}
