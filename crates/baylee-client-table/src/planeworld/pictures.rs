//! A delivery is for one world. Dropping its receiver cancels the rest of
//! the work and keeps a late reply off the next table.
use super::{World, plane};
use baylee_avif::Backend;
use bevy::prelude::*;
use std::sync::{Arc, mpsc};

/// Warm the signed poster cache once per table in registry order. Only
/// the public plane gets a decoder. Leaving the table stops the next read.
pub(super) fn warm(first: World) -> Arc<()> {
    let table = Arc::new(());
    #[cfg(feature = "dev-control")]
    if crate::harness::offline_pictures() {
        return table;
    }
    let alive = Arc::downgrade(&table);
    plane::load(move || {
        Box::pin(async move {
            for plane in baylee_cards::planes() {
                if alive.strong_count() == 0 {
                    break;
                }
                if plane.oracle_id != first.oracle {
                    let _ = crate::media::plane_file(plane.oracle_id, 1).await;
                }
            }
        })
    });
    table
}

pub(super) enum Arrival {
    Still(Box<Image>),
    Film(plane::Movie),
}

pub(super) fn ask(world: World, need_still: bool, moving: bool) -> mpsc::Receiver<Arrival> {
    let (tx, rx) = mpsc::channel();
    plane::load(move || {
        Box::pin(async move {
            if need_still {
                let Some(image) = still(world).await else {
                    return;
                };
                if tx.send(Arrival::Still(Box::new(image))).is_err() {
                    return;
                }
            }
            if moving
                && let Some(backend) = plane::decoder().await
                && let Some(bytes) = movie(world, backend).await
                && let Some(film) = plane::Movie::read(bytes, backend)
            {
                let _ = tx.send(Arrival::Film(film));
            }
        })
    });
    rx
}

async fn still(world: World) -> Option<Image> {
    #[cfg(feature = "dev-control")]
    if crate::harness::offline_pictures() {
        let bytes = trial(world.number, "jpg", 2 * 1024 * 1024)?;
        return jpeg(&bytes);
    }
    let bytes = crate::media::plane_file(world.oracle, 1).await?;
    crate::media::plane_still(bytes).await
}

async fn movie(world: World, backend: Backend) -> Option<Vec<u8>> {
    let hevc = backend == Backend::HardwareHevc;
    #[cfg(feature = "dev-control")]
    if crate::harness::offline_pictures() {
        return trial(
            world.number,
            if hevc { "mp4" } else { "avif" },
            4 * 1024 * 1024,
        );
    }
    crate::media::plane_file(world.oracle, if hevc { 3 } else { 2 }).await
}

#[cfg(feature = "dev-control")]
pub(crate) fn trial(number: usize, extension: &str, max: u64) -> Option<Vec<u8>> {
    use std::{fs::File, io::Read, path::PathBuf};
    let root = PathBuf::from(std::env::var_os("BAYLEE_DEV_WORLDS")?);
    let mut buffer = Vec::new();
    let file = File::open(root.join(format!("{number:02}.{extension}"))).ok()?;
    let size = file.metadata().ok()?.len();
    if size > max {
        return None;
    }
    file.take(max + 1).read_to_end(&mut buffer).ok()?;
    (buffer.len() == usize::try_from(size).ok()?).then_some(buffer)
}

#[cfg(feature = "dev-control")]
pub(crate) fn jpeg(bytes: &[u8]) -> Option<Image> {
    use std::io::Cursor;
    let mut reader = image::ImageReader::with_format(Cursor::new(bytes), image::ImageFormat::Jpeg);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(1280);
    limits.max_image_height = Some(720);
    reader.limits(limits);
    let image = reader.decode().ok()?;
    if (image.width(), image.height()) != (1280, 720) {
        return None;
    }
    Some(Image::from_dynamic(
        image,
        true,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    ))
}
