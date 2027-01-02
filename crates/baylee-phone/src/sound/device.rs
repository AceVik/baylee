//! The machine's own microphones and loudspeakers.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{
    BufferSize, Device, FromSample, Host, SampleFormat, SizedSample, Stream, StreamConfig,
    StreamError, SupportedBufferSize, SupportedStreamConfig,
};

use super::{Devices, Gone, Heard, Played, Sound, Wish};

/// The steps a device is asked to work in, in parts of a second. What it
/// takes at once is heard that much later.
const BLOCKS: u32 = 100;

/// A device somebody can choose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    /// What [`Wish`] names it by. It stays the same.
    pub id: String,
    /// What the system calls it.
    pub name: String,
}

/// All microphones and all loudspeakers. This may take a while.
#[must_use]
pub fn all() -> (Vec<Named>, Vec<Named>) {
    fn list(devices: impl Iterator<Item = Device>) -> Vec<Named> {
        let mut all: Vec<Named> = devices
            .filter_map(|device| {
                Some(Named {
                    id: device.id().ok()?.to_string(),
                    name: device.description().ok()?.name().to_owned(),
                })
            })
            .collect();
        all.sort_by(|a, b| a.name.cmp(&b.name));
        all.dedup_by(|a, b| a.id == b.id);
        all
    }
    let host = cpal::default_host();
    (
        host.input_devices().map_or_else(|_| Vec::new(), list),
        host.output_devices().map_or_else(|_| Vec::new(), list),
    )
}

/// The devices of this machine.
#[derive(Default)]
pub struct Machine {
    on: Option<On>,
}

struct On {
    wish: Wish,
    /// The devices' names, to see when others take their place.
    heard: Option<String>,
    played: Option<String>,
    gone: Gone,
    /// They run until they are dropped.
    _streams: [Option<Stream>; 2],
}

fn heard(host: &Host, wish: &Wish) -> Option<Device> {
    let named = wish.heard.as_deref().and_then(|id| {
        let id = id.parse().ok()?;
        host.device_by_id(&id).filter(DeviceTrait::supports_input)
    });
    named.or_else(|| host.default_input_device())
}

fn played(host: &Host, wish: &Wish) -> Option<Device> {
    let named = wish.played.as_deref().and_then(|id| {
        let id = id.parse().ok()?;
        host.device_by_id(&id).filter(DeviceTrait::supports_output)
    });
    named.or_else(|| host.default_output_device())
}

fn id(device: Option<&Device>) -> Option<String> {
    Some(device?.id().ok()?.to_string())
}

/// A device that only asks for patience goes on.
fn lost(gone: &Gone) -> impl FnMut(StreamError) + Send + 'static {
    let gone = gone.clone();
    move |error| {
        if !matches!(error, StreamError::BufferUnderrun) {
            gone.store(true, Ordering::Release);
        }
    }
}

/// The device's own form, in the smallest steps that are safe.
fn forms(of: &SupportedStreamConfig) -> Option<[StreamConfig; 2]> {
    let (rate, channels) = (of.sample_rate(), of.channels());
    if !(8_000..=384_000).contains(&rate) || !(1..=32).contains(&channels) {
        return None;
    }
    let own = of.config();
    let block = match of.buffer_size() {
        SupportedBufferSize::Range { min, max } => {
            BufferSize::Fixed((rate / BLOCKS).clamp(*min, (*max).max(*min)))
        }
        SupportedBufferSize::Unknown => BufferSize::Default,
    };
    let mut small = own.clone();
    small.buffer_size = block;
    Some([small, own])
}

fn hear<T>(device: &Device, form: &StreamConfig, to: &Arc<Heard>, gone: &Gone) -> Option<Stream>
where
    T: SizedSample + Send + 'static,
    f32: FromSample<T>,
{
    let to = to.clone();
    let channels = usize::from(form.channels);
    let share = 1.0 / f32::from(form.channels);
    let take = move |sound: &[T], _: &_| {
        to.take(sound.chunks_exact(channels).map(|frame| {
            let sum: f32 = frame.iter().map(|&one| f32::from_sample_(one)).sum();
            sum * share
        }));
    };
    device.build_input_stream(form, take, lost(gone), None).ok()
}

fn play<T>(device: &Device, form: &StreamConfig, from: &Arc<Played>, gone: &Gone) -> Option<Stream>
where
    T: SizedSample + FromSample<f32> + Send + 'static,
{
    let from = from.clone();
    let channels = usize::from(form.channels);
    let give = move |sound: &mut [T], _: &_| {
        let mut frames = sound.chunks_exact_mut(channels);
        from.give(frames.len(), |sample| {
            if let Some(frame) = frames.next() {
                frame.fill(T::from_sample_(sample));
            }
        });
    };
    device
        .build_output_stream(form, give, lost(gone), None)
        .ok()
}

/// Goes through what a device's samples can look like.
macro_rules! of_format {
    ($format:expr, $open:ident, $($with:expr),+) => {
        match $format {
            SampleFormat::F32 => $open::<f32>($($with),+),
            SampleFormat::I16 => $open::<i16>($($with),+),
            SampleFormat::I32 => $open::<i32>($($with),+),
            SampleFormat::U16 => $open::<u16>($($with),+),
            _ => None,
        }
    };
}

fn listen(device: &Device, gone: &Gone) -> Option<(Stream, Arc<Heard>)> {
    let own = device.default_input_config().ok()?;
    let to = Arc::new(Heard::new(own.sample_rate(), Instant::now()));
    forms(&own)?.iter().find_map(|form| {
        let stream = of_format!(own.sample_format(), hear, device, form, &to, gone)?;
        stream.play().ok()?;
        Some((stream, to.clone()))
    })
}

fn speak(device: &Device, gone: &Gone) -> Option<(Stream, Arc<Played>)> {
    let own = device.default_output_config().ok()?;
    let from = Arc::new(Played::new(own.sample_rate(), Instant::now()));
    forms(&own)?.iter().find_map(|form| {
        let stream = of_format!(own.sample_format(), play, device, form, &from, gone)?;
        stream.play().ok()?;
        Some((stream, from.clone()))
    })
}

impl Sound for Machine {
    fn open(&mut self, wish: &Wish) -> Devices {
        self.close();
        let host = cpal::default_host();
        let gone = Arc::new(AtomicBool::new(false));
        let (input, output) = (heard(&host, wish), played(&host, wish));
        let speaker = output.as_ref().and_then(|device| speak(device, &gone));
        let microphone = input.as_ref().and_then(|device| listen(device, &gone));
        let (heard_by, heard) = microphone.unzip();
        let (played_by, played) = speaker.unzip();
        self.on = Some(On {
            wish: wish.clone(),
            heard: id(input.as_ref()),
            played: id(output.as_ref()),
            gone,
            _streams: [heard_by, played_by],
        });
        Devices { heard, played }
    }

    fn stands(&mut self, wish: &Wish) -> bool {
        let Some(on) = &self.on else { return false };
        if on.wish != *wish || on.gone.load(Ordering::Acquire) {
            return false;
        }
        let host = cpal::default_host();
        id(heard(&host, wish).as_ref()) == on.heard && id(played(&host, wish).as_ref()) == on.played
    }

    fn close(&mut self) {
        self.on = None;
    }
}
