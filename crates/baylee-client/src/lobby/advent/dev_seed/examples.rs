//! Sleeves and playmats for published pictures, read from the directory
//! `BAYLEE_DEV_LOOKS` names (`data/looks/examples/`): the picker of an
//! offline deck, and the seats of an offline table. The directory's
//! `looks.json` says which picture each design is cut from, so a scene films
//! other designs by naming another directory. Nothing here is an item an
//! account can own, and nothing is approved for anything but this fixture.
use super::{Book, Item, Kind, Source, dev_reward};
use crate::event_cosmetics::MatchLooks;
use baylee_account::advent::{
    AssetMeta, AssetScope, Equipment, Finish, Text as ApiText, framing::MatFraming,
};
use bevy::{asset::RenderAssetUsages, prelude::*};
use serde::Deserialize;
use std::{
    fs,
    path::{Path, PathBuf},
};

/// The directory variable, and the file in it.
const DIRECTORY: &str = "BAYLEE_DEV_LOOKS";
const CATALOG: &str = "looks.json";
/// What a catalog may hold: one shelf of the picker's pages.
const MOST: usize = 24;
/// A catalog is a page of text, and a picture no larger than a 4K one.
const CATALOG_BYTES: u64 = 65_536;
const PICTURE_BYTES: u64 = 32 * 1024 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Catalog {
    /// Says what the designs are, for a reader of the file.
    #[serde(default, rename = "about")]
    _about: String,
    designs: Vec<Design>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Design {
    key: String,
    kind: Kind,
    #[serde(default = "standard")]
    finish: Finish,
    title: ApiText,
    /// Relative to the catalog.
    file: PathBuf,
    /// Left, top, width and height in the picture's own pixels; whole without.
    crop: Option<[u32; 4]>,
    mat_framing: Option<MatFraming>,
}

const fn standard() -> Finish {
    Finish::Standard
}

/// What one seat wears, by the catalog's keys. Nothing named is the
/// client's own sleeve and a bare mat.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(crate) struct Outfit {
    pub(crate) seat: u8,
    #[serde(default)]
    pub(crate) sleeve: Option<String>,
    #[serde(default)]
    pub(crate) playmat: Option<String>,
}

fn bounded(path: &Path, most: u64) -> Result<Vec<u8>, String> {
    let shown = path.display();
    let info = fs::metadata(path).map_err(|e| format!("{shown}: {e}"))?;
    if !info.is_file() || info.len() > most {
        return Err(format!("{shown}: no file of at most {most} bytes"));
    }
    fs::read(path).map_err(|e| format!("{shown}: {e}"))
}

impl Design {
    fn cut(&self, directory: &Path) -> Result<image::DynamicImage, String> {
        let path = directory.join(&self.file);
        let whole = image::load_from_memory(&bounded(&path, PICTURE_BYTES)?)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        let Some([x, y, w, h]) = self.crop else {
            return Ok(whole);
        };
        let inside = |at: u32, size: u32, all: u32| {
            size > 0 && at.checked_add(size).is_some_and(|end| end <= all)
        };
        if !inside(x, w, whole.width()) || !inside(y, h, whole.height()) {
            return Err(format!("{}: the crop leaves the picture", self.key));
        }
        Ok(whole.crop_imm(x, y, w, h))
    }

    /// The design as an owned item. Its number is its place in the catalog
    /// counted from two, the first item the offline picker looks for.
    fn item(&self, number: u8, size: (u32, u32)) -> Result<Item, String> {
        let side = |n: u32| u16::try_from(n).map_err(|_| format!("{}: too large", self.key));
        let mut item = dev_reward(
            number,
            &self.title.de,
            &self.title.en,
            self.kind,
            self.finish,
        );
        item.source = Source::Unknown;
        item.asset = AssetMeta {
            width: side(size.0)?,
            height: side(size.1)?,
            mat_framing: self.mat_framing,
            ..item.asset
        };
        Ok(item)
    }
}

fn designs(directory: &Path) -> Result<Vec<Design>, String> {
    let catalog: Catalog =
        serde_json::from_slice(&bounded(&directory.join(CATALOG), CATALOG_BYTES)?)
            .map_err(|e| format!("{CATALOG}: {e}"))?;
    if catalog.designs.is_empty() || catalog.designs.len() > MOST {
        return Err(format!("{CATALOG}: one to {MOST} designs"));
    }
    Ok(catalog.designs)
}

