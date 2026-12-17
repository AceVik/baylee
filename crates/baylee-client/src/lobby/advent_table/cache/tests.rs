use super::{AssetMeta, AssetScope, Cache, Error, Storage, advent, store};
use advent::{AssetPage, Finish, Kind, Mime, Request, Response};
use sha2::{Digest as _, Sha256};
use std::{cell::Cell, fs, path::PathBuf, sync::Arc};
use uuid::Uuid;
use zeroize::Zeroizing;

struct Scratch(PathBuf);

impl Cache {
    fn central(
        &self,
        scope: AssetScope,
        meta: &AssetMeta,
        active: impl Fn() -> bool,
        request: impl FnMut(Request) -> Result<Response, Error>,
    ) -> Result<Vec<u8>, Error> {
        self.selected(scope, meta, false, active, request)
            .map(|(_, bytes)| bytes)
    }
}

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

fn alternate() -> (AssetMeta, Vec<u8>) {
    let (mut asset, mut bytes) = picture();
    bytes.extend_from_slice(b"BHVC\x04\0\0\0test");
    asset.size = u32::try_from(bytes.len()).unwrap();
    bytes[4..8].copy_from_slice(&(asset.size - 8).to_le_bytes());
    asset.digest = Sha256::digest(&bytes).into();
    (asset, bytes)
}

#[test]
fn download_selects_one_file_and_reauthorizes_its_digest_at_the_table() {
    let dir = Scratch::new();
    let (primary, av1) = picture();
    let (variant, hevc) = alternate();
    for (user, prefer_hevc) in [(1, false), (2, true)] {
        let (expected, bytes) = if prefer_hevc {
            (variant, &hevc)
        } else {
            (primary, &av1)
        };
        let mut transferred = 0;
        let mut asked = 0;
        let scopes = [
            OWNED,
            AssetScope::Equipped {
                match_id: [4; 16],
                seat: 1,
                kind: Kind::Playmat,
            },
        ];
        for (index, wanted) in scopes.into_iter().enumerate() {
            let cache = dir.cache(user);
            let (actual, received) = cache
                .selected(
                    wanted,
                    &primary,
                    prefer_hevc,
                    || true,
                    |request| {
                        let cached = match request {
                            Request::Variants { scope } if prefer_hevc && scope == wanted => {
                                asked += 1;
                                return Ok(Response::Variants {
                                    asset: primary,
                                    hevc: Some(variant),
                                });
                            }
                            Request::AssetVariant {
                                scope,
                                digest,
                                cached,
                                offset: 0,
                            } if prefer_hevc && digest == variant.digest && scope == wanted => {
                                cached
                            }
                            Request::Asset {
                                scope,
                                cached,
                                offset: 0,
                            } if !prefer_hevc && scope == wanted => cached,
                            _ => panic!("a second or unselected representation was requested"),
                        };
                        assert_eq!(cached, (index > 0).then_some(expected.digest));
                        if cached.is_some() {
                            return Ok(Response::Cached { asset: expected });
                        }
                        transferred += bytes.len();
                        Ok(answer(expected, bytes))
                    },
                )
                .unwrap();
            assert_eq!(actual, expected);
            assert_eq!(received, *bytes);
        }
        assert_eq!(transferred, bytes.len());
        assert_eq!(asked, if prefer_hevc { 2 } else { 0 });
    }
}

#[test]
fn missing_variant_is_safe_but_a_failed_transfer_never_requests_another_codec() {
    let cache = Cache::default();
    let (primary, bytes) = picture();
    let (variant, _) = alternate();
    for legacy in [true, false] {
        let selected = cache
            .selected(
                OWNED,
                &primary,
                true,
                || true,
                |request| match request {
                    Request::Variants { .. } if legacy => Err(Error::Rejected),
                    Request::Variants { .. } => Ok(Response::Variants {
                        asset: primary,
                        hevc: None,
                    }),
                    Request::Asset { cached: None, .. } => Ok(answer(primary, &bytes)),
                    _ => panic!("unexpected alternate request"),
                },
            )
            .unwrap();
        assert_eq!(selected.0, primary);
        assert_eq!(selected.1, bytes);
    }
    let stopped = cache.selected(
        OWNED,
        &primary,
        true,
        || true,
        |request| match request {
            Request::Variants { .. } => Ok(Response::Variants {
                asset: primary,
                hevc: Some(variant),
            }),
            Request::AssetVariant { .. } => Err(Error::Unavailable),
            _ => panic!("no primary fallback during a transfer"),
        },
    );
    assert_eq!(stopped, Err(Error::Unavailable));
    assert!(
        super::select(
            &primary,
            primary,
            Some(AssetMeta {
                width: 4,
                ..variant
            })
        )
        .is_err()
    );
    assert!(super::select(&primary, variant, None).is_err());
    assert!(super::select(&primary, primary, Some(primary)).is_err());
}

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
fn matching_unapproved_files_never_trigger_download_or_cache_reauthorization() {
    let dir = Scratch::new();
    let cache = dir.cache(1);
    let (mut asset, mut bytes) = picture();
    bytes.clear();
    image::codecs::webp::WebPEncoder::new_lossless(&mut bytes)
        .encode(&[54; 18], 3, 2, image::ExtendedColorType::Rgb8)
        .unwrap();
    asset.digest = Sha256::digest(&bytes).into();
    asset.size = bytes.len() as u32;
    assert!(asset.verify(&bytes).is_ok());
    assert!(!crate::media::approved(&asset.digest));
    for scope in [OWNED, AssetScope::Calendar { year: 2026 }] {
        assert_eq!(
            cache.central(scope, &asset, || true, |_| panic!("unapproved page")),
            Err(Error::Rejected)
        );
    }
    let (primary, _) = picture();
    let variant = cache.selected(
        OWNED,
        &primary,
        true,
        || true,
        |query| match query {
            Request::Variants { .. } => Ok(Response::Variants {
                asset: primary,
                hevc: Some(asset),
            }),
            _ => panic!("a rejected alternative must not trigger a primary download"),
        },
    );
    assert_eq!(variant, Err(Error::Rejected));
    let legacy = cache.selected(
        OWNED,
        &asset,
        true,
        || true,
        |query| match query {
            Request::Variants { .. } => Err(Error::Rejected),
            _ => panic!("legacy requests require independent approval"),
        },
    );
    assert_eq!(legacy, Err(Error::Rejected));
    assert!(!dir.0.exists());
    // A correctly sealed file from an older client cannot authorize itself.
    let file = cache.file(Some(HOST), &asset).unwrap();
    file.write(&bytes, &|| true);
    assert!(file.read(&asset).is_none());
    for c in [cache, Cache::default()] {
        assert_eq!(
            c.home(HOST, &asset, || true, |_| panic!("unapproved cache digest")),
            Err(Error::Rejected)
        );
    }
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
