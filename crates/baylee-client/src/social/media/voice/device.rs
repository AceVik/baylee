//! The only place a press may open the input device. Its worker owns the
//! stream until release, cancellation, input failure or the sample limit.
use super::{Capture, Meter, codec};
use rodio::cpal::{
    self, FromSample, SampleFormat, SizedSample, StreamConfig,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use std::sync::{Arc, Mutex, atomic::Ordering};
use std::time::Duration;

pub(super) const AVAILABLE: bool = true;

struct Input {
    rate: u32,
    phase: u32,
    sum: i64,
    count: i64,
    pcm: Vec<i16>,
}

impl Input {
    fn push(&mut self, mono: i32) {
        self.sum += i64::from(mono);
        self.count += 1;
        self.phase += codec::RATE;
        if self.phase < self.rate {
            return;
        }
        while self.phase >= self.rate && self.pcm.len() < codec::MAX_SAMPLES {
            self.phase -= self.rate;
            self.pcm
                .push(i16::try_from(self.sum / self.count).unwrap_or_default());
        }
        self.sum = 0;
        self.count = 0;
    }
}

fn stream<T: SizedSample + Send + 'static>(
    device: &cpal::Device,
    config: &StreamConfig,
    samples: Arc<Mutex<Input>>,
    control: &Arc<Capture>,
) -> Option<cpal::Stream>
where
    i16: FromSample<T>,
{
    let channels = usize::from(config.channels);
    let fail = control.clone();
    let running = control.clone();
    device
        .build_input_stream(
            config,
            move |data: &[T], _| {
                if running.stopped() {
                    return;
                }
                let Ok(mut input) = samples.try_lock() else {
                    return;
                };
                for frame in data.chunks_exact(channels) {
                    let sum: i32 = frame.iter().map(|&s| i32::from(i16::from_sample_(s))).sum();
                    input.push(sum / i32::from(u16::try_from(channels).unwrap_or(1)));
                    if input.pcm.len() == codec::MAX_SAMPLES {
                        running.stop.store(true, Ordering::Release);
                        break;
                    }
                }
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
    let samples = Arc::new(Mutex::new(Input {
        rate: config.sample_rate,
        phase: 0,
        sum: 0,
        count: 0,
        pcm: Vec::with_capacity(codec::MAX_SAMPLES),
    }));
    let mic = match supported.sample_format() {
        SampleFormat::F32 => stream::<f32>(&input, &config, samples.clone(), control),
        SampleFormat::I16 => stream::<i16>(&input, &config, samples.clone(), control),
        SampleFormat::I32 => stream::<i32>(&input, &config, samples.clone(), control),
        SampleFormat::U16 => stream::<u16>(&input, &config, samples.clone(), control),
        _ => None,
    }?;
    if control.stopped() {
        return None;
    }
    mic.play().ok()?;
    let mut previous = 0;
    while !control.stopped() {
        std::thread::park_timeout(Duration::from_millis(50));
        let input = samples.lock().ok()?;
        let n = input.pcm.len();
        if previous != n {
            let peak = input.pcm[previous..]
                .iter()
                .map(|s| s.unsigned_abs())
                .max()
                .unwrap_or_default();
            let mut view = control.view.lock().ok()?;
            let Meter { ms, levels } = &mut *view;
            *ms = u32::try_from(n).ok()?.div_ceil(24);
            levels.rotate_left(1);
            levels[codec::BARS - 1] = u8::try_from(peak >> 7).unwrap_or(255);
            previous = n;
        }
    }
    drop(mic);
    let mut input = samples.lock().ok()?;
    if control.failed.load(Ordering::Acquire) || input.pcm.is_empty() {
        return None;
    }
    Some(std::mem::take(&mut input.pcm))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_second_at_common_device_rates() {
        for rate in [16_000, 24_000, 44_100, 48_000, 96_000] {
            let mut input = Input {
                rate,
                phase: 0,
                sum: 0,
                count: 0,
                pcm: vec![],
            };
            for _ in 0..rate {
                input.push(-123);
            }
            assert_eq!(input.pcm, vec![-123; 24_000]);
        }
    }
}
