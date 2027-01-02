//! AAC by `AudioToolbox`.

#![allow(unsafe_code)]

use std::{
    ffi::c_void,
    ptr::{NonNull, null_mut},
};

use objc2_audio_toolbox::{
    AudioConverterDispose, AudioConverterFillComplexBuffer, AudioConverterGetProperty,
    AudioConverterNew, AudioConverterPrimeInfo, AudioConverterRef, AudioConverterSetProperty,
    kAudioCodecPropertyBitRateControlMode, kAudioConverterCodecQuality,
    kAudioConverterEncodeBitRate, kAudioConverterPrimeInfo,
};
use objc2_core_audio_types::{
    AudioBuffer, AudioBufferList, AudioStreamBasicDescription, AudioStreamPacketDescription,
};

use super::{Track, bits, missing};
use crate::{Sound, encode::Refused, file::RATE};

const PCM: u32 = u32::from_be_bytes(*b"lpcm");
const AAC: u32 = u32::from_be_bytes(*b"aac ");
/// Numbers of 32 bits with a point, side by side.
const FLOATS: u32 = 1 | 8;
/// The most bits vary with what is heard, around a mean that holds.
const CONSTRAINED: u32 = 2;
const BEST: u32 = 0x7F;

fn check(what: &'static str, code: i32) -> Result<(), Refused> {
    if code == 0 {
        Ok(())
    } else {
        Err(Refused { what, code })
    }
}

struct Converter(AudioConverterRef);

impl Drop for Converter {
    fn drop(&mut self) {
        // SAFETY: made by `AudioConverterNew`, and nobody uses it any more.
        unsafe { AudioConverterDispose(self.0) };
    }
}

impl Converter {
    fn set(&self, name: u32, mut value: u32) -> i32 {
        // SAFETY: a live converter, and a property that is a number of 32 bits.
        unsafe { AudioConverterSetProperty(self.0, name, 4, NonNull::from(&mut value).cast()) }
    }
}

/// What is still to be coded.
struct Rest<'a> {
    samples: &'a [f32],
    channels: u32,
}

/// Hands the converter as much as it wants or there is.
///
/// # Safety
///
/// `user` is the [`Rest`] given to the call that calls back.
unsafe extern "C-unwind" fn feed(
    _: AudioConverterRef,
    count: NonNull<u32>,
    data: NonNull<AudioBufferList>,
    _: *mut *mut AudioStreamPacketDescription,
    user: *mut c_void,
) -> i32 {
    // SAFETY: the converter asks during `AudioConverterFillComplexBuffer`
    // only, with places of its own and with the rest borrowed for that call.
    // It only reads from the samples, which outlive every call.
    unsafe {
        let rest = &mut *user.cast::<Rest<'_>>();
        let wanted = count.read() as usize * rest.channels as usize;
        let (now, later) = rest.samples.split_at(wanted.min(rest.samples.len()));
        rest.samples = later;
        count.write(now.len() as u32 / rest.channels);
        (*data.as_ptr()).mNumberBuffers = 1;
        (*data.as_ptr()).mBuffers[0] = AudioBuffer {
            mNumberChannels: rest.channels,
            mDataByteSize: size_of_val(now) as u32,
            mData: now.as_ptr().cast_mut().cast(),
        };
        // None at all with success says that this was the end.
        0
    }
}

pub(super) fn aac(channels: u8, samples: &[f32]) -> Result<Track, Refused> {
    let each = Sound::samples(false);
    let wide = 4 * u32::from(channels);
    let from = AudioStreamBasicDescription {
        mSampleRate: f64::from(RATE),
        mFormatID: PCM,
        mFormatFlags: FLOATS,
        mBytesPerPacket: wide,
        mFramesPerPacket: 1,
        mBytesPerFrame: wide,
        mChannelsPerFrame: channels.into(),
        mBitsPerChannel: 32,
        mReserved: 0,
    };
    let to = AudioStreamBasicDescription {
        mSampleRate: f64::from(RATE),
        mFormatID: AAC,
        mFormatFlags: 0,
        mBytesPerPacket: 0,
        mFramesPerPacket: each,
        mBytesPerFrame: 0,
        mChannelsPerFrame: channels.into(),
        mBitsPerChannel: 0,
        mReserved: 0,
    };
    let mut converter: AudioConverterRef = null_mut();
    // SAFETY: two descriptions and a place for the converter.
    let code = unsafe {
        AudioConverterNew(
            NonNull::from(&from),
            NonNull::from(&to),
            NonNull::from(&mut converter),
        )
    };
    check("AAC", code)?;
    let converter = Converter(converter);
    // In this order: a rate means something only once its kind is known.
    let _ = converter.set(kAudioConverterCodecQuality, BEST);
    let _ = converter.set(kAudioCodecPropertyBitRateControlMode, CONSTRAINED);
    check(
        "AAC's rate",
        converter.set(kAudioConverterEncodeBitRate, bits(channels)),
    )?;

    // The most a packet of ours may have, which is the most AAC can.
    let mut buffer = vec![0u8; 768 * usize::from(channels)];
    let mut rest = Rest {
        samples,
        channels: channels.into(),
    };
    let mut packets = Vec::new();
    loop {
        let mut count = 1;
        let mut about = AudioStreamPacketDescription {
            mStartOffset: 0,
            mVariableFramesInPacket: 0,
            mDataByteSize: 0,
        };
        let mut out = AudioBufferList {
            mNumberBuffers: 1,
            mBuffers: [AudioBuffer {
                mNumberChannels: channels.into(),
                mDataByteSize: buffer.len() as u32,
                mData: buffer.as_mut_ptr().cast(),
            }],
        };
        // SAFETY: a live converter, its callback with the rest it expects,
        // and places for one packet whose length the list says. All of them
        // live until the call returns.
        let code = unsafe {
            AudioConverterFillComplexBuffer(
                converter.0,
                Some(feed),
                (&raw mut rest).cast(),
                NonNull::from(&mut count),
                NonNull::from(&mut out),
                &raw mut about,
            )
        };
        check("AAC", code)?;
        if count == 0 {
            break;
        }
        let len = about.mDataByteSize as usize;
        let packet = buffer.get(..len).filter(|p| !p.is_empty());
        packets.push(packet.ok_or(missing("AAC"))?.to_vec());
    }
    let mut prime = AudioConverterPrimeInfo {
        leadingFrames: 0,
        trailingFrames: 0,
    };
    let mut size = size_of::<AudioConverterPrimeInfo>() as u32;
    // SAFETY: a live converter, and a place as large as it is said to be.
    let code = unsafe {
        AudioConverterGetProperty(
            converter.0,
            kAudioConverterPrimeInfo,
            NonNull::from(&mut size),
            NonNull::from(&mut prime).cast(),
        )
    };
    check("AAC's start", code)?;
    Ok(Track {
        channels,
        skip: u16::try_from(prime.leadingFrames).map_err(|_| missing("AAC's start"))?,
        packets,
    })
}
