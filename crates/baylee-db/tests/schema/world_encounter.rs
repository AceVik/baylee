//! Reconnecting realms can query exactly one authenticated game.

use super::{Sandbox, Uuid, before};
use baylee_db::{migration::Migrator, records, world_encounter as store};
use sea_orm::{ConnectionTrait, Statement};
use sea_orm_migration::MigratorTrait as _;

#[tokio::test]
async fn private_encounter_binds_once_and_needs_both_last_piece_and_engine_outcome() {
    let sandbox = Sandbox::open("world_encounter").await;
    let db = &sandbox.db;
    let encounter = Uuid::now_v7();
    assert!(store::reserve(db, Uuid::nil(), 2, 1).await.is_err());
    for (party, foes) in [(0, 1), (5, 1), (1, 0), (1, 5)] {
        assert!(store::reserve(db, encounter, party, foes).await.is_err());
    }
    let game = store::reserve(db, encounter, 2, 2).await.unwrap().unwrap();
    assert_eq!(game.get_version_num(), 7);
    assert_ne!(game, encounter);
    assert_eq!(store::reserve(db, encounter, 1, 4).await.unwrap(), None);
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
            foes: 2,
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
    let id = store::reserve(db, encounter, 2, 1)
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
    store::finish(db, &id, &[2], 4, "other", defeated_party)
        .await
        .unwrap();
    assert_eq!(
        store::finished(db, encounter).await.unwrap(),
        Some(store::Verdict {
            party: 2,
            foes: 1,
            winners: vec![0, 1],
            ending: winning_party,
        }),
    );
    sandbox.close().await;
}

#[tokio::test]
async fn unequal_teams_recover_the_exact_winning_side_and_only_the_travellers_evidence() {
    let sandbox = Sandbox::open("world_sides").await;
    let db = &sandbox.db;
    for (party, foes) in [(1_u8, 4_u8), (4, 1), (2, 3), (3, 2)] {
        let encounter = Uuid::now_v7();
        let id = store::reserve(db, encounter, party, foes)
            .await
            .unwrap()
            .unwrap()
            .to_string();
        assert_eq!(
            store::reserve(db, encounter, foes, party).await.unwrap(),
            None
        );
        records::open(db, &id, &[]).await.unwrap();
        records::append(db, &id, 0, vec![1], true).await.unwrap();
        let winners: Vec<_> = (party..party + foes).collect();
        let evidence = |n: u8| store::PartyEnding {
            final_life: vec![0; usize::from(n)],
            eliminated: vec![true; usize::from(n)],
        };
        // The size of either the opposing team or half the table can
        // differ from the expected prefix.
        for wrong in [foes, u8::midpoint(party, foes)]
            .into_iter()
            .filter(|&n| n != party)
        {
            store::finish(db, &id, &winners, 3, "team", evidence(wrong))
                .await
                .unwrap();
            assert_eq!(store::finished(db, encounter).await.unwrap(), None);
        }
        store::finish(db, &id, &winners, 3, "team", evidence(party))
            .await
            .unwrap();
        assert_eq!(
            store::finished(db, encounter).await.unwrap(),
            Some(store::Verdict {
                party: i16::from(party),
                foes: i16::from(foes),
                winners: winners.into_iter().map(i16::from).collect(),
                ending: evidence(party),
            })
        );
    }
    sandbox.close().await;
}

#[tokio::test]
async fn migrating_preserves_equal_teams_and_refuses_to_forget_unequal_teams() {
    let steps = before("m20261216_000041_world_foes");
    let sandbox = Sandbox::open_at("world_foes", Some(steps)).await;
    let db = &sandbox.db;
    let encounter = Uuid::now_v7();
    db.execute_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "INSERT INTO world_encounter(encounter,party) VALUES ($1,3)",
        [encounter.into()],
    ))
    .await
    .unwrap();
    let game = store::game(db, encounter).await.unwrap().unwrap();
    let id = game.to_string();
    records::open(db, &id, &[]).await.unwrap();
    records::append(db, &id, 0, vec![1], true).await.unwrap();
    records::finish(db, &id, &[3, 4, 5], Some(3), "team")
        .await
        .unwrap();
    Migrator::up(db, Some(1)).await.unwrap();
    Migrator::down(db, Some(1)).await.unwrap();
    Migrator::up(db, Some(1)).await.unwrap();
    assert_eq!(store::game(db, encounter).await.unwrap(), Some(game));
    assert_eq!(
        store::finished(db, encounter).await.unwrap(),
        Some(store::Verdict {
            party: 3,
            foes: 3,
            winners: vec![3, 4, 5],
            ending: store::PartyEnding::default(),
        })
    );
    let current = Uuid::now_v7();
    let game = store::reserve(db, current, 1, 4).await.unwrap().unwrap();
    assert!(Migrator::down(db, Some(1)).await.is_err());
    assert_eq!(store::game(db, current).await.unwrap(), Some(game));
    // Missing life evidence is a legacy case, impossible for an unequal table.
    let id = game.to_string();
    records::open(db, &id, &[]).await.unwrap();
    records::append(db, &id, 0, vec![1], true).await.unwrap();
    records::finish(db, &id, &[0], Some(3), "team")
        .await
        .unwrap();
    assert_eq!(store::finished(db, current).await.unwrap(), None);
    sandbox.close().await;
}
