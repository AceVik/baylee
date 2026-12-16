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
        Some(store::Verdict {
            party: 2,
            winners: vec![0, 1],
            ending: store::PartyEnding::default(),
        })
    );
    assert_eq!(store::finished(db, game).await.unwrap(), None);
    sandbox.close().await;
}

#[tokio::test]
async fn life_elimination_and_winners_are_bound_to_the_same_complete_game_and_party() {
    let sandbox = Sandbox::open("world_life").await;
    let db = &sandbox.db;
    let encounter = Uuid::now_v7();
    let id = store::reserve(db, encounter, 2)
        .await
        .unwrap()
        .unwrap()
        .to_string();
    records::open(db, &id, &[]).await.unwrap();
    records::append(db, &id, 0, vec![1], false).await.unwrap();
    let winning_party = store::PartyEnding {
        final_life: vec![0, i32::MAX],
        eliminated: vec![true, false],
    };
    store::finish(db, &id, &[0, 1], 3, "team", winning_party.clone())
        .await
        .unwrap();
    assert_eq!(store::finished(db, encounter).await.unwrap(), None);
    records::append(db, &id, 1, vec![2], true).await.unwrap();
    for (turn, life, eliminated) in [
        (0, &[0, 3][..], &[true, false][..]),
        (3, &[], &[true, false]),
        (3, &[3], &[true, false]),
        (3, &[1, 2, 3], &[true, false]),
        (3, &[0, 3], &[]),
        (3, &[0, 3], &[true]),
        (3, &[0, 3], &[true, false, false]),
    ] {
        let incomplete = store::PartyEnding {
            final_life: life.to_vec(),
            eliminated: eliminated.to_vec(),
        };
        store::finish(db, &id, &[0, 1], turn, "team", incomplete)
            .await
            .unwrap();
        assert_eq!(store::finished(db, encounter).await.unwrap(), None);
    }
    for _ in 0..2 {
        store::finish(db, &id, &[0, 1], 3, "team", winning_party.clone())
            .await
            .unwrap();
    }
    // Neither a retry nor another verdict can rewrite the first one.
    let defeated_party = store::PartyEnding {
        final_life: vec![0, 0],
        eliminated: vec![true, true],
    };
    store::finish(db, &id, &[2, 3], 4, "other", defeated_party)
        .await
        .unwrap();
    assert_eq!(
        store::finished(db, encounter).await.unwrap(),
        Some(store::Verdict {
            party: 2,
            winners: vec![0, 1],
            ending: winning_party,
        }),
    );
    sandbox.close().await;
}
