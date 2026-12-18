use super::{
    ConnectionTrait, Error, Item, Outcome, Store, Uuid, character, endpoint, isolated, next,
};
use crate::EnemyClaim;
use baylee_world_engine::Loot;
use std::time::Duration;

#[tokio::test]
async fn two_parties_cannot_claim_the_same_enemy_or_change_the_frozen_reward() {
    isolated(|db| async move {
        let a = [("a".repeat(64), character())];
        let b = [("b".repeat(64), character())];
        for (owner, c) in a.iter().chain(&b) {
            db.save(owner, c).await.unwrap();
        }
        let loot = Loot {
            gear: Some(Item::Hood),
            card: true,
            site: Some(a[0].1.at),
            tier: Some(2),
            level: Some(12),
            ..Loot::standard(9)
        };
        let left = Uuid::now_v7();
        let right = Uuid::now_v7();
        let race = tokio::join!(
            db.reserve_enemy_at(left, &a, loot),
            db.reserve_enemy_at(right, &b, loot),
        );
        let (encounter, winner, other) = match race {
            (Ok(()), Err(Error::Conflict)) => (left, a, b),
            (Err(Error::Conflict), Ok(())) => (right, b, a),
            other => panic!("expected exactly one enemy reservation: {other:?}"),
        };
        let fresh = Store::open(&endpoint(), &db.schema).await.unwrap();
        assert_eq!(
            fresh.enemy_claims().await.unwrap(),
            [EnemyClaim::Fighting { encounter, loot }]
        );
        fresh
            .reserve_enemy_at(encounter, &winner, loot)
            .await
            .unwrap();
        for changed in [
            Loot { id: 8, ..loot },
            Loot { gold: 500, ..loot },
            Loot { site: None, ..loot },
            Loot {
                level: Some(13),
                ..loot
            },
            Loot {
                tier: Some(1),
                ..loot
            },
        ] {
            assert_eq!(
                fresh.reserve_enemy_at(encounter, &winner, changed).await,
                Err(Error::Conflict)
            );
        }
        assert_eq!(
            db.reserve_at(encounter, &winner).await,
            Err(Error::Conflict)
        );
        // The rejected party is free and the wrong settlement cannot release
        // the winning party's claim.
        let invalid = [(other[0].0.clone(), next(&other[0].1))];
        assert_eq!(
            db.settle(encounter, Outcome::Victory, &invalid).await,
            Err(Error::Conflict)
        );
        assert_eq!(
            db.enemy_claims().await.unwrap(),
            [EnemyClaim::Fighting { encounter, loot }]
        );
        let updates = [(winner[0].0.clone(), next(&winner[0].1))];
        db.settle(encounter, Outcome::Aborted, &updates)
            .await
            .unwrap();
        assert!(db.enemy_claims().await.unwrap().is_empty());
        db.reserve_enemy_at(Uuid::now_v7(), &other, loot)
            .await
            .unwrap();
    })
    .await;
}

