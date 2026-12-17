//! `MediaCodec` consumes one access unit per input. The AVIF input is
//! already low-overhead AV1; hvc1 needs Annex B start codes instead of
//! big-endian lengths. One bounded compressed copy serves every pass.
use super::{Attempt, Failed};
use crate::{Bounds, Error, Track};
use std::ops::Range;

const START: [u8; 4] = [0, 0, 0, 1];
#[cfg(target_os = "android")]
pub(super) const MAX_CONFIG: usize = 256 * 1024;
const INVALID: Error = Error::Decode("invalid Android access unit");

pub(super) fn parameter_sets(sets: &[Vec<u8>; 3]) -> Result<Vec<u8>, Error> {
    let mut config = Vec::new();
    for nal in sets {
        if nal.len() < 2 || nal.len() > u16::MAX as usize {
            return Err(INVALID);
        }
        config.extend_from_slice(&START);
        config.extend_from_slice(nal);
    }
    Ok(config)
}

fn annex_b(mut bytes: &mut [u8]) -> Result<(), Error> {
    while !bytes.is_empty() {
        let (header, tail) = bytes.split_at_mut_checked(4).ok_or(INVALID)?;
        let length = u32::from_be_bytes(header[..].try_into().map_err(|_| INVALID)?) as usize;
        if length < 2 {
            return Err(INVALID);
        }
        header.copy_from_slice(&START);
        bytes = tail.get_mut(length..).ok_or(INVALID)?;
    }
    Ok(())
}

pub(super) struct Packet<'a> {
    pub bytes: &'a [u8],
    pub pts: i64,
    pub sync: bool,
}

struct Unit {
    range: Range<usize>,
    presentation: usize,
    time_us: u64,
}

pub(super) struct Packets {
    bytes: Vec<u8>,
    units: Vec<Unit>,
    period_us: u64,
}

impl Packets {
    pub(super) fn new(bytes: &[u8], track: &Track, order: Option<&[usize]>) -> Result<Self, Error> {
        let count = track.samples.len();
        if bytes.len() > Bounds::SHIPPED_LOOP.max_bytes
            || count == 0
            || count > Bounds::SHIPPED_LOOP.max_samples as usize
            || order.is_some_and(|o| o.len() != count)
        {
            return Err(INVALID);
        }
        let mut data = Vec::with_capacity(bytes.len());
        let mut units = Vec::with_capacity(count);
        for (index, sample) in track.samples.iter().enumerate() {
            let at = data.len();
            if sample.len == 0 || sample.len > bytes.len() - at {
                return Err(INVALID);
            }
            let coded = bytes
                .get(sample.offset..)
                .and_then(|b| b.get(..sample.len))
                .ok_or(INVALID)?;
            data.extend_from_slice(coded);
            if order.is_some() {
                annex_b(&mut data[at..])?;
            }
            let presentation = order.map_or(index, |o| o[index]);
            if presentation >= count {
                return Err(INVALID);
            }
            units.push(Unit {
                range: at..data.len(),
                presentation,
                time_us: sample.start_ns(track.timescale) / 1000,
            });
        }
        Ok(Self {
            bytes: data,
            units,
            period_us: track.duration_ns() / 1000,
        })
    }

    fn pts(&self, pass: u64, index: usize) -> Attempt<i64> {
        pass.checked_mul(self.period_us)
            .and_then(|base| base.checked_add(self.units[index].time_us))
            .and_then(|time| i64::try_from(time).ok())
            .ok_or(Failed)
    }

    pub(super) fn time(&self, ordinal: u64) -> Result<i64, Error> {
        let count = self.units.len() as u64;
        self.pts(ordinal / count, (ordinal % count) as usize)
            .map_err(|_| INVALID)
    }

    pub(super) fn get(&self, ordinal: u64) -> Attempt<Packet<'_>> {
        let count = self.units.len() as u64;
        let index = (ordinal % count) as usize;
        let unit = &self.units[index];
        Ok(Packet {
            bytes: &self.bytes[unit.range.clone()],
            pts: self.pts(ordinal / count, unit.presentation)?,
            sync: index == 0,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Sample;

    #[test]
    fn real_hvc1_samples_keep_their_reordered_timestamps() {
        let bytes = include_bytes!("../../tests/fixtures/reordered.mp4");
        let video = crate::Hevc::read(bytes, &Bounds::SHIPPED_LOOP).unwrap();
        let packets = Packets::new(bytes, &video.track, Some(&video.presentation)).unwrap();
        for i in 0..24 {
            let packet = packets.get(i).unwrap();
            let display = video.presentation[(i % 8) as usize] as u64;
            assert_eq!(packet.pts, packets.time(8 * (i / 8) + display).unwrap());
            assert_eq!(&packet.bytes[..4], &START);
            assert_eq!(packet.sync, i % 8 == 0);
        }
    }

    #[test]
    fn headers_stay_out_of_picture_bytes_and_bad_lengths_are_refused() {
        let mut data = [0, 0, 0, 2, 7, 8, 0, 0, 0, 3, 1, 2, 3];
        annex_b(&mut data).unwrap();
        assert_eq!(data, [0, 0, 0, 1, 7, 8, 0, 0, 0, 1, 1, 2, 3]);
        for len in [0_u32, 1, 3, u32::MAX] {
            let mut nal = [0; 6];
            nal[..4].copy_from_slice(&len.to_be_bytes());
            assert!(annex_b(&mut nal).is_err());
        }
        assert!(annex_b(&mut data[..3]).is_err());
        assert_eq!(
            parameter_sets(&[vec![1, 2], vec![3, 4], vec![5, 6]]).unwrap(),
            [0, 0, 0, 1, 1, 2, 0, 0, 0, 1, 3, 4, 0, 0, 0, 1, 5, 6]
        );
    }

    #[test]
    fn presentation_order_crosses_the_wrap_without_flushing() {
        let input = [0, 0, 0, 2, 9, 10].repeat(3);
        let mut track = Track {
            id: 1,
            width: 1280,
            height: 720,
            timescale: 30.try_into().unwrap(),
            total_ticks: 3,
            samples: (0..3)
                .map(|i| Sample {
                    offset: i * 6,
                    len: 6,
                    start_ticks: i as u64,
                    duration_ticks: 1,
                })
                .collect(),
        };
        let units = Packets::new(&input, &track, Some(&[0, 2, 1])).unwrap();
        for (i, pts) in [0, 66_666, 33_333, 100_000, 166_666, 133_333]
            .into_iter()
            .enumerate()
        {
            let packet = units.get(i as u64).unwrap();
            assert_eq!(packet.pts, pts);
            assert_eq!(packet.sync, i % 3 == 0);
            assert_eq!(packet.bytes, [0, 0, 0, 1, 9, 10]);
        }
        let av1 = Packets::new(&input, &track, None).unwrap();
        assert_eq!(av1.get(1).unwrap().bytes, &input[..6]);
        assert_eq!(av1.get(4).unwrap().pts, units.time(4).unwrap());
        assert!(Packets::new(&input, &track, Some(&[0, 2, 3])).is_err());
        track.samples[1].offset = usize::MAX;
        assert!(Packets::new(&input, &track, None).is_err());
    }
}
