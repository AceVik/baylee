use super::super::{Decoded, Library, tests::synthetic};
use super::*;
use baylee_account::advent::{AssetScope, Kind};
use sha2::{Digest as _, Sha256};

/// A real small static WebP with a synthetic extension. The isolated worker
/// tests the actual sequence decoder. These tests never launch a process.
fn tagged() -> (AssetMeta, Vec<u8>) {
    let (mut meta, mut bytes) = synthetic();
    bytes.extend_from_slice(b"BAV1\x10\0\0\0\0\0\0\x10ftypavis\0\0\0\0");
    meta.size = u32::try_from(bytes.len()).unwrap();
    bytes[4..8].copy_from_slice(&(meta.size - 8).to_le_bytes());
    meta.digest = Sha256::digest(&bytes).into();
    (meta, bytes)
}

#[test]
fn legacy_webp_stays_static_and_the_extension_cannot_bypass_verification() {
    let (meta, original) = synthetic();
    assert!(Decoded::read(&original, meta).unwrap().carrier.is_none());
    let (meta, mut bytes) = tagged();
    let loaded = Decoded::read(&bytes, meta).unwrap();
    assert_eq!(loaded.carrier.as_deref(), Some(bytes.as_slice()));
    assert!(
        carrier(
            &bytes,
            AssetMeta {
                width: 2048,
                height: 2048,
                ..meta
            }
        )
        .is_none()
    );
    *bytes.last_mut().unwrap() ^= 1;
    assert!(Decoded::read(&bytes, meta).is_err());
}

#[test]
fn different_permissions_share_pixels_only_after_each_has_loaded() {
    let (meta, bytes) = tagged();
    let owned = AssetScope::Owned { item: [7; 16] };
    let worn = AssetScope::Equipped {
        match_id: [2; 16],
        seat: 0,
        kind: Kind::Sleeve,
    };
    let mut library = Library::default();
    let mut images = Assets::<Image>::default();
    library.publish(
        &mut images,
        owned,
        meta,
        Decoded::read(&bytes, meta).unwrap(),
    );
    assert!(library.image(&worn, &meta).is_none());
    library.publish(
        &mut images,
        worn,
        meta,
        Decoded::read(&bytes, meta).unwrap(),
    );
    assert_eq!(library.image(&owned, &meta), library.image(&worn, &meta));
    assert_eq!(library.clips.0.len(), 1);
    assert_eq!(images.len(), 1);
    library.retain(|scope| *scope != worn);
    assert!(library.image(&worn, &meta).is_none());
    assert!(library.image(&owned, &meta).is_some());
}

#[test]
fn a_gallery_can_pin_evicted_art_but_a_departed_table_cannot() {
    let (meta, bytes) = tagged();
    for (scope, owned) in [
        (AssetScope::Owned { item: [7; 16] }, true),
        (
            AssetScope::Equipped {
                match_id: [2; 16],
                seat: 0,
                kind: Kind::Sleeve,
            },
            false,
        ),
    ] {
        let mut library = Library::default();
        let mut images = Assets::<Image>::default();
        let read = || Decoded::read(&bytes, meta).unwrap();
        library.publish(&mut images, scope, meta, read());
        let held = library.image(&scope, &meta).unwrap().clone();
        library.retain(|_| false);
        library.clips.prune(&images, &library.ready);
        assert!(library.image(&scope, &meta).is_none());
        assert_eq!(library.clips.0.len(), usize::from(owned));
        library.publish(&mut images, scope, meta, read());
        assert_eq!(library.image(&scope, &meta) == Some(&held), owned);
    }
}

#[test]
fn frame_changes_preserve_the_image_and_restore_the_exact_poster_on_stop() {
    let (meta, bytes) = tagged();
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>();
    let handle = app
        .world_mut()
        .resource_mut::<Assets<Image>>()
        .add(Decoded::read(&bytes, meta).unwrap().poster);
    app.update();
    let mut clips = Clips::default();
    clips.add(handle.id(), meta, bytes.into(), true);
    let mut screen = Screen::new(&clips.0[0]);
    let mut uploads = Uploads::default();
    let images = app.world().resource::<Assets<Image>>();
    let poster = images.get(&handle).unwrap().data.clone();
    let frame = |value, len| Frame::synthetic(vec![value; len], Duration::ZERO);
    assert!(screen.show(images, &mut uploads, Duration::ZERO, frame(1, 24)));
    assert_eq!(screen.next, Some(MIN_FRAME));
    assert_eq!(images.get(&handle).unwrap().data, poster);
    assert!(!uploads.room_for(FRAME_PIXELS));
    assert!(uploads.room_for(FRAME_PIXELS - 6));
    assert!(!screen.show(images, &mut uploads, Duration::from_secs(2), frame(1, 24)));
    uploads.clear();
    assert!(screen.show(images, &mut uploads, Duration::from_secs(8), frame(2, 24)));
    assert_eq!(screen.next, Some(Duration::from_secs(8) + MIN_FRAME));
    uploads.clear();
    assert!(!screen.show(images, &mut uploads, Duration::from_secs(10), frame(3, 5)));
    assert!(uploads.room_for(FRAME_PIXELS));
    let mut reader = app
        .world()
        .resource::<Messages<AssetEvent<Image>>>()
        .get_cursor();
    let mut modifications = |app: &App| {
        reader
            .read(app.world().resource::<Messages<AssetEvent<Image>>>())
            .filter(|event| matches!(event, AssetEvent::Modified { id } if *id == handle.id()))
            .count()
    };
    app.update();
    assert_eq!(modifications(&app), 0);
    for _ in 0..2 {
        screen.restore(&mut app.world_mut().resource_mut::<Assets<Image>>());
    }
    app.update();
    assert_eq!(modifications(&app), 1);
    assert_eq!(
        app.world()
            .resource::<Assets<Image>>()
            .get(&handle)
            .unwrap()
            .data,
        poster
    );
    assert!(screen.next.is_none());
}

