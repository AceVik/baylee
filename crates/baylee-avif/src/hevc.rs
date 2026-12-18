//! The single-track, fast-start hvc1 files used for alternate artwork.
//! This accepts a deliberately small subset of ISO/IEC 14496-12 and -15.
//! The decoder never sees a container, external references or sample offsets.

mod nal;
mod tables;
#[cfg(test)]
mod tests;

use crate::boxes::{Atom, Cursor, children, full, needed, only};
use crate::{Bounds, Error, Track};

/// A checked HEVC loop. All sample offsets refer to the original input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hevc {
    /// The frame size, constant clock and access units in decode order.
    pub track: Track,
    /// Validated fixed part of `hvcC`, up to but excluding `numOfArrays`.
    pub configuration: [u8; 22],
    /// VPS, SPS and PPS including each NAL header, without length prefixes.
    pub parameter_sets: [Vec<u8>; 3],
    /// For each decode index, its display index. Each appears exactly once.
    pub presentation: Vec<usize>,
}

impl Hevc {
    /// Read a single closed GOP of progressive 8-bit 4:2:0 BT.709 video.
    ///
    /// # Errors
    ///
    /// Unsupported encodes and invalid lengths, timing, parameters or sample
    /// offsets are rejected before creating a hardware decoder.
    pub fn read(bytes: &[u8], bounds: &Bounds) -> Result<Self, Error> {
        if bytes.len() > bounds.max_bytes {
            return Err(Error::TooLarge(bytes.len()));
        }
        let top = children(bytes)?;
        // mdat must occupy the rest of the file. The subtraction therefore
        // finds its true payload offset, even with an extended-size header.
        let data = needed(&top, b"mdat", "no media data")?.body;
        if !needed(&top, b"ftyp", "no file type")?
            .body
            .starts_with(b"isom")
            || top.last().is_none_or(|a| &a.kind != b"mdat")
            || top
                .iter()
                .any(|a| !matches!(&a.kind, b"ftyp" | b"moov" | b"mdat" | b"free"))
        {
            return Err(Error::Unsupported("expected a fast-start MP4"));
        }
        let movie = children(needed(&top, b"moov", "no movie")?.body)?;
        if only(&movie, b"mvex")?.is_some() {
            return Err(Error::Unsupported("fragmented HEVC"));
        }
        let trak = children(needed(&movie, b"trak", "no track")?.body)?;
        let media = children(needed(&trak, b"mdia", "no media")?.body)?;
        let mut handler = fields(&media, b"hdlr")?;
        handler.skip(4, "handler")?;
        if handler.take(4, "handler type")? != b"vide" {
            return Err(Error::Unsupported("expected video only"));
        }
        let info = children(needed(&media, b"minf", "no media info")?.body)?;
        let references = children(needed(&info, b"dinf", "no data information")?.body)?;
        let mut reference = fields(&references, b"dref")?;
        // A self-contained URL entry is the flag word 1 and no URL.
        if reference.u32("data references")? != 1 || reference.rest() != b"\0\0\0\x0curl \0\0\0\x01"
        {
            return Err(Error::Unsupported("external HEVC data reference"));
        }
        let table = children(needed(&info, b"stbl", "no sample table")?.body)?;
        let mut track = tables::track(&trak, &media, &table, bounds)?;
        let delay = tables::edit(&movie, &trak, &track)?;
        let presentation = tables::presentation(&table, &track, delay)?;
        let body = description(&table, &track)?;
        let parameter_sets = nal::parameters(body, &track, bounds)?;
        let mut configuration = [0; 22];
        configuration.copy_from_slice(&body[..22]); // parameters checked all 23 bytes.
        tables::locate(&mut track, &table, data, bytes.len() - data.len(), bounds)?;
        Ok(Self {
            track,
            configuration,
            parameter_sets,
            presentation,
        })
    }
}

#[allow(clippy::trivially_copy_pass_by_ref)] // FourCCs are written b"stts"
fn fields<'a>(atoms: &[Atom<'a>], kind: &[u8; 4]) -> Result<Cursor<'a>, Error> {
    let (version, flags, at) = full(needed(atoms, kind, "missing HEVC table")?.body)?;
    if version != 0 || flags != 0 {
        return Err(Error::Unsupported("HEVC table version or flags"));
    }
    Ok(at)
}

fn description<'a>(table: &[Atom<'a>], track: &Track) -> Result<&'a [u8], Error> {
    let mut at = fields(table, b"stsd")?;
    if at.u32("sample descriptions")? != 1 {
        return Err(Error::Unsupported("expected one sample description"));
    }
    let entries = children(at.rest())?;
    let [entry] = entries.as_slice() else {
        return Err(Error::Unsupported("ambiguous sample description"));
    };
    let mut at = Cursor::new(entry.body);
    at.skip(6, "sample entry")?;
    if &entry.kind != b"hvc1" || at.u16("data reference")? != 1 {
        return Err(Error::Unsupported("expected hvc1"));
    }
    at.skip(16, "visual sample entry")?;
    if u32::from(at.u16("width")?) != track.width || u32::from(at.u16("height")?) != track.height {
        return Err(Error::Unsupported("HEVC track and sample sizes disagree"));
    }
    at.skip(50, "visual sample entry")?;
    let extensions = children(at.rest())?;
    if only(&extensions, b"colr")?.is_some_and(|a| a.body != b"nclx\0\x01\0\x01\0\x01\0")
        || only(&extensions, b"fiel")?.is_some_and(|a| a.body != [1, 0])
    {
        return Err(Error::Unsupported("expected progressive limited BT.709"));
    }
    Ok(needed(&extensions, b"hvcC", "no HEVC parameters")?.body)
}
