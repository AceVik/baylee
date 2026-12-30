//! Plane names identify the paintings for review. Only an Oracle ID
//! selects a plane and only a checked digest can become a file name.
use super::{Catalog, Error, Scene, from_hex, hex, take};
use std::collections::BTreeSet;

const MAX_PLANES: usize = 128;
const MAX_NAME: usize = 64;
const ID: usize = 36;
pub(super) const MAX_BYTES: usize = 1 + MAX_PLANES * (ID + 1 + MAX_NAME + 6 * 36);

/// The public files are served directly, without redirects. A browser
/// uses the same path on its own origin.
pub const PLANE_PATH: &str = "/play/assets/planes";
/// Native clients and the publication check use the same fixed origin.
pub const PLANE_ORIGIN: &str = "https://play.baylee.app";

/// Index in a plane's signed list of files.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Rendition {
    /// Desktop still.
    Poster,
    /// Desktop AVIF sequence.
    Av1,
    /// Desktop HEVC movie.
    Hevc,
    /// Low graphics and phone still.
    SmallPoster,
    /// Phone AVIF sequence.
    SmallAv1,
    /// Phone HEVC movie.
    SmallHevc,
}

impl Rendition {
    /// The order on the wire and in the reviewed table.
    pub const ALL: [Self; 6] = [
        Self::Poster,
        Self::Av1,
        Self::Hevc,
        Self::SmallPoster,
        Self::SmallAv1,
        Self::SmallHevc,
    ];

    /// Encoded byte ceiling, independent of the claimed length.
    #[must_use]
    pub const fn limit(self) -> u32 {
        match self {
            Self::Poster => 400_000,
            Self::Av1 => 4_000_000,
            Self::Hevc => 5_000_000,
            Self::SmallPoster => 150_000,
            Self::SmallAv1 => 1_000_000,
            Self::SmallHevc => 1_500_000,
        }
    }

    /// The exact rectangle a decoder must produce.
    #[must_use]
    pub const fn dimensions(self) -> (u32, u32) {
        match self {
            Self::Poster | Self::Av1 | Self::Hevc => (1920, 1080),
            Self::SmallPoster | Self::SmallAv1 | Self::SmallHevc => (1280, 720),
        }
    }

    /// No path component comes from a card name or the server.
    #[must_use]
    pub fn file_name(self, file: Scene) -> String {
        let suffix = if matches!(self, Self::Hevc | Self::SmallHevc) {
            "mp4"
        } else {
            "avif"
        };
        format!("{}.{suffix}", hex(&file.digest))
    }
}

/// All six renditions belong to the same painting.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Plane {
    /// Canonical Oracle ID in the card registry.
    pub oracle: String,
    /// English card name for review, never a path.
    pub name: String,
    /// One entry for each slot in [`Rendition::ALL`].
    pub files: [Scene; 6],
}

impl Plane {
    /// Exact byte length and digest required before decoding.
    #[must_use]
    pub fn file(&self, slot: Rendition) -> Scene {
        self.files[slot as usize]
    }

    /// Read the reviewed table. The first four columns remain the Oracle ID
    /// and three desktop digests. Six lengths follow the six digests.
    ///
    /// # Errors
    /// Rejects missing or extra fields, noncanonical values and invalid sets.
    pub fn parse(table: &str) -> Result<Vec<Self>, Error> {
        let mut planes = Vec::new();
        for row in table.lines() {
            if planes.len() == MAX_PLANES {
                return Err(Error::Plane);
            }
            let mut fields = row.split('\t');
            let oracle = fields.next().ok_or(Error::Plane)?.to_owned();
            let mut files = [Scene::EMPTY; 6];
            for file in &mut files {
                let text = fields.next().ok_or(Error::Plane)?;
                file.digest = from_hex(text)?;
                if hex(&file.digest) != text {
                    return Err(Error::Plane);
                }
            }
            for file in &mut files {
                let text = fields.next().ok_or(Error::Plane)?;
                file.length = text.parse().map_err(|_| Error::Plane)?;
                if file.length.to_string() != text {
                    return Err(Error::Plane);
                }
            }
            let name = fields.next().ok_or(Error::Plane)?.to_owned();
            if fields.next().is_some() {
                return Err(Error::Plane);
            }
            planes.push(Self {
                oracle,
                name,
                files,
            });
        }
        validate(&planes)?;
        Ok(planes)
    }