#[tokio::test]
async fn a_victory_survives_restart_and_a_replayed_receipt_cannot_delay_or_release_a_new_fight() {
    isolated(|db| async move {
        let seats = [("a".repeat(64), character()), ("b".repeat(64), character())];
        for (owner, c) in &seats {
            db.save(owner, c).await.unwrap();
        }
        let first = Uuid::now_v7();
        let loot = Loot {
            reinforcements: [8, 21, 11],
            gear: Some(Item::Crown),
            gold: 25,
            card: true,
            respawn_secs: 120,
            ..Loot::standard(24)
        };
        let mut stale = seats.clone();
        stale[1].1.gold += 1;
        assert_eq!(
            db.reserve_enemy_at(first, &stale, loot).await,
            Err(Error::Conflict)
        );
        assert!(db.enemy_claims().await.unwrap().is_empty());
        db.reserve_enemy_at(first, &seats, loot).await.unwrap();
        let paid = seats.map(|(owner, c)| {
            let mut updated = next(&c);
            updated.gold += u32::from(loot.gold);
            updated.victories += 1;
            updated.earned = true;
            updated.drops.push(baylee_world_protocol::GroundDrop {
                id: Uuid::now_v7(),
                zone: c.zone,
                at: c.at,
                prize: baylee_world_protocol::Prize::Gear(Item::Crown),
            });
            (owner, updated)
        });
        db.settle(first, Outcome::Victory, &paid).await.unwrap();
        let fresh = Store::open(&endpoint(), &db.schema).await.unwrap();
        let claims = fresh.enemy_claims().await.unwrap();
        let EnemyClaim::Respawning { remaining, .. } = claims[0] else {
            panic!("victory must start a cooldown");
        };
        assert!(!remaining.is_zero() && remaining <= Duration::from_secs(120));
        assert_eq!(
            claims,
            [8, 11, 21, 24].map(|enemy| EnemyClaim::Respawning { enemy, remaining })
        );
        let second = Uuid::now_v7();
        assert_eq!(
            fresh.reserve_enemy_at(second, &paid, loot).await,
            Err(Error::Conflict)
        );
        assert_eq!(
            fresh
                .reserve_enemy_at(second, &paid, Loot::standard(21))
                .await,
            Err(Error::Conflict)
        );
        // Expire the deadline in this isolated fixture without sleeping.
        fresh
            .db
            .execute_unprepared(&fresh.sql(
                "UPDATE @realm.enemy_claims SET available_at=clock_timestamp()-interval '1 second'",
            ))
            .await
            .map_err(|_| ())
            .unwrap();
        fresh.settle(first, Outcome::Victory, &paid).await.unwrap();
        assert!(fresh.enemy_claims().await.unwrap().is_empty());
        fresh.reserve_enemy_at(second, &paid, loot).await.unwrap();
        db.settle(first, Outcome::Victory, &paid).await.unwrap();
        assert_eq!(
            db.enemy_claims().await.unwrap(),
            [EnemyClaim::Fighting {
                encounter: second,
                loot
            }]
        );
        for (owner, c) in paid {
            assert_eq!(db.reserved(&owner, second).await.unwrap(), Some(c));
        }
    })
    .await;
}

#[tokio::test]
async fn overlapping_teams_claim_every_enemy_or_none_and_retry_in_original_seat_order() {
    isolated(|db| async move {
        let a = [("a".repeat(64), character())];
        let b = [("b".repeat(64), character())];
        for (owner, c) in a.iter().chain(&b) {
            db.save(owner, c).await.unwrap();
        }
        let left = Uuid::now_v7();
        let right = Uuid::now_v7();
        let west = Loot {
            reinforcements: [7, 5, 0],
            ..Loot::standard(8)
        };
        let east = Loot {
            reinforcements: [2, 7, 6],
            ..Loot::standard(3)
        };
        let race = tokio::join!(
            db.reserve_enemy_at(left, &a, west),
            db.reserve_enemy_at(right, &b, east),
        );
        let (encounter, loot, winners, others, other_loot) = match race {
            (Ok(()), Err(Error::Conflict)) => (left, west, a, b, east),
            (Err(Error::Conflict), Ok(())) => (right, east, b, a, west),
            other => panic!("expected exactly one team reservation: {other:?}"),
        };
        let fresh = Store::open(&endpoint(), &db.schema).await.unwrap();
        assert_eq!(
            fresh.enemy_claims().await.unwrap(),
            [EnemyClaim::Fighting { encounter, loot }]
        );
        assert_eq!(
            fresh.pending().await.unwrap(),
            [(encounter, vec![winners[0].0.clone()])]
        );
        fresh
            .reserve_enemy_at(encounter, &winners, loot)
            .await
            .unwrap();
        let mut reordered = loot;
        reordered.reinforcements.swap(0, 1);
        assert_eq!(
            fresh.reserve_enemy_at(encounter, &winners, reordered).await,
            Err(Error::Conflict)
        );
        assert_eq!(
            fresh
                .reserve_enemy_at(Uuid::now_v7(), &others, Loot::standard(7))
                .await,
            Err(Error::Conflict)
        );
        let updates = winners.map(|(owner, c)| (owner, next(&c)));
        fresh
            .settle(encounter, Outcome::Defeat, &updates)
            .await
            .unwrap();
        assert!(db.enemy_claims().await.unwrap().is_empty());
        db.reserve_enemy_at(Uuid::now_v7(), &others, other_loot)
            .await
            .unwrap();
    })
    .await;
}