impl Book {
    /// Fills the offline inventory with the directory's designs and answers
    /// the look named by `sleeve` and `playmat`.
    pub(crate) fn seed_examples(
        &mut self,
        images: &mut Assets<Image>,
        sleeve: Option<&str>,
        playmat: Option<&str>,
    ) -> Result<Equipment, String> {
        let directory = std::env::var_os(DIRECTORY)
            .map(PathBuf::from)
            .filter(|dir| dir.is_absolute())
            .ok_or(format!("{DIRECTORY} names no absolute directory"))?;
        let designs = designs(&directory)?;
        let mut shelf = Vec::with_capacity(designs.len());
        for (number, design) in (2u8..).zip(&designs) {
            let cut = design.cut(&directory)?;
            let item = design.item(number, (cut.width(), cut.height()))?;
            shelf.push((design.key.clone(), item, cut));
        }
        *self = Self {
            dev_owner: true,
            ..default()
        };
        for (key, item, cut) in shelf {
            let handle = images.add(Image::from_dynamic(
                cut,
                true,
                RenderAssetUsages::RENDER_WORLD,
            ));
            self.media.insert_ready_for_test(
                AssetScope::Owned { item: item.id },
                item.asset,
                handle,
            );
            self.examples.push((key, item.id));
            self.inventory.push(item);
        }
        self.inventory_loaded = true;
        self.inventory_revision += 1;
        self.touch();
        Ok(Equipment {
            sleeve: self.named(Kind::Sleeve, sleeve)?.map(|item| item.id),
            playmat: self.named(Kind::Playmat, playmat)?.map(|item| item.id),
        })
    }

    fn named(&self, kind: Kind, key: Option<&str>) -> Result<Option<Item>, String> {
        let Some(key) = key else {
            return Ok(None);
        };
        self.examples
            .iter()
            .find(|(name, _)| name == key)
            .and_then(|(_, id)| self.inventory.iter().find(|i| i.id == *id))
            .filter(|item| item.kind == kind)
            .map(|item| Some(item.clone()))
            .ok_or(format!("no {} named {key}", kind.as_str()))
    }

    /// The looks of a whole offline table, through the same admission a
    /// match's looks take. Only after [`Self::seed_examples`].
    pub(crate) fn example_looks(&mut self, outfits: &[Outfit]) -> Result<MatchLooks, String> {
        let match_id = *uuid::Uuid::now_v7().as_bytes();
        let mut slots = Vec::new();
        for outfit in outfits {
            for (kind, key) in [
                (Kind::Sleeve, outfit.sleeve.as_deref()),
                (Kind::Playmat, outfit.playmat.as_deref()),
            ] {
                let Some(item) = self.named(kind, key)? else {
                    continue;
                };
                let picture = self
                    .image(item.id)
                    .cloned()
                    .ok_or("the design has no picture")?;
                slots.push((outfit.seat, kind, item.asset, picture));
            }
        }
        for (seat, kind, asset, picture) in &slots {
            self.media.insert_ready_for_test(
                AssetScope::Equipped {
                    match_id,
                    seat: *seat,
                    kind: *kind,
                },
                *asset,
                picture.clone(),
            );
        }
        self.touch();
        Ok(MatchLooks::participant(
            match_id,
            slots
                .into_iter()
                .map(|(seat, kind, asset, _)| (seat, kind, asset)),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The committed catalog names pictures that exist and crops that fit,
    /// and each kind has more than one design to choose from.
    #[test]
    fn the_committed_examples_are_cut_from_pictures_the_client_ships() {
        let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/looks/examples");
        let designs = designs(&directory).expect("the catalog");
        let shipped = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .canonicalize()
            .expect("the client's assets");
        for design in &designs {
            let file = directory.join(&design.file).canonicalize().expect("a file");
            assert!(file.starts_with(&shipped), "{} is not ours", design.key);
            let cut = design.cut(&directory).expect("a crop inside the picture");
            design
                .item(2, (cut.width(), cut.height()))
                .expect("a design's size");
        }
        for kind in [Kind::Sleeve, Kind::Playmat] {
            assert!(designs.iter().filter(|d| d.kind == kind).count() > 2);
        }
    }
}
