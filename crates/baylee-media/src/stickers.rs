//! An id names a signed, immutable rendition. Only the digest can select a file.
use super::{Catalog, Error, Scene, from_hex, take};
use std::collections::BTreeSet;

const MAX: usize = 256;
const PACK: usize = 32;
const WORD: usize = 48;
const TAGS: usize = 192;
pub(super) const MAX_BYTES: usize = 2 + MAX * (4 + 36 + 1 + 3 + PACK + WORD + TAGS);

/// A square transparent still or a 24 fps, repeating AVIF sequence.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Sticker {
    /// Stable nonzero number. Never recycle an id for a different drawing.
    pub id: u32,
    /// The first sticker of a pack is its cover.
    pub pack: String,
    /// Visible fallback on clients without this picture.
    pub word: String,
    /// Words to search, including translations.
    pub tags: String,
    /// One for a still. At most three seconds of animation.
    pub frames: u8,
    /// Exact encoded length and full-file digest.
    pub file: Scene,
}

fn good(s: &str, limit: usize) -> bool {
    !s.is_empty()
        && s.len() <= limit
        && s.trim() == s
        && !s.chars().any(|c| {
            c.is_control() || matches!(c,'['|']'|'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
        })
}

impl Sticker {
    /// Read the reviewed, tab-separated public inventory.
    ///
    /// # Errors
    /// Malformed, duplicate, oversized or noncanonical entries.
    pub fn parse(table: &str) -> Result<Vec<Self>, Error> {
        let mut rows = Vec::new();
        for row in table
            .lines()
            .filter(|s| !s.is_empty() && !s.starts_with('#'))
        {
            if rows.len() == MAX || row.len() > 512 {
                return Err(Error::Sticker);
            }
            let mut fields = row.split('\t');
            let mut next = || fields.next().ok_or(Error::Sticker);
            let id = next()?.parse().map_err(|_| Error::Sticker)?;
            let pack = next()?.to_owned();
            let word = next()?.to_owned();
            let tags = next()?.to_owned();
            let frames = next()?.parse().map_err(|_| Error::Sticker)?;
            let length = next()?.parse().map_err(|_| Error::Sticker)?;
            let hash = next()?;
            if hash.bytes().any(|b| b.is_ascii_uppercase()) || fields.next().is_some() {
                return Err(Error::Sticker);
            }
            rows.push(Self {
                id,
                pack,
                word,
                tags,
                frames,
                file: Scene {
                    length,
                    digest: from_hex(hash)?,
                },
            });
        }
        validate(&rows)?;
        Ok(rows)
    }
}

fn validate(rows: &[Sticker]) -> Result<(), Error> {
    if rows.len() > MAX || !rows.is_sorted_by(|a, b| a.id < b.id) {
        return Err(Error::Sticker);
    }
    let mut files = BTreeSet::new();
    for row in rows {
        if !(1..=0x00ff_ffff).contains(&row.id)
            || !good(&row.pack, PACK)
            || !good(&row.word, WORD)
            || !good(&row.tags, TAGS)
            || !(1..=72).contains(&row.frames)
            || !(1..=4_000_000).contains(&row.file.length)
            || row.file.digest == [0; 32]
            || !files.insert(row.file.digest)
        {
            return Err(Error::Sticker);
        }
    }
    Ok(())
}

impl Catalog {
    pub(super) fn validate_stickers(&self) -> Result<(), Error> {
        if self.stickers.is_empty() {
            return Ok(());
        }
        if self.planes.is_empty() {
            return Err(Error::Sticker);
        }
        validate(&self.stickers)?;
        for row in &self.stickers {
            let d = row.file.digest;
            if self.permits(&d)
                || self.scenes.iter().any(|s| s.digest == d)
                || self
                    .planes
                    .iter()
                    .flat_map(|p| p.files)
                    .any(|s| s.digest == d)
            {
                return Err(Error::Sticker);
            }
        }
        Ok(())
    }

    /// The same revision for readers of v2.
    #[must_use]
    pub fn without_stickers(&self) -> Self {
        Self {
            stickers: Vec::new(),
            ..self.clone()
        }
    }
}

fn field(input: &mut &[u8], limit: usize) -> Result<String, Error> {
    let [len] = take(input)?;
    if usize::from(len) > limit {
        return Err(Error::Sticker);
    }
    let (value, rest) = input
        .split_at_checked(usize::from(len))
        .ok_or(Error::Sticker)?;
    *input = rest;
    std::str::from_utf8(value)
        .map(str::to_owned)
        .map_err(|_| Error::Sticker)
}

pub(super) fn read(input: &mut &[u8]) -> Result<Vec<Sticker>, Error> {
    let n = usize::from(u16::from_be_bytes(take(input)?));
    if !(1..=MAX).contains(&n) {
        return Err(Error::Sticker);
    }
    (0..n)
        .map(|_| {
            Ok(Sticker {
                id: u32::from_be_bytes(take(input)?),
                pack: field(input, PACK)?,
                word: field(input, WORD)?,
                tags: field(input, TAGS)?,
                frames: take::<1>(input)?[0],
                file: Scene::read(input)?,
            })
        })
        .collect()
}

#[cfg(any(feature = "signing", test))]
pub(super) fn write(output: &mut Vec<u8>, rows: &[Sticker]) -> Result<(), Error> {
    let n = u16::try_from(rows.len()).map_err(|_| Error::Sticker)?;
    output.extend_from_slice(&n.to_be_bytes());
    for r in rows {
        output.extend_from_slice(&r.id.to_be_bytes());
        for s in [&r.pack, &r.word, &r.tags] {
            output.push(u8::try_from(s.len()).map_err(|_| Error::Sticker)?);
            output.extend_from_slice(s.as_bytes());
        }
        output.push(r.frames);
        r.file.write(output);
    }
    Ok(())
}