    fn read(input: &mut &[u8]) -> Result<Self, Error> {
        let oracle = String::from_utf8(take::<ID>(input)?.to_vec()).map_err(|_| Error::Plane)?;
        let [len] = take(input)?;
        let (name, rest) = input
            .split_at_checked(usize::from(len))
            .ok_or(Error::Format)?;
        let name = std::str::from_utf8(name)
            .map_err(|_| Error::Plane)?
            .to_owned();
        *input = rest;
        let mut files = [Scene::EMPTY; 6];
        for file in &mut files {
            *file = Scene::read(input)?;
        }
        Ok(Self {
            oracle,
            name,
            files,
        })
    }
}

impl Catalog {
    /// Look up the public face by the registry's Oracle ID.
    #[must_use]
    pub fn plane(&self, oracle: &str) -> Option<&Plane> {
        self.planes
            .binary_search_by(|p| p.oracle.as_str().cmp(oracle))
            .ok()
            .map(|i| &self.planes[i])
    }

    pub(super) fn validate_planes(&self) -> Result<(), Error> {
        if self.planes.is_empty() {
            return Ok(());
        }
        validate(&self.planes)?;
        for file in self.planes.iter().flat_map(|p| p.files) {
            if self.permits(&file.digest) || self.scenes.iter().any(|s| s.digest == file.digest) {
                return Err(Error::Plane);
            }
        }
        Ok(())
    }
}

fn validate(planes: &[Plane]) -> Result<(), Error> {
    if !(1..=MAX_PLANES).contains(&planes.len()) || !planes.is_sorted_by(|a, b| a.oracle < b.oracle)
    {
        return Err(Error::Plane);
    }
    let mut names = BTreeSet::new();
    let mut digests = BTreeSet::new();
    for p in planes {
        if p.oracle.len() != ID
            || !p.oracle.bytes().enumerate().all(|(i, b)| match i {
                8 | 13 | 18 | 23 => b == b'-',
                _ => matches!(b, b'0'..=b'9' | b'a'..=b'f'),
            })
            || p.oracle == "00000000-0000-0000-0000-000000000000"
            || !(1..=MAX_NAME).contains(&p.name.len())
            || p.name.trim() != p.name
            || p.name.chars().any(char::is_control)
            || !names.insert(&p.name)
        {
            return Err(Error::Plane);
        }
        for (slot, file) in Rendition::ALL.into_iter().zip(p.files) {
            if !(1..=slot.limit()).contains(&file.length)
                || file.digest == [0; 32]
                || !digests.insert(file.digest)
            {
                return Err(Error::Plane);
            }
        }
    }
    Ok(())
}

pub(super) fn read(input: &mut &[u8]) -> Result<Vec<Plane>, Error> {
    let [count] = take(input)?;
    if !(1..=MAX_PLANES).contains(&usize::from(count)) {
        return Err(Error::Plane);
    }
    (0..count).map(|_| Plane::read(input)).collect()
}

#[cfg(any(feature = "signing", test))]
pub(super) fn write(output: &mut Vec<u8>, planes: &[Plane]) -> Result<(), Error> {
    output.push(u8::try_from(planes.len()).map_err(|_| Error::Plane)?);
    for plane in planes {
        output.extend_from_slice(plane.oracle.as_bytes());
        output.push(u8::try_from(plane.name.len()).map_err(|_| Error::Plane)?);
        output.extend_from_slice(plane.name.as_bytes());
        for file in plane.files {
            file.write(output);
        }
    }
    Ok(())
}
