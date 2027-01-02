//! AAC by Media Foundation's own encoder. Editions of Windows without media
//! features have none.

#![allow(unsafe_code)]

use std::mem::ManuallyDrop;

use windows::{
    Win32::Media::MediaFoundation::{
        IMFTransform, MF_E_TRANSFORM_NEED_MORE_INPUT, MF_MT_AAC_PAYLOAD_TYPE,
        MF_MT_AUDIO_AVG_BYTES_PER_SECOND, MF_MT_AUDIO_BITS_PER_SAMPLE, MF_MT_AUDIO_BLOCK_ALIGNMENT,
        MF_MT_AUDIO_NUM_CHANNELS, MF_MT_AUDIO_SAMPLES_PER_SECOND, MFAudioFormat_AAC,
        MFAudioFormat_PCM, MFT_CATEGORY_AUDIO_ENCODER, MFT_ENUM_FLAG, MFT_ENUM_FLAG_SORTANDFILTER,
        MFT_ENUM_FLAG_SYNCMFT, MFT_MESSAGE_COMMAND_DRAIN, MFT_MESSAGE_NOTIFY_END_OF_STREAM,
        MFT_OUTPUT_DATA_BUFFER,
    },
    core::{Error, Result},
};

use super::{Track, bits};
use crate::{
    encode::Refused,
    file::RATE,
    microsoft::{STEPS, failed, lines::Locked, media},
};

/// Samples of a channel in a packet.
const EACH: usize = 1024;
/// More than a packet of two channels can have.
const MOST: u32 = 1 << 16;
/// Silence before the sound. The encoder adds none itself, and no decoder can
/// make a whole first packet out of what comes without one before it.
const SKIP: u16 = EACH as u16;

pub(super) fn aac(channels: u8, samples: &[f32]) -> std::result::Result<Track, Refused> {
    code(channels, samples).map_err(failed("AAC"))
}

fn code(channels: u8, samples: &[f32]) -> Result<Track> {
    let transform = open(channels)?;
    let media = media().map_err(|_| Error::empty())?;
    let whole = usize::from(channels);
    let mut track = Track {
        channels,
        skip: SKIP,
        packets: Vec::new(),
    };
    for at in 0..=(samples.len() / whole).div_ceil(EACH) {
        let here = at
            .checked_sub(1)
            .and_then(|before| samples.get(before * EACH * whole..))
            .unwrap_or_default();
        let time = (at * EACH) as i64 * 1000 * STEPS / i64::from(RATE);
        let sample = media.filled(EACH * whole * 2, time, |to| {
            let here = here.iter().copied().chain(std::iter::repeat(0.));
            for (to, sample) in to.as_chunks_mut::<2>().0.iter_mut().zip(here) {
                let sample = (sample * 32_768.).round().clamp(-32_768., 32_767.);
                *to = (sample as i16).to_le_bytes();
            }
        })?;
        // SAFETY: two live objects.
        unsafe {
            sample.SetSampleDuration(EACH as i64 * 1000 * STEPS / i64::from(RATE))?;
            transform.ProcessInput(0, &sample, 0)?;
        }
        while pull(&transform, &mut track)? {}
    }
    // SAFETY: a live object, and messages without anything beside them.
    unsafe {
        transform.ProcessMessage(MFT_MESSAGE_NOTIFY_END_OF_STREAM, 0)?;
        transform.ProcessMessage(MFT_MESSAGE_COMMAND_DRAIN, 0)?;
    }
    while pull(&transform, &mut track)? {}
    Ok(track)
}

fn open(channels: u8) -> Result<IMFTransform> {
    let media = media().map_err(|_| Error::empty())?;
    let how = MFT_ENUM_FLAG(MFT_ENUM_FLAG_SYNCMFT.0 | MFT_ENUM_FLAG_SORTANDFILTER.0);
    let all = media.transforms(
        MFT_CATEGORY_AUDIO_ENCODER,
        how,
        None,
        Some(MFAudioFormat_AAC),
    )?;
    let (from, to) = (
        media.sound(&MFAudioFormat_PCM)?,
        media.sound(&MFAudioFormat_AAC)?,
    );
    let whole = u32::from(channels);
    // SAFETY: live objects, names of the system's and values of the types they
    // ask for.
    unsafe {
        for kind in [&from, &to] {
            kind.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?;
            kind.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, RATE)?;
            kind.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, whole)?;
        }
        from.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, 2 * whole)?;
        from.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, 2 * whole * RATE)?;
        to.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, bits(channels) / 8)?;
        // Packets alone, without a header before each.
        to.SetUINT32(&MF_MT_AAC_PAYLOAD_TYPE, 0)?;
        let transform: IMFTransform = all.first().ok_or_else(Error::empty)?.ActivateObject()?;
        transform.SetInputType(0, &from, 0)?;
        transform.SetOutputType(0, &to, 0)?;
        Ok(transform)
    }
}

/// Takes a packet out, or says that there is none.
fn pull(transform: &IMFTransform, track: &mut Track) -> Result<bool> {
    let room = media().map_err(|_| Error::empty())?.room(MOST)?;
    let mut out = [MFT_OUTPUT_DATA_BUFFER {
        dwStreamID: 0,
        pSample: ManuallyDrop::new(Some(room)),
        dwStatus: 0,
        pEvents: ManuallyDrop::new(None),
    }];
    let mut status = 0;
    // SAFETY: one place with room for a packet.
    let told = unsafe { transform.ProcessOutput(0, &mut out, &raw mut status) };
    let [out] = out;
    let sample = ManuallyDrop::into_inner(out.pSample);
    drop(ManuallyDrop::into_inner(out.pEvents));
    match told {
        Ok(()) => {
            let sample = sample.ok_or_else(Error::empty)?;
            let packet = Locked::new(&sample, 0)?.bytes().to_vec();
            if !packet.is_empty() {
                track.packets.push(packet);
            }
            Ok(true)
        }
        Err(error) if error.code() == MF_E_TRANSFORM_NEED_MORE_INPUT => Ok(false),
        Err(error) => Err(error),
    }
}
