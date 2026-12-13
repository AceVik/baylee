//! Reconnecting realms can query exactly one authenticated game.

use super::{Sandbox, Uuid};
use baylee_db::{records, world_encounter as store};

#[tokio::test]
async fn private_encounter_binds_once_and_needs_both_last_piece_and_engine_outcome() {
    let sandbox = Sandbox::open("world_encounter").await;
    let db = &sandbox.db;
    let encounter = Uuid::now_v7();
    assert!(store::reserve(db, Uuid::nil(), 2).await.is_err());
    assert!(store::reserve(db, encounter, 5).await.is_err());
    let game = store::reserve(db, encounter, 2).await.unwrap().unwrap();
    assert_eq!(game.get_version_num(), 7);
    assert_ne!(game, encounter);
    assert_eq!(store::reserve(db, encounter, 1).await.unwrap(), None);
    assert_eq!(store::game(db, encounter).await.unwrap(), Some(game));
    assert_eq!(store::finished(db, encounter).await.unwrap(), None);

    let id = game.to_string();
    records::open(db, &id, &[]).await.unwrap();
    records::append(db, &id, 0, vec![1], false).await.unwrap();
    assert_eq!(store::finished(db, encounter).await.unwrap(), None);
    records::append(db, &id, 1, vec![2], true).await.unwrap();
    assert_eq!(store::finished(db, encounter).await.unwrap(), None);
    records::finish(db, &id, &[], None, "interrupted")
        .await
        .unwrap();
    assert_eq!(store::finished(db, encounter).await.unwrap(), None);
    records::finish(db, &id, &[0, 1], Some(3), "team")
        .await
        .unwrap();
    assert_eq!(
        store::finished(db, encounter).await.unwrap(),
        Some((2, vec![0, 1]))
    );
    assert_eq!(store::finished(db, game).await.unwrap(), None);
    sandbox.close().await;
}
