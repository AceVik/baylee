use super::{
    AssetMeta, AssetScope, Book, DecodeCasual, ForgetMatch, Library, LoadReward, LoadScoped,
    Pending, decode, poll,
};
use baylee_account::advent::{Finish, Kind, Mime};
use bevy::prelude::*;
use sha2::{Digest as _, Sha256};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
    mpsc,
};

pub(super) fn synthetic() -> (AssetMeta, Vec<u8>) {
    let mut bytes = Vec::new();
    image::codecs::webp::WebPEncoder::new_lossless(&mut bytes)
        .encode(&[78; 18], 3, 2, image::ExtendedColorType::Rgb8)
        .unwrap();
    (
        AssetMeta {
            size: bytes.len() as u32,
            digest: Sha256::digest(&bytes).into(),
            width: 3,
            height: 2,
            tier: Finish::Special,
            mime: Mime::Webp,
            mat_framing: None,
        },
        bytes,
    )
}
#[test]
fn only_a_verified_static_image_becomes_a_gpu_texture() {
    let (meta, bytes) = synthetic();
    let image = decode(&bytes, meta).unwrap();
    assert_eq!(image.texture_descriptor.size.width, 3);
    assert_eq!(image.texture_descriptor.size.height, 2);
    assert!(decode(&bytes, AssetMeta { height: 3, ..meta }).is_err());
    assert!(
        decode(
            &bytes,
            AssetMeta {
                digest: [0; 32],
                ..meta
            }
        )
        .is_err()
    );
    assert!(decode(&bytes[..bytes.len() - 1], meta).is_err());
}
#[test]
fn replacing_or_revoking_a_scope_cancels_pending_pages_without_crossing_table_or_owner() {
    let (meta, _) = synthetic();
    let mut library = Library::default();
    let stop = Arc::new(AtomicBool::new(false));
    let scope = AssetScope::Equipped {
        match_id: [1; 16],
        seat: 0,
        kind: Kind::Sleeve,
    };
    let (_send, rx) = mpsc::sync_channel(1);
    library.pending = Some(Pending {
        scope,
        meta,
        cancelled: Arc::clone(&stop),
        rx: Mutex::new(rx),
    });
    library.want(scope, meta);
    assert!(!stop.load(Ordering::Acquire));
    assert!(library.queue.is_empty());
    library.want(
        scope,
        AssetMeta {
            digest: [3; 32],
            ..meta
        },
    );
    assert!(stop.load(Ordering::Acquire));
    assert_eq!(library.queue.len(), 1);
    let owned = AssetScope::Owned { item: [4; 16] };
    library.want(owned, meta);
    library.retain(|s| *s != scope);
    assert_eq!(library.queue.len(), 1);
    assert_eq!(library.queue[0].scope, owned);
}

#[test]
fn a_full_art_queue_replaces_an_existing_slot_without_growing() {
    let (meta, _) = synthetic();
    let mut media = Library::default();
    let scope = |i| AssetScope::Owned { item: [i; 16] };
    for i in 0..20 {
        media.want(scope(i), meta);
    }
    let new = AssetMeta {
        digest: [3; 32],
        ..meta
    };
    media.want(scope(3), new);
    media.want(scope(20), meta);
    assert_eq!(media.queue.len(), 20);
    assert!(
        media
            .queue
            .iter()
            .any(|q| q.scope == scope(3) && q.meta == new)
    );
    assert!(!media.queue.iter().any(|q| q.scope == scope(20)));
}

#[test]
fn all_six_collection_tiles_load_once_and_release_their_extra_slots_on_exit() {
    let book = super::super::collection::tests::collection();
    let page: Vec<_> = (1..=6)
        .map(|id| {
            let mut item = book.inventory()[0].clone();
            item.id = [id; 16];
            item
        })
        .collect();
    let mut media = Library::default();
    media.collection(&page);
    media.collection(&page);
    assert_eq!(media.queue.len(), 6);
    while let Some(task) = media.queue.pop_front() {
        media.insert_ready_for_test(task.scope, task.meta, Handle::default());
    }
    let other = AssetScope::Owned { item: [8; 16] };
    for id in 7..=8 {
        media.insert_ready_for_test(
            AssetScope::Owned { item: [id; 16] },
            page[0].asset,
            Handle::default(),
        );
    }
    media.collection(&page);
    assert_eq!(media.ready.len(), 7);
    assert!(media.image(&other, &page[0].asset).is_some());
    for entry in &page {
        assert!(
            media
                .image(&AssetScope::Owned { item: entry.id }, &entry.asset)
                .is_some()
        );
    }
    assert!(media.queue.is_empty());
    media.collection(&[]);
    assert_eq!(media.ready.len(), 4);
    media.retain(|_| false);
    media.failed(
        AssetScope::Owned { item: page[0].id },
        super::Error::Unavailable,
    );
    media.collection(&page);
    assert_eq!(media.queue.len(), 5);
}

#[test]
fn a_ready_equipped_playmat_notifies_the_table_catalogue() {
    #[derive(Resource, Default)]
    struct Borrowed(bool);

    let (meta, bytes) = synthetic();
    let table = *uuid::Uuid::now_v7().as_bytes();
    let scope = AssetScope::Equipped {
        match_id: table,
        seat: 1,
        kind: Kind::Playmat,
    };
    let mut app = App::new();
    app.init_resource::<Book>()
        .init_resource::<Borrowed>()
        .insert_resource(Assets::<Image>::default())
        .insert_resource(crate::event_cosmetics::MatchLooks::participant(
            table,
            [(1, Kind::Playmat, meta)],
        ))
        .add_message::<LoadReward>()
        .add_message::<LoadScoped>()
        .add_message::<DecodeCasual>()
        .add_message::<ForgetMatch>()
        .add_systems(
            Update,
            (
                poll,
                move |book: Res<Book>, mut borrowed: ResMut<Borrowed>| {
                    borrowed.0 = book.is_changed() && book.scoped_image(&scope, &meta).is_some();
                },
            )
                .chain(),
        );
    app.update();

    let (send, receive) = mpsc::sync_channel(1);
    app.world_mut()
        .resource_mut::<Book>()
        .bypass_change_detection()
        .media
        .pending = Some(Pending {
        scope,
        meta,
        cancelled: Arc::new(AtomicBool::new(false)),
        rx: Mutex::new(receive),
    });
    assert!(send.send(super::Decoded::read(&bytes, meta)).is_ok());

    app.update();
    assert!(app.world().resource::<Borrowed>().0);

    // A cache hit needs neither a second worker nor another texture.
    let image = app
        .world()
        .resource::<Book>()
        .media
        .image(&scope, &meta)
        .unwrap()
        .id();
    app.world_mut()
        .write_message(LoadScoped { scope, asset: meta });
    app.update();
    let media = &app.world().resource::<Book>().media;
    assert_eq!(media.image(&scope, &meta).unwrap().id(), image);
    assert!(media.pending.is_none());

    // Entering another game revokes the first texture, even with the
    // same seat, deck and picture. A late old request cannot revive it.
    app.insert_resource(crate::event_cosmetics::MatchLooks::participant(
        *uuid::Uuid::now_v7().as_bytes(),
        [(1, Kind::Playmat, meta)],
    ));
    app.world_mut()
        .write_message(LoadScoped { scope, asset: meta });
    app.update();
    assert!(!app.world().resource::<Borrowed>().0);
    let media = &app.world().resource::<Book>().media;
    assert!(media.image(&scope, &meta).is_none());
    assert!(media.pending.is_none());
}
