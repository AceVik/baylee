use super::{AssetMeta, AssetScope, Cache, Error, Storage, advent, store};
use advent::{AssetPage, Finish, Kind, Mime, Request, Response};
use sha2::{Digest as _, Sha256};
use std::{cell::Cell, fs, path::PathBuf, sync::Arc};
use uuid::Uuid;
use zeroize::Zeroizing;

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        Self(std::env::temp_dir().join(format!("baylee-cosmetics-{}", Uuid::now_v7())))
    }

    fn cache(&self, user: u8) -> Cache {
        Cache(Some(Arc::new(Storage {
            dir: self.0.clone(),
            key: Zeroizing::new([user; 32]),
        })))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn picture() -> (AssetMeta, Vec<u8>) {
    let mut bytes = vec![];
    image::codecs::webp::WebPEncoder::new_lossless(&mut bytes)
        .encode(&[53; 18], 3, 2, image::ExtendedColorType::Rgb8)
        .unwrap();
    let asset = AssetMeta {
        size: u32::try_from(bytes.len()).unwrap(),
        digest: Sha256::digest(&bytes).into(),
        width: 3,
        height: 2,
        tier: Finish::Standard,
        mime: Mime::Webp,
        mat_framing: None,
    };
    (asset, bytes)
}

const OWNED: AssetScope = AssetScope::Owned { item: [9; 16] };
const HOST: &str = "https://home.invalid";

fn answer(asset: AssetMeta, bytes: &[u8]) -> Response {
    Response::Asset {
        page: AssetPage {
            asset,
            offset: 0,
            bytes: bytes.to_vec(),
        },
    }
}

fn download(cache: &Cache, asset: AssetMeta, bytes: &[u8]) {
    let actual = cache
        .central(
            OWNED,
            &asset,
            || true,
            |request| {
                assert!(matches!(
                    request,
                    Request::Asset {
                        scope: OWNED,
                        offset: 0,
                        cached: None
                    }
                ));
                Ok(answer(asset, bytes))
            },
        )
        .unwrap();
    assert_eq!(actual, bytes);
}

#[test]
fn a_restart_reuses_sealed_art_only_after_permission_for_the_current_scope() {
    let dir = Scratch::new();
    let (asset, bytes) = picture();
    download(&dir.cache(1), asset, &bytes);
    let cache = dir.cache(1);
    let path = dir.0.join(cache.file(None, &asset).unwrap().name);
    let sealed = fs::read(&path).unwrap();
    assert!(!sealed.windows(bytes.len()).any(|part| part == bytes));
    for wanted in [
        OWNED,
        AssetScope::Equipped {
            match_id: [4; 16],
            seat: 1,
            kind: Kind::Playmat,
        },
    ] {
        let actual = cache
            .central(
                wanted,
                &asset,
                || true,
                |request| {
                    assert!(matches!(
                        request, Request::Asset { scope, offset: 0, cached: Some(hash) }
                        if scope == wanted && hash == asset.digest
                    ));
                    Ok(Response::Cached { asset })
                },
            )
            .unwrap();
        assert_eq!(actual, bytes);
    }
    assert_eq!(fs::read(path).unwrap(), sealed);
    let declined = cache.central(OWNED, &asset, || true, |_| Err(Error::Unavailable));
    assert_eq!(declined, Err(Error::Unavailable));
    let changed = AssetMeta { width: 2, ..asset };
    let wrong = cache.central(
        OWNED,
        &asset,
        || true,
        |_| Ok(Response::Cached { asset: changed }),
    );
    assert_eq!(wrong, Err(Error::Conflict));
}

#[test]
fn account_gateway_and_guest_cannot_probe_each_others_cache() {
    let dir = Scratch::new();
    let first = dir.cache(1);
    let (asset, bytes) = picture();
    download(&first, asset, &bytes);
    let denied = dir.cache(2).central(
        OWNED,
        &asset,
        || true,
        |request| {
            assert!(matches!(request, Request::Asset { cached: None, .. }));
            Ok(Response::Cached { asset })
        },
    );
    assert!(denied.is_err());
    let fresh = first.home(
        HOST,
        &asset,
        || true,
        |cached| {
            assert_eq!(cached, None);
            Ok(Some(bytes.clone()))
        },
    );
    assert_eq!(fresh.unwrap(), bytes);
    let second = dir.cache(1);
    let reused = second.home(
        HOST,
        &asset,
        || true,
        |cached| {
            assert_eq!(cached, Some(asset.digest));
            Ok(None)
        },
    );
    assert_eq!(reused.unwrap(), bytes);
    for (cache, origin) in [
        (first, "https://other.invalid"),
        (dir.cache(2), HOST),
        (Cache::default(), HOST),
    ] {
        let denied = cache.home(
            origin,
            &asset,
            || true,
            |cached| {
                assert_eq!(cached, None);
                Ok(None)
            },
        );
        assert_eq!(denied, Err(Error::Rejected));
    }
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 2);
}

#[test]
fn corrupt_truncated_or_mismatched_images_are_replaced_without_advertising_a_hit() {
    let dir = Scratch::new();
    let cache = dir.cache(1);
    let (asset, bytes) = picture();
    let file = cache.file(None, &asset).unwrap();
    let path = dir.0.join(&file.name);
    download(&cache, asset, &bytes);
    let mut corrupted = fs::read(&path).unwrap();
    corrupted[0] ^= 1;
    fs::write(&path, &corrupted).unwrap();
    download(&cache, asset, &bytes);
    fs::write(&path, &corrupted[..3]).unwrap();
    download(&cache, asset, &bytes);
    let mut swapped = bytes.clone();
    swapped[0] ^= 1;
    file.write(&swapped, &|| true);
    download(&cache, asset, &bytes);
    assert!(file.read(&AssetMeta { height: 8, ..asset }).is_none());
    assert!(file.read(&asset).is_some());
}

#[test]
fn unreleased_invalid_or_cancelled_art_never_becomes_a_disk_entry() {
    let dir = Scratch::new();
    let cache = dir.cache(1);
    let (asset, bytes) = picture();
    let seasonal = AssetScope::Calendar { year: 2026 };
    assert_eq!(
        cache
            .central(seasonal, &asset, || true, |_| Ok(answer(asset, &bytes)))
            .unwrap(),
        bytes
    );
    let invalid = AssetMeta {
        size: advent::MAX_ART_BYTES + 1,
        ..asset
    };
    assert!(
        cache
            .central(OWNED, &invalid, || true, |_| panic!("invalid metadata"))
            .is_err()
    );
    let mut changed = bytes.clone();
    changed[0] ^= 1;
    assert!(
        cache
            .central(OWNED, &asset, || true, |_| Ok(answer(asset, &changed)))
            .is_err()
    );
    let active = Cell::new(true);
    let interrupted = cache.central(
        OWNED,
        &asset,
        || active.get(),
        |_| {
            active.set(false);
            Ok(answer(asset, &bytes))
        },
    );
    assert_eq!(interrupted, Err(Error::Conflict));
    assert!(!dir.0.exists());
}

#[test]
fn cancelling_before_rename_preserves_previous_entry_and_an_unwritable_cache_is_optional() {
    let dir = Scratch::new();
    let path = dir.0.join("original");
    store(&path, b"before", &|| true).unwrap();
    assert!(store(&path, b"after", &|| false).is_err());
    assert_eq!(fs::read(&path).unwrap(), b"before");
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);
    let blocked = Scratch(path.clone());
    let (asset, bytes) = picture();
    download(&blocked.cache(1), asset, &bytes);
    assert_eq!(fs::read(path).unwrap(), b"before");
}
