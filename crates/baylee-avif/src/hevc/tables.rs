//! HEVC clocks, display order and byte ranges. Our MP4s have a single
//! complete edit and every byte in mdat belongs to the single video track.

use std::num::NonZeroU64;

use super::{fields, nal};
use crate::boxes::{Atom, children, full, needed, only};
use crate::{Bounds, Error, Sample, Track, sequence};

pub(super) fn track(
    trak: &[Atom<'_>],
    media: &[Atom<'_>],
    table: &[Atom<'_>],
    bounds: &Bounds,
) -> Result<Track, Error> {
    let (version, _, mut header) = full(needed(trak, b"tkhd", "track header")?.body)?;
    header.skip(8, "track dates")?;
    let id = header.u32("track id")?;
    header.skip(60, "track transform")?;
    let w = header.u32("track width")?;
    let h = header.u32("track height")?;
    let (width, height) = (w >> 16, h >> 16);
    if version != 0
        || id == 0
        || (w | h) & 0x1ffff != 0
        || !header.rest().is_empty()
        || !bounds.contains_frame(width, height)
        || bounds
            .exact_side
            .is_some_and(|side| width != side || height != side)
    {
        return Err(Error::OutOfBounds("HEVC track geometry"));
    }

    let mut media = fields(media, b"mdhd")?;
    media.skip(8, "media dates")?;
    let timescale = NonZeroU64::new(media.u32("media timescale")?.into())
        .ok_or(Error::Unsupported("zero media timescale"))?;
    let total_ticks = u64::from(media.u32("media duration")?);
    media.skip(4, "media language")?;
    let mut time = fields(table, b"stts")?;
    let entries = time.u32("time entries")?;
    let count = time.u32("samples")?;
    let step = u64::from(time.u32("frame duration")?);
    if !media.rest().is_empty()
        || !time.rest().is_empty()
        || entries != 1
        || !(2..=bounds.max_samples.min(Bounds::SHIPPED_LOOP.max_samples)).contains(&count)
        || step == 0
        || timescale.get() % step != 0
        || timescale.get() / step > 60
        || step * u64::from(count) != total_ticks
        || total_ticks * 1000 > timescale.get() * u64::from(bounds.max_duration_ms)
    {
        return Err(Error::OutOfBounds("HEVC sample count or cadence"));
    }
    let samples = (0..count)
        .map(|i| Sample {
            offset: 0,
            len: 0,
            start_ticks: u64::from(i) * step,
            duration_ticks: step,
        })
        .collect();
    Ok(Track {
        id,
        width,
        height,
        timescale,
        total_ticks,
        samples,
    })
}

/// The single edit removes the composition delay introduced by B frames.
/// No trim, dwell or speed change may shift one loop against its AVIF.
pub(super) fn edit(movie: &[Atom<'_>], trak: &[Atom<'_>], track: &Track) -> Result<u32, Error> {
    let mut mvhd = fields(movie, b"mvhd")?;
    mvhd.skip(8, "movie dates")?;
    let scale = u64::from(mvhd.u32("movie timescale")?);
    let duration = mvhd.u32("movie duration")?;
    let expected = (track.total_ticks * scale).div_ceil(track.timescale.get());
    if scale == 0 || u64::from(duration) != expected {
        return Err(Error::Unsupported("HEVC movie duration"));
    }
    let Some(edits) = only(trak, b"edts")? else {
        return Ok(0);
    };
    let mut edit = fields(&children(edits.body)?, b"elst")?;
    if edit.u32("edits")? != 1 || edit.u32("edit duration")? != duration {
        return Err(Error::Unsupported("expected one complete HEVC edit"));
    }
    let delay = edit.u32("composition delay")?;
    if delay > i32::MAX as u32 || edit.u32("edit rate")? != 1 << 16 || !edit.rest().is_empty() {
        return Err(Error::Unsupported("HEVC edit rate or delay"));
    }
    Ok(delay)
}

pub(super) fn presentation(
    table: &[Atom<'_>],
    track: &Track,
    delay: u32,
) -> Result<Vec<usize>, Error> {
    let count = track.samples.len();
    let Some(ctts) = only(table, b"ctts")? else {
        return if delay == 0 {
            Ok((0..count).collect())
        } else {
            Err(Error::Unsupported("unexplained edit delay"))
        };
    };
    let (version, flags, mut offsets) = full(ctts.body)?;
    let entries = offsets.u32("composition runs")? as usize;
    if version > 1 || flags != 0 || entries > count || offsets.rest().len() != entries * 8 {
        return Err(Error::Unsupported("HEVC composition table"));
    }
    let mut seen = vec![false; count];
    let mut order = Vec::with_capacity(count);
    let step = track.samples[0].duration_ticks as i64;
    for _ in 0..entries {
        let run = offsets.u32("composition run")? as usize;
        let delta = offsets.u32("composition offset")?;
        let delta = if version == 0 {
            i64::from(delta)
        } else {
            i64::from(delta as i32)
        };
        let shift = delta - i64::from(delay);
        if run == 0 || run > count - order.len() || shift % step != 0 || shift.abs() >= 16 * step {
            return Err(Error::OutOfBounds("HEVC reorder window"));
        }
        for _ in 0..run {
            let display = (order.len() as i64 + shift / step) as usize;
            if display >= count || seen[display] || (order.is_empty() && display != 0) {
                return Err(Error::Unsupported("HEVC display order"));
            }
            seen[display] = true;
            order.push(display);
        }
    }
    if order.len() != count {
        return Err(Error::Unsupported("incomplete HEVC display order"));
    }
    Ok(order)
}

/// Validate table lengths and references before reusing the generic MP4
/// expansions. Only the single hvc1 sample description may be referenced.
pub(super) fn locate(
    track: &mut Track,
    table: &[Atom<'_>],
    data: &[u8],
    base: usize,
    bounds: &Bounds,
) -> Result<(), Error> {
    let n = track.samples.len();
    let mut sync = fields(table, b"stss")?;
    if sync.u32("sync count")? != 1 || sync.u32("sync sample")? != 1 || !sync.rest().is_empty() {
        return Err(Error::Unsupported("expected one initial sync sample"));
    }
    let mut sizes = fields(table, b"stsz")?;
    let fixed = sizes.u32("fixed sample size")?;
    if sizes.u32("size count")? as usize != n
        || sizes.rest().len() != if fixed == 0 { n * 4 } else { 0 }
        || only(table, b"stz2")?.is_some()
        || only(table, b"co64")?.is_some()
    {
        return Err(Error::Unsupported("HEVC sample sizes or offsets"));
    }
    let mut chunks = fields(table, b"stco")?;
    let count = chunks.u32("chunk count")? as usize;
    let mut mapping = fields(table, b"stsc")?;
    let runs = mapping.u32("chunk runs")? as usize;
    if count > n
        || runs > count
        || chunks.rest().len() != count * 4
        || mapping.rest().len() != runs * 12
        || mapping
            .rest()
            .as_chunks::<12>()
            .0
            .iter()
            .any(|r| r[8..] != 1u32.to_be_bytes())
    {
        return Err(Error::Unsupported("HEVC chunk references"));
    }
    let sizes = sequence::sample_sizes(needed(table, b"stsz", "sizes")?.body, bounds)?;
    let offsets = sequence::chunk_offsets(needed(table, b"stco", "offsets")?.body, false, n)?;
    let per = sequence::samples_per_chunk(needed(table, b"stsc", "runs")?.body, count, n)?;
    let mut bytes = data;
    let mut i = 0;
    for (offset, run) in offsets.into_iter().zip(per) {
        if offset != (base + (data.len() - bytes.len())) as u64 {
            return Err(Error::Unsupported("HEVC chunk outside contiguous media"));
        }
        for _ in 0..run {
            let (unit, rest) = bytes
                .split_at_checked(sizes[i])
                .ok_or(Error::Truncated("HEVC sample"))?;
            nal::picture(unit, i == 0)?;
            track.samples[i].offset = base + (data.len() - bytes.len());
            track.samples[i].len = unit.len();
            bytes = rest;
            i += 1;
        }
    }
    if !bytes.is_empty() {
        return Err(Error::Unsupported("extra HEVC media data"));
    }
    Ok(())
}
