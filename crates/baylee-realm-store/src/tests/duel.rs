use super::{Error, Outcome, Store, Uuid, character, endpoint, isolated, next};

#[tokio::test]
async fn practice_survives_restart_and_forbids_gameplay_mutations_on_both_seats() {
    isolated(|db| async move {
        let seats = [("b".repeat(64), character()), ("a".repeat(64), character())];
        for (owner, c) in &seats {
            db.save(owner, c).await.unwrap();
        }
        let encounter = Uuid::now_v7();
        assert_eq!(
            db.reserve_duel_at(encounter, &seats[..1]).await,
            Err(Error::Invalid)
        );
        db.reserve_duel_at(encounter, &seats).await.unwrap();
        let fresh = Store::open(&endpoint(), &db.schema).await.unwrap();
        assert!(fresh.is_duel(encounter).await.unwrap());
        assert_eq!(
            fresh.pending().await.unwrap(),
            [(encounter, seats.each_ref().map(|(o, _)| o.clone()).to_vec())]
        );
        assert_eq!(
            fresh.reserve_at(encounter, &seats).await,
            Err(Error::Conflict)
        );
        fresh.reserve_duel_at(encounter, &seats).await.unwrap();
        let updates = seats.each_ref().map(|(o, c)| (o.clone(), next(c)));
        for seat in 0..2 {
            let mut invalid = updates.clone();
            invalid[seat].1.gold += 1;
            assert_eq!(
                fresh.settle(encounter, Outcome::Victory, &invalid).await,
                Err(Error::Conflict)
            );
        }
        fresh
            .settle(encounter, Outcome::Victory, &updates)
            .await
            .unwrap();
        db.settle(encounter, Outcome::Victory, &updates)
            .await
            .unwrap();
        assert!(db.pending().await.unwrap().is_empty());
        for (owner, updated) in updates {
            assert_eq!(db.load(&owner).await.unwrap(), Some(updated));
        }
        fresh.db.close().await.map_err(|_| ()).unwrap();
    })
    .await;
}
