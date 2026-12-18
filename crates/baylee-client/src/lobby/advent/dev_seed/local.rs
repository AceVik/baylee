//! Preview two locally supplied still or motion designs under the gallery's synthetic
//! identities. The caller cannot select a file via dev-control.
use super::{Book, Finish, Item, Kind, PLAYMAT, SLEEVE, Source, dev_reward};
use crate::event_cosmetics::MatchLooks;
use baylee_account::advent::{AssetScope, MAX_ART_BYTES};
use bevy::prelude::*;
use image::{ImageDecoder, codecs::webp::WebPDecoder};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Cursor, Read},
    path::{Path, PathBuf},
};

struct Design {
    item: Item,
    poster: Image,
    bytes: Vec<u8>,
}

fn read(directory: &Path, kind: Kind) -> Option<Design> {
    let (name, (door, de, en)) = match kind {
        Kind::Sleeve => ("Sleeve.webp", SLEEVE),
        Kind::Playmat => ("Spielmatte.webp", PLAYMAT),
    };
    let path = directory.join(name);
    let info = fs::symlink_metadata(&path).ok()?;
    if !info.is_file() || info.len() > u64::from(MAX_ART_BYTES) {
        return None;
    }
    let mut bytes = Vec::new();
    fs::File::open(path)
        .ok()?
        .take(u64::from(MAX_ART_BYTES) + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() as u64 != info.len() {
        return None;
    }
    let digest = Sha256::digest(&bytes).into();
    if !crate::media::approved(&digest) {
        return None;
    }
    // Let the production decoder and playback scheduler choose between
    // a poster and a loop. The recording test checks actual pixel changes.
    let (width, height) = WebPDecoder::new(Cursor::new(&bytes)).ok()?.dimensions();
    let mut item = dev_reward(
        door,
        de,
        en,
        kind,
        match kind {
            Kind::Sleeve => Finish::Special,
            Kind::Playmat => Finish::Finale,
        },
    );
    item.source = Source::Unknown;
    item.asset.digest = digest;
    let manifest = directory.join("catalog.json");
    if let Ok(info) = fs::symlink_metadata(&manifest) {
        if !info.is_file() || info.len() > 65_536 {
            return None;
        }
        let reader = fs::File::open(manifest).ok()?.take(65_536);
        let catalog: serde_json::Value = serde_json::from_reader(reader).ok()?;
        let entry = &catalog[if kind == Kind::Sleeve {
            "sleeve"
        } else {
            "playmat"
        }];
        let hex = entry["sha256"].as_str()?.as_bytes();
        let alphabet = b"0123456789abcdef";
        if entry["path"].as_str()? != name
            || hex.len() != 64
            || !hex
                .as_chunks::<2>()
                .0
                .iter()
                .zip(item.asset.digest)
                .all(|(pair, byte)| {
                    *pair
                        == [
                            alphabet[usize::from(byte >> 4)],
                            alphabet[usize::from(byte & 15)],
                        ]
                })
        {
            return None;
        }
        item.title = serde_json::from_value(entry["title"].clone()).ok()?;
        if let Some(value) = entry.get("mat_framing") {
            if kind != Kind::Playmat {
                return None;
            }
            let guide: baylee_account::advent::framing::MatFraming =
                serde_json::from_value(value.clone()).ok()?;
            guide.validate().ok()?;
            item.asset.mat_framing = Some(guide);
        }
    }
    item.asset.width = width.try_into().ok()?;
    item.asset.height = height.try_into().ok()?;
    item.asset.size = bytes.len().try_into().ok()?;
    let poster = super::super::assets::decode(&bytes, item.asset).ok()?;
    Some(Design {
        item,
        poster,
        bytes,
    })
}

impl Book {
    /// Detect actual changing pixels, independently of any animation on
    /// the surrounding card or background. Only the two offline designs
    /// have probes; the harness cannot name arbitrary images.
    pub(crate) fn local_frames(&self, images: &Assets<Image>) -> Option<[u64; 2]> {
        if self.inventory.len() != 2 {
            return None;
        }
        let frame = |door| {
            let item = self.dev_prize(door)?;
            let id = self.image(item.id)?.id();
            Some(self.media.local_frame(id, images.get(id)?.data.as_deref()?))
        };
        Some([frame(SLEEVE.0)?, frame(PLAYMAT.0)?])
    }

    /// Validate both files before replacing the isolated gallery.
    pub(crate) fn seed_local_gallery(
        &mut self,
        images: &mut Assets<Image>,
    ) -> Result<(), &'static str> {
        let directory = std::env::var_os("BAYLEE_E2E_COSMETICS")
            .map(PathBuf::from)
            .filter(|dir| dir.is_absolute())
            .ok_or("local gallery disabled")?;
        let designs = [
            read(&directory, Kind::Sleeve).ok_or("missing or invalid local sleeve")?,
            read(&directory, Kind::Playmat).ok_or("missing or invalid local playmat")?,
        ];
        *self = Self {
            dev_owner: true,
            ..default()
        };
        for Design {
            item,
            poster,
            bytes,
        } in designs
        {
            let handle = images.add(poster);
            self.media.insert_from_webp(
                AssetScope::Owned { item: item.id },
                item.asset,
                handle.clone(),
                &bytes,
            );
            self.media.probe_uploads(handle.id());
            self.inventory.push(item);
        }
        self.inventory_loaded = true;
        self.inventory_revision += 1;
        self.touch();
        Ok(())
    }

    /// The offline puzzle borrows the exact same animated handles as the
    /// gallery. Match scope and cleanup still go through normal admission.
    pub(crate) fn local_puzzle_looks(&mut self, player: u8, opponent: u8) -> Option<MatchLooks> {
        if self.inventory.len() != 2 {
            return None;
        }
        let sleeve = self.dev_prize(SLEEVE.0)?;
        let mat = self.dev_prize(PLAYMAT.0)?;
        let sleeve_image = self.image(sleeve.id)?.clone();
        let mat_image = self.image(mat.id)?.clone();
        let match_id = *uuid::Uuid::now_v7().as_bytes();
        let slots = [
            (player, Kind::Sleeve, sleeve.asset),
            (opponent, Kind::Sleeve, sleeve.asset),
            (player, Kind::Playmat, mat.asset),
        ];
        for ((seat, kind, meta), handle) in
            slots
                .into_iter()
                .zip([sleeve_image.clone(), sleeve_image, mat_image])
        {
            self.media.insert_ready_for_test(
                AssetScope::Equipped {
                    match_id,
                    seat,
                    kind,
                },
                meta,
                handle,
            );
        }
        self.touch();
        Some(MatchLooks::participant(match_id, slots))
    }
}
