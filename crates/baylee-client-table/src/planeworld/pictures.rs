//! A delivery is for one world. Dropping its receiver cancels the rest of
//! the work and keeps a late reply off the next table.
use super::{World, plane};
use baylee_avif::Backend;
use baylee_media::{Plane, Rendition};
use bevy::prelude::*;
use std::sync::mpsc;

pub(super) enum Arrival {
    Still(Box<Image>, &'static Plane),
    Film(plane::Movie),
}

pub(super) fn ask(
    world: World,
    held: Option<&'static Plane>,
    moving: bool,
) -> mpsc::Receiver<Arrival> {
    let (tx, rx) = mpsc::channel();
    plane::load(move || {
        Box::pin(async move {
            let painting = if let Some(held) = held {
                held
            } else {
                let Some(painting) = crate::media::plane(world.oracle).await else {
                    return;
                };
                let Some(image) = still(world, painting).await else {
                    return;
                };
                if tx.send(Arrival::Still(Box::new(image), painting)).is_err() {
                    return;
                }
                painting
            };
            if moving
                && let Some(backend) = plane::decoder(world.small).await
                && let Some(film) = movie(world, painting, backend).await
            {
                let _ = tx.send(Arrival::Film(film));
            }
        })
    });
    rx
}

async fn still(world: World, painting: &Plane) -> Option<Image> {
    #[cfg(feature = "dev-control")]
    if crate::harness::offline_pictures() && crate::harness::plane_port().is_none() {
        let bytes = trial(world.number, "jpg", 2 * 1024 * 1024)?;
        return jpeg(&bytes);
    }
    let slot = if world.small {
        Rendition::SmallPoster
    } else {
        Rendition::Poster
    };
    let bytes = crate::media::plane_file(painting, slot).await?;
    crate::media::plane_still(bytes, slot).await
}

async fn movie(world: World, painting: &Plane, backend: Backend) -> Option<plane::Movie> {
    let hevc = backend == Backend::HardwareHevc;
    let slot = match (world.small, hevc) {
        (false, false) => Rendition::Av1,
        (false, true) => Rendition::Hevc,
        (true, false) => Rendition::SmallAv1,
        (true, true) => Rendition::SmallHevc,
    };
    #[cfg(feature = "dev-control")]
    if crate::harness::offline_pictures() && crate::harness::plane_port().is_none() {
        let bytes = trial(
            world.number,
            if hevc { "mp4" } else { "avif" },
            4 * 1024 * 1024,
        )?;
        return plane::Movie::read(
            bytes,
            backend,
            if hevc {
                Rendition::SmallHevc
            } else {
                Rendition::SmallAv1
            },
        );
    }
    let bytes = crate::media::plane_file(painting, slot).await?;
    plane::Movie::read(bytes, backend, slot)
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
