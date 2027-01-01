//! The only place a press may open the input device. Its worker owns the
//! stream until release, cancellation, input failure or the sample limit.
use super::{Capture, Meter, codec};
use baylee_audio::recording::Recorder;
use rodio::cpal::{
    self, FromSample, SampleFormat, SizedSample, StreamConfig,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use std::sync::{Arc, Mutex, atomic::Ordering};
use std::time::Duration;

pub(super) const AVAILABLE: bool = true;

/// What the device has given and nobody has taken yet, one channel.
type Heard = Arc<Mutex<Vec<f32>>>;

fn stream<T: SizedSample + Send + 'static>(
    device: &cpal::Device,
    config: &StreamConfig,
    heard: Heard,
    control: &Arc<Capture>,
) -> Option<cpal::Stream>
where
    f32: FromSample<T>,
{
    let channels = usize::from(config.channels);
    let share = 1.0 / f32::from(config.channels);
    let fail = control.clone();
    let running = control.clone();
    device
        .build_input_stream(
            config,
            move |data: &[T], _| {
                if running.stopped() {
                    return;
                }
                // The other side only swaps the buffer out, so this wait is
                // shorter than a sample.
                let Ok(mut heard) = heard.lock() else {
                    return;
                };
                heard.extend(data.chunks_exact(channels).map(|frame| {
                    let sum: f32 = frame.iter().map(|&s| f32::from_sample_(s)).sum();
                    sum * share
                }));
            },
            move |_| fail.fail(),
            None,
        )
        .ok()
}

pub(super) fn record(control: &Arc<Capture>) -> Option<Vec<i16>> {
    if cfg!(test) || control.stopped() {
        return None;
    }
    let input = cpal::default_host().default_input_device()?;
    let supported = input.default_input_config().ok()?;
    let config = supported.config();
    if !(1..=32).contains(&config.channels)
        || !(8000..=384_000).contains(&config.sample_rate)
        || control.stopped()
    {
        return None;
    }
    let heard = Heard::default();
    let mic = match supported.sample_format() {
        SampleFormat::F32 => stream::<f32>(&input, &config, heard.clone(), control),
        SampleFormat::I16 => stream::<i16>(&input, &config, heard.clone(), control),
        SampleFormat::I32 => stream::<i32>(&input, &config, heard.clone(), control),
        SampleFormat::U16 => stream::<u16>(&input, &config, heard.clone(), control),
        _ => None,
    }?;
    if control.stopped() {
        return None;
    }
    mic.play().ok()?;
    let mut recorder = Recorder::new(config.sample_rate, codec::MAX_SAMPLES);
    let mut part = vec![];
    let mut shown = 0;
    loop {
        let stopped = control.stopped();
        if !stopped {
            std::thread::park_timeout(Duration::from_millis(33));
        }
        std::mem::swap(&mut *heard.lock().ok()?, &mut part);
        recorder.push(&part);
        part.clear();
        let sound = recorder.sound();
        if let Some(new) = sound.get(shown..).filter(|new| !new.is_empty()) {
            let new: Vec<i16> = new.iter().copied().map(whole).collect();
            let mut view = control.view.lock().ok()?;
            let Meter { ms, levels } = &mut *view;
            *ms = codec::millis(sound.len());
            levels.rotate_left(1);
            levels[codec::BARS - 1] = codec::bar(&new);
            shown = sound.len();
        }
        if stopped || recorder.full() {
            break;
        }
    }
    drop(mic);
    if control.failed.load(Ordering::Acquire) {
        return None;
    }
    let sound: Vec<i16> = recorder.finish().into_iter().map(whole).collect();
    (!sound.is_empty()).then_some(sound)
}

/// A sample as the number a file holds.
fn whole(sample: f32) -> i16 {
    #[allow(
        clippy::cast_possible_truncation,
        reason = "the cast holds it in its range"
    )]
    let whole = (sample * 32_767.0).round() as i16;
    whole
}