#[test]
fn only_visible_pixels_contribute_to_the_playback_priority() {
    let rect = Rect::new(0., 0., 60., 100.);
    assert_eq!(visible_area(rect, None, None), 6000);
    assert_eq!(
        visible_area(rect, None, Some(&CalculatedClip::FullyClipped)),
        0
    );
    assert_eq!(
        visible_area(rect, Some(Rect::new(50., 70., 120., 120.)), None),
        300
    );
    assert_eq!(
        visible_area(rect, Some(Rect::new(100., 100., 120., 120.)), None),
        0
    );
}

#[test]
fn banners_thumbnails_and_lacquer_previews_demand_one_stream_per_visible_design() {
    use bevy::ecs::system::RunSystemOnce;
    let (meta, bytes) = tagged();
    let mut images = Assets::<Image>::default();
    let mut clips = Clips::default();
    let mut world = World::new();
    let layout = |size| {
        (
            ComputedNode {
                size: Vec2::splat(size),
                ..default()
            },
            UiGlobalTransform::default(),
            InheritedVisibility::VISIBLE,
        )
    };
    for slot in 0..4 {
        let image = images.add(Image::default());
        clips.add(image.id(), meta, Arc::from(bytes.as_slice()), true);
        let entity = world
            .spawn((ImageNode::new(image.clone()), layout(12.)))
            .id();
        match slot {
            0 => {
                world.spawn((
                    CosmeticPreview::new(image, Kind::Sleeve, meta.tier),
                    layout(50.),
                ));
            }
            1 => {
                world
                    .entity_mut(entity)
                    .get_mut::<ImageNode>()
                    .unwrap()
                    .rect = Some(Rect::new(0., 0., 4., 1.));
            }
            2 => {
                world.entity_mut(entity).insert(InheritedVisibility::HIDDEN);
            }
            _ => {
                world
                    .entity_mut(entity)
                    .insert(CalculatedClip::FullyClipped);
            }
        }
    }
    let mut wanted = world
        .run_system_once(move |surfaces: Surfaces| {
            let mut wanted = Vec::new();
            demand(&mut wanted, &clips, None, &surfaces, None);
            wanted
        })
        .unwrap();
    wanted.sort_unstable();
    assert_eq!(wanted, [(0, 2500), (1, 144)]);
}

#[test]
fn playback_prioritizes_large_surfaces_and_bounds_stream_count_and_uploads() {
    let (mut meta, bytes) = tagged();
    let mut images = Assets::<Image>::default();
    let mut clips = Clips::default();
    let mut playback = Playback::default();
    for i in 0..6 {
        let id = images.add(Image::default()).id();
        clips.add(id, meta, Arc::from(bytes.as_slice()), true);
        playback.wanted.push((i, i as u32 + 1));
    }
    playback.failed.push(clips.0[4].id);
    playback.select(&clips, Duration::ZERO);
    assert_eq!(playback.wanted, [(5, 6), (3, 4), (2, 3), (1, 2), (0, 1)]);
    for _ in 6..MAX_STREAMS + 2 {
        clips.add(
            images.add(Image::default()).id(),
            meta,
            Arc::from(bytes.as_slice()),
            true,
        );
    }
    let visible = || (0..MAX_STREAMS + 2).map(|i| (i, i as u32 + 1)).collect();
    playback.wanted = visible();
    playback.select(&clips, Duration::ZERO);
    assert_eq!(playback.wanted.len(), MAX_STREAMS);
    assert!(!playback.wanted.contains(&(0, 1)));
    playback.wanted = visible();
    playback.select(&clips, QUANTUM);
    assert!(playback.wanted.contains(&(0, 1)));
    meta.width = 2000;
    meta.height = 1000;
    for clip in &mut clips.0 {
        clip.meta = meta;
    }
    playback.select(&clips, Duration::ZERO);
    assert_eq!(
        playback.wanted.len(),
        (RESIDENT_PIXELS / 2_000_000) as usize
    );
    images.remove(clips.0[3].id);
    clips.prune(&images, &super::super::VecDeque::new());
    assert_eq!(clips.0.len(), MAX_STREAMS + 1);
}
