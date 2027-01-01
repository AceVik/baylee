//! Signed sticker renditions. Both platform decoders accept the same
//! transparent still profile and the same two-track animated profile.
use crate::{
    Bounds, Error, Sequence,
    boxes::{children, full, needed, only},
};

/// Hard limits applied before a decoder sees the file.
pub const BOUNDS: Bounds = Bounds {
    max_bytes: 4_000_000,
    max_side: 512,
    pixel_limit: 512 * 512,
    max_samples: 72,
    max_duration_ms: 3000,
    exact_side: Some(512),
};

/// Require two aligned 512-square tracks, repeating at exactly 24 fps.
///
/// # Errors
/// Returns an error on a malformed file or an unauthorised animation layout.
pub fn check(bytes: &[u8], frames: u8) -> Result<(), Error> {
    if frames == 1 {
        return still(bytes).map(|_| ());
    }
    if !(2..=72).contains(&frames) {
        return Err(Error::OutOfBounds("sticker frame count"));
    }
    let s = Sequence::read(bytes, &BOUNDS)?;
    let c = &s.colour;
    if !s.repeats
        || s.alpha.is_none()
        || c.samples.len() != usize::from(frames)
        || c.samples
            .iter()
            .any(|sample| sample.duration_ticks.checked_mul(24) != Some(c.timescale.get()))
    {
        return Err(Error::Unsupported("sticker timing or transparency"));
    }
    Ok(())
}

/// Two local AV1 items with one 32-bit extent each. Accept only the simple
/// ungridded layout. The auxiliary reference identifies the alpha sample.
pub(crate) fn still(bytes: &[u8]) -> Result<(&[u8], &[u8]), Error> {
    let bad = || Error::Unsupported("sticker still");
    if bytes.len() > BOUNDS.max_bytes {
        return Err(bad());
    }
    let top = children(bytes)?;
    if !needed(&top, b"ftyp", "brand")?.body.starts_with(b"avif") || only(&top, b"moov")?.is_some()
    {
        return Err(bad());
    }
    let (_, _, meta) = full(needed(&top, b"meta", "metadata")?.body)?;
    let items = children(meta.rest())?;
    let (_, _, mut primary) = full(needed(&items, b"pitm", "primary")?.body)?;
    let colour = primary.u16("primary id")?;
    let (version, _, refs) = full(needed(&items, b"iref", "references")?.body)?;
    let links = children(refs.rest())?;
    let mut alpha = crate::boxes::Cursor::new(needed(&links, b"auxl", "auxiliary")?.body);
    let matte = alpha.u16("alpha id")?;
    if version != 0 || matte == colour || alpha.u16("count")? != 1 || alpha.u16("target")? != colour
    {
        return Err(bad());
    }
    let props = children(needed(&items, b"iprp", "properties")?.body)?;
    let fields = children(needed(&props, b"ipco", "container")?.body)?;
    needed(&fields, b"auxC", "alpha")?;
    if !fields.iter().any(|a| &a.kind == b"ispe") {
        return Err(bad());
    }
    for size in fields.iter().filter(|a| &a.kind == b"ispe") {
        let (_, _, mut size) = full(size.body)?;
        if (size.u32("width")?, size.u32("height")?) != (512, 512) {
            return Err(bad());
        }
    }
    let (version, _, mut offsets) = full(needed(&items, b"iloc", "locations")?.body)?;
    if version != 0 || offsets.u16("layout")? != 0x4400 || offsets.u16("count")? != 2 {
        return Err(bad());
    }
    let data = needed(&top, b"mdat", "picture")?.body;
    let mut project = || {
        let id = offsets.u16("id")?;
        if offsets.u16("source")? != 0 || offsets.u16("extents")? != 1 {
            return Err(bad());
        }
        let at = usize::try_from(offsets.u32("offset")?).map_err(|_| bad())?;
        let n = usize::try_from(offsets.u32("length")?).map_err(|_| bad())?;
        let payload = bytes
            .get(at..at.checked_add(n).ok_or_else(bad)?)
            .ok_or_else(bad)?;
        if payload.is_empty()
            || payload.as_ptr_range().start < data.as_ptr_range().start
            || payload.as_ptr_range().end > data.as_ptr_range().end
        {
            return Err(bad());
        }
        Ok((id, payload))
    };
    let (a, x) = project()?;
    let (b, y) = project()?;
    if (a, b) == (colour, matte) {
        Ok((x, y))
    } else if (a, b) == (matte, colour) {
        Ok((y, x))
    } else {
        Err(bad())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_missing_or_excessive_sticker_data() {
        for n in [0, 1, 2, 72, 73, 255] {
            assert!(check(&[], n).is_err());
            assert!(check(&[0; 32], n).is_err());
        }
        assert!(check(&vec![1; BOUNDS.max_bytes + 1], 1).is_err());
    }
}