#[tokio::test]
async fn distant_encounters_require_a_shared_outdoor_region() {
    use baylee_world_protocol::{Point, Zone};
    isolated(|db| async move {
        let mut seats = [("a".repeat(64), character()), ("b".repeat(64), character())];
        let encounter = Uuid::now_v7();
        let at = Point { x: 0, z: -310 };
        let loot = Loot {
            site: Some(at),
            level: Some(30),
            ..Loot::standard(400)
        };
        for (owner, c) in &seats {
            db.save(owner, c).await.unwrap();
        }
        // A legal outdoor coordinate cannot describe a fight in town.
        assert_eq!(
            db.reserve_enemy_at(encounter, &seats, loot).await,
            Err(Error::Invalid)
        );
        for ((owner, c), zone) in seats.iter_mut().zip([Zone::Bloom, Zone::Summit]) {
            *c = next(c);
            c.zone = zone;
            c.at = at;
            db.save(owner, c).await.unwrap();
        }
        assert_eq!(
            db.reserve_enemy_at(encounter, &seats, loot).await,
            Err(Error::Invalid)
        );
        assert!(db.enemy_claims().await.unwrap().is_empty());
        seats[0].1 = next(&seats[0].1);
        seats[0].1.zone = Zone::Summit;
        db.save(&seats[0].0, &seats[0].1).await.unwrap();
        db.reserve_enemy_at(encounter, &seats, loot).await.unwrap();
        let fresh = Store::open(&endpoint(), &db.schema).await.unwrap();
        assert_eq!(
            fresh.enemy_claims().await.unwrap(),
            [EnemyClaim::Fighting { encounter, loot }]
        );
    })
    .await;
}

#[tokio::test]
async fn malformed_or_incomplete_teams_cannot_launch_recover_or_settle() {
    isolated(|db| async move {
        let seats = [("a".repeat(64), character())];
        db.save(&seats[0].0, &seats[0].1).await.unwrap();
        let encounter = Uuid::now_v7();
        let loot = Loot {
            reinforcements: [3, 5, 0],
            ..Loot::standard(9)
        };
        for reinforcements in [[9, 0, 0], [3, 3, 0], [0, 3, 0]] {
            assert_eq!(
                db.reserve_enemy_at(
                    encounter,
                    &seats,
                    Loot {
                        reinforcements,
                        ..loot
                    }
                )
                .await,
                Err(Error::Invalid)
            );
        }
        db.reserve_enemy_at(encounter, &seats, loot).await.unwrap();
        let updates = [(seats[0].0.clone(), next(&seats[0].1))];
        for corruption in [
            "UPDATE @realm.enemy_claims SET loot=decode('00', 'hex') WHERE seat=2",
            "DELETE FROM @realm.enemy_claims WHERE seat=2",
        ] {
            db.db
                .execute_unprepared(&db.sql(corruption))
                .await
                .map_err(|_| ())
                .unwrap();
            assert_eq!(db.enemy_claims().await, Err(Error::Corrupt));
            assert_eq!(
                db.reserve_enemy_at(encounter, &seats, loot).await,
                Err(Error::Corrupt)
            );
            assert_eq!(
                db.settle(encounter, Outcome::Victory, &updates).await,
                Err(Error::Corrupt)
            );
            assert_eq!(
                db.reserved(&seats[0].0, encounter).await.unwrap().as_ref(),
                Some(&seats[0].1)
            );
        }
    })
    .await;
}
