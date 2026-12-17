//! Restrict native decoders to the common hardware output contract.
//! An unsupported layout, colour space or AV1 profile stays on rav1d.

use crate::boxes::{children, full, needed, only};
use crate::{Error, Track};

pub(super) fn av1<'a>(bytes: &'a [u8], track: &Track) -> Result<&'a [u8], Error> {
    if !track.width.is_multiple_of(2) || !track.height.is_multiple_of(2) {
        return Err(Error::Unsupported("odd hardware dimensions"));
    }
    let mut body = bytes;
    for kind in [b"moov", b"trak", b"mdia", b"minf", b"stbl", b"stsd"] {
        body = needed(&children(body)?, kind, "missing AV1 table")?.body;
    }
    // Sequence::read has already verified the sole sample description.
    let descriptions = body.get(8..).ok_or(Error::Truncated("AV1 description"))?;
    let entry = needed(&children(descriptions)?, b"av01", "missing AV1 entry")?;
    let props = children(
        entry
            .body
            .get(78..)
            .ok_or(Error::Truncated("AV1 visual entry"))?,
    )?;
    let colour = if let Some(colr) = only(&props, b"colr")? {
        colr.body
    } else {
        // FFmpeg writes the primary item's colour in meta/iprp/ipco.
        // Accept this unambiguous single-item layout only.
        let meta = needed(&children(bytes)?, b"meta", "missing AVIF metadata")?;
        let (_, _, source) = full(meta.body)?;
        let iprp = needed(
            &children(source.rest())?,
            b"iprp",
            "missing item properties",
        )?;
        let items = children(iprp.body)?;
        let properties = needed(&items, b"ipco", "missing item property container")?;
        let association = needed(&items, b"ipma", "missing item property associations")?;
        let (version, flags, mut entries) = full(association.body)?;
        if version != 0 || flags != 0 || entries.u32("item count")? != 1 {
            return Err(Error::Unsupported("ambiguous AVIF colour properties"));
        }
        entries.skip(2, "item identifier")?;
        let count = usize::from(entries.take(1, "property count")?[0]);
        let indices = entries.take(count, "property indices")?;
        let atoms = children(properties.body)?;
        let colr = needed(&atoms, b"colr", "missing colour property")?;
        if !indices.iter().any(|i| {
            usize::from(i & 127)
                .checked_sub(1)
                .and_then(|n| atoms.get(n))
                .is_some_and(|atom| atom.kind == *b"colr")
        }) {
            return Err(Error::Unsupported("unassociated colour property"));
        }
        colr.body
    };
    // 1 = BT.709, 2 = unspecified. Require the matrix and limited range.
    if !matches!(
        colour,
        [b'n', b'c', b'l', b'x', 0, 1 | 2, 0, 1 | 2, 0, 1, 0]
    ) {
        return Err(Error::Unsupported("hardware colour conversion"));
    }
    let config = needed(&props, b"av1C", "missing decoder configuration")?.body;
    if !(4..=65_536).contains(&config.len())
        || config[0] != 0x81
        || config[1] >> 5 != 0
        || config[2] & 0x7c != 0x0c
    {
        return Err(Error::Unsupported("hardware AV1 profile"));
    }
    check_samples(bytes, track, &config[4..])?;
    Ok(config)
}

// OBU sizes in our low-overhead AV1 samples are explicit unsigned LEB128.
// Only bounded 32-bit sizes with no extension layers reach a platform API.
fn obu_size(bytes: &mut &[u8]) -> Result<usize, Error> {
    let mut n = 0u32;
    for shift in (0..32).step_by(7) {
        let (&byte, rest) = bytes
            .split_first()
            .ok_or(Error::Truncated("AV1 OBU size"))?;
        *bytes = rest;
        if shift == 28 && byte > 15 {
            break;
        }
        n |= u32::from(byte & 127) << shift;
        if byte & 128 == 0 {
            return Ok(n as usize);
        }
    }
    Err(Error::OutOfBounds("AV1 OBU size"))
}

fn check_packet(mut data: &[u8], track: &Track, header: &mut bool) -> Result<(), Error> {
    for _ in 0..256 {
        let Some((&tag, rest)) = data.split_first() else {
            return Ok(());
        };
        let start = data;
        if tag & 0x87 != 2 {
            return Err(Error::Unsupported("AV1 OBU flags"));
        }
        data = rest;
        let n = obu_size(&mut data)?;
        data = data.get(n..).ok_or(Error::Truncated("AV1 OBU"))?;
        if tag >> 3 == 1 {
            let packet = &start[..start.len() - data.len()];
            if packet.len() > 4096 {
                return Err(Error::OutOfBounds("AV1 sequence header"));
            }
            crate::dav1d::check_header(packet, track.width, track.height)?;
            *header = true;
        }
    }
    Err(Error::OutOfBounds("too many AV1 units"))
}

fn check_samples(bytes: &[u8], track: &Track, config: &[u8]) -> Result<(), Error> {
    let mut header = false;
    check_packet(config, track, &mut header)?;
    let mut end = 0;
    for sample in &track.samples {
        if sample.offset < end || sample.len == 0 {
            return Err(Error::Unsupported("overlapping or empty hardware samples"));
        }
        let packet = bytes
            .get(sample.offset..)
            .and_then(|b| b.get(..sample.len))
            .ok_or(Error::Truncated("AV1 sample"))?;
        end = sample.offset + sample.len;
        check_packet(packet, track, &mut header)?;
        if !header {
            return Err(Error::Unsupported("missing AV1 sequence header"));
        }
    }
    Ok(())
}
