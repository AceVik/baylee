//! Decode and upload the usual card textures without any network transport,
//! disk cache, player sessions or third-party artwork.

use bevy::asset::io::{
    AssetReader, AssetReaderError, AssetReaderFuture, AssetSourceBuilder, PathStream, Reader,
    VecReader,
};
use bevy::prelude::*;
use bevy::tasks::ConditionalSendFuture;
use std::{future::ready, path::Path};

/// One synthetic JPEG per source. Each URL still triggers its own decode
/// and texture upload through the normal asset pipeline.
#[derive(Clone)]
struct CardArt(Vec<u8>);

fn artwork() -> image::ImageResult<Vec<u8>> {
    let panel = image::RgbImage::from_fn(146, 204, |x, y| {
        let diamond = x.abs_diff(73) + y.abs_diff(102);
        if (35..=38).contains(&diamond) || (60..=61).contains(&diamond) {
            image::Rgb([230, 197, 138])
        } else {
            image::Rgb([20, 33 + (x / 4) as u8, 95 - (y / 5) as u8])
        }
    });
    let mut bytes = Vec::new();
    image::codecs::jpeg::JpegEncoder::new(&mut bytes).encode_image(&panel)?;
    Ok(bytes)
}

pub(in crate::standalone) fn install(app: &mut App) {
    let Ok(bytes) = artwork() else {
        // No real reader is registered, even if encoding fails.
        baylee_client_core::say_err!("mobile PGO: could not encode synthetic card textures");
        return;
    };
    for scheme in ["http", "https"] {
        let art = CardArt(bytes.clone());
        app.register_asset_source(
            scheme,
            AssetSourceBuilder::new(move || Box::new(art.clone())),
        );
    }
}

impl AssetReader for CardArt {
    fn read<'a>(&'a self, _: &'a Path) -> impl AssetReaderFuture<Value: Reader + 'a> {
        ready(Ok::<_, AssetReaderError>(VecReader::new(self.0.clone())))
    }

    fn read_meta<'a>(&'a self, path: &'a Path) -> impl AssetReaderFuture<Value: Reader + 'a> {
        ready(Err::<VecReader, _>(AssetReaderError::NotFound(path.into())))
    }

    fn read_directory<'a>(
        &'a self,
        path: &'a Path,
    ) -> impl ConditionalSendFuture<Output = Result<Box<PathStream>, AssetReaderError>> {
        ready(Err(AssetReaderError::NotFound(path.into())))
    }

    fn is_directory<'a>(
        &'a self,
        _: &'a Path,
    ) -> impl ConditionalSendFuture<Output = Result<bool, AssetReaderError>> {
        ready(Ok(false))
    }
}

#[test]
fn both_schemes_use_local_card_sized_jpegs() {
    let mut app = App::new();
    install(&mut app);
    app.add_plugins(AssetPlugin::default());
    let assets = app.world().resource::<AssetServer>();
    for scheme in ["http", "https"] {
        let reader = assets.get_source(scheme).unwrap().reader();
        let mut bytes = Vec::new();
        bevy::tasks::block_on(async {
            reader
                .read(Path::new("offline.invalid/card.jpg"))
                .await
                .unwrap()
                .read_to_end(&mut bytes)
                .await
                .unwrap();
        });
        let card = image::load_from_memory(&bytes).unwrap();
        assert_eq!((card.width(), card.height()), (146, 204));
    }
}
