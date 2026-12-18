use super::{
    ConnectionTrait, Error, Item, Outcome, Store, Uuid, character, endpoint, isolated, next,
};
use crate::{
    EnemyClaim, column,
    record::{self, Record},
};
use baylee_world_engine::Loot;
use baylee_world_protocol::{GroundDrop, MarketCommand, Point, Prize, ReturnPortal, Zone, decks};
use sha2::{Digest, Sha256};

fn check<T: Record + Eq + std::fmt::Debug>(value: &T) {
    let mut bytes = record::encode(value).unwrap();
    let mut json = serde_json::to_vec(value).unwrap();
    assert_eq!(&bytes[..2], &[1, T::KIND]);
    assert!(bytes.len() < json.len());
    assert_eq!(record::decode::<T>(&bytes).as_ref(), Ok(value));
    assert_eq!(record::decode::<T>(&json).as_ref(), Ok(value));
    let mut disguised = bytes[..2].to_vec();
    disguised.extend_from_slice(&json);
    assert_eq!(record::decode::<T>(&disguised), Err(Error::Corrupt));
    assert_eq!(
        record::decode::<T>(&bytes[..bytes.len() - 1]),
        Err(Error::Corrupt)
    );
    bytes.push(0);
    assert_eq!(record::decode::<T>(&bytes), Err(Error::Corrupt));
    bytes.pop();
    bytes[1] = b'?';
    assert_eq!(record::decode::<T>(&bytes), Err(Error::Corrupt));
    bytes[1] = T::KIND;
    bytes[0] = 2;
    assert_eq!(record::decode::<T>(&bytes), Err(Error::Corrupt));
    json.resize(T::LIMIT + 1, b' ');
    assert_eq!(record::decode::<T>(&json), Err(Error::Corrupt));
}

#[test]
fn waypoint_free_rpg_records_keep_both_original_receipt_encodings() {
    use baylee_world_protocol::{rpg, wire};
    // Both encodings are hashed for old encounter receipts. A field with
    // value zero would already break byte-for-byte retry compatibility.
    #[derive(serde::Serialize)]
    struct PreviousRpg {
        xp: u32,
        life: Option<u8>,
        recovery: u8,
        allocated: rpg::Attributes,
        talents: rpg::Talents,
    }

    let mut hero = character();
    hero.rpg.xp = 125;
    hero.set_life(2, 8);
    let previous = PreviousRpg {
        xp: hero.rpg.xp,
        life: hero.rpg.life,
        recovery: hero.rpg.recovery,
        allocated: hero.rpg.allocated,
        talents: hero.rpg.talents,
    };
    let binary = wire::encode(&previous).unwrap();
    let json = serde_json::to_vec(&previous).unwrap();
    assert_eq!(wire::encode(&hero.rpg).unwrap(), binary);
    assert_eq!(serde_json::to_vec(&hero.rpg).unwrap(), json);
    assert_eq!(wire::decode::<rpg::Rpg>(&binary).unwrap(), hero.rpg);
    assert_eq!(serde_json::from_slice::<rpg::Rpg>(&json).unwrap(), hero.rpg);
    assert!(hero.discover_waypoint(Zone::Summit));
    check(&hero);
}

#[test]
fn typed_records_round_trip_and_reject_corruption() {
    let mut hero = character();
    check(&hero);
    // Both old CBOR and old JSON hashes depend on omitting the new section
    // entirely until an RPG value is actually saved.
    let legacy = record::encode(&hero).unwrap();
    assert!(!legacy.windows(3).any(|bytes| bytes == b"rpg"));
    assert!(serde_json::to_value(&hero).unwrap().get("rpg").is_none());
    let restored = record::decode::<baylee_world_protocol::Character>(&legacy).unwrap();
    assert_eq!(restored.level(), 1);
    assert_eq!(restored.current_life(), restored.max_life());
    hero.rpg.xp = 125;
    hero.set_life(2, 8);
    assert!(hero.valid());
    check(&hero);
    hero.name = "Éva".into();
    hero.met = vec![1, 3];
    hero.decks[2] = decks::starter(0, false).unwrap().to_vec();
    assert!(hero.grant_card(1));
    assert!(hero.grant(Item::Beeswax));
    check(&hero);
    check(&Loot::standard(9));
    check(&Prize::Card(1));
    check(&Prize::Gear(Item::Boots));
    // Pin one durable example independently of changes to wire encoding.
    let old = br#"{"Card":1}"#;
    let expected = b"\x01P\xa1\x64Card\x01";
    let prize = record::decode::<Prize>(old).unwrap();
    assert_eq!(record::encode(&prize).unwrap().as_slice(), expected);
}

#[tokio::test]
async fn distant_drops_and_return_routes_survive_a_restart_without_relaxing_town_bounds() {
    isolated(|db| async move {
        let owner = "a".repeat(64);
        let mut hero = character();
        let town = hero.at;
        db.save(&owner, &hero).await.unwrap();
        for zone in Zone::ALL.into_iter().filter(|z| z.is_wilderness()) {
            let at = Point { x: 0, z: -310 };
            hero = next(&hero);
            hero.zone = zone;
            hero.at = at;
            hero.portal = None;
            hero.drops.push(GroundDrop {
                id: Uuid::now_v7(),
                zone,
                at,
                prize: Prize::Gear(Item::Boots),
            });
            db.save(&owner, &hero).await.unwrap();
            assert_eq!(db.load(&owner).await.unwrap().as_ref(), Some(&hero));

            hero = next(&hero);
            hero.zone = Zone::Town;
            hero.at = town;
            hero.portal = Some(ReturnPortal {
                origin: zone,
                at,
                town,
            });
            db.save(&owner, &hero).await.unwrap();
        }
        let fresh = Store::open(&endpoint(), &db.schema).await.unwrap();
        assert_eq!(fresh.load(&owner).await.unwrap().as_ref(), Some(&hero));
        let mut invalid = next(&hero);
        invalid.at = hero.portal.unwrap().at;
        assert_eq!(fresh.save(&owner, &invalid).await, Err(Error::Invalid));
        invalid = next(&hero);
        invalid.drops[0].zone = Zone::Capital;
        assert_eq!(fresh.save(&owner, &invalid).await, Err(Error::Invalid));
        invalid = next(&hero);
        invalid.portal.as_mut().unwrap().origin = Zone::Harbor;
        assert_eq!(fresh.save(&owner, &invalid).await, Err(Error::Invalid));
        assert_eq!(db.load(&owner).await.unwrap().as_ref(), Some(&hero));
    })
    .await;
}

#[tokio::test]
async fn recovery_keeps_seat_order_and_applies_life_and_xp_exactly_once() {
    isolated(|db| async move {
        let seats = [("b".repeat(64), character()), ("a".repeat(64), character())];
        for (owner, hero) in &seats {
            db.save(owner, hero).await.unwrap();
        }
        let id = Uuid::now_v7();
        db.reserve_at(id, &seats).await.unwrap();
        let fresh = Store::open(&endpoint(), &db.schema).await.unwrap();
        let owners = seats
            .iter()
            .map(|(owner, _)| owner.clone())
            .collect::<Vec<_>>();
        assert_eq!(fresh.pending().await.unwrap(), [(id, owners)]);
        let mut updates = seats.map(|(owner, hero)| (owner, next(&hero)));
        for ((_, hero), life) in updates.iter_mut().zip([2, 4]) {
            hero.set_life(life, 6);
            hero.rpg.xp = 150;
        }
        fresh.settle(id, Outcome::Victory, &updates).await.unwrap();
        updates.reverse();
        db.settle(id, Outcome::Victory, &updates).await.unwrap();
        for (owner, expected) in &updates {
            assert_eq!(db.load(owner).await.unwrap().as_ref(), Some(expected));
        }
        updates[0].1.rpg.recovery = 5;
        assert_eq!(
            db.settle(id, Outcome::Victory, &updates).await,
            Err(Error::Conflict)
        );
    })
    .await;
}

#[tokio::test]
async fn restart_recovers_json_reservations_and_listings_and_upgrades_the_next_save() {
    isolated(|db| async move {
        let owner = "a".repeat(64);
        let mut hero = character();
        assert!(hero.grant(Item::Beeswax));
        db.save(&owner, &hero).await.unwrap();
        let command = MarketCommand::ListGear {
            slot: 0,
            item: Item::Beeswax,
            price: 7,
        };
        let (listed, view) = db.market(&owner, &hero, command).await.unwrap();
        let offer = view.listings[0];
        let loot = Loot::standard(9);
        let duel = Uuid::now_v7();
        let seats = [(owner.clone(), listed.clone())];
        db.reserve_enemy_at(duel, &seats, loot).await.unwrap();

        let row = db
            .db
            .query_one_raw(db.statement(
                "SELECT snapshot,prize,loot FROM @realm.characters
             CROSS JOIN @realm.market_listings CROSS JOIN @realm.enemy_claims",
                vec![],
            ))
            .await
            .map_err(|_| ())
            .unwrap()
            .unwrap();
        assert_eq!(column::<Vec<u8>>(&row, "snapshot"), record::encode(&listed));
        assert_eq!(
            column::<Vec<u8>>(&row, "prize"),
            record::encode(&offer.prize)
        );
        assert_eq!(column::<Vec<u8>>(&row, "loot"), record::encode(&loot));

        // Simulate the same checkpoint written by a JSON-only coordinator.
        for (sql, bytes) in [
            (
                "UPDATE @realm.characters SET snapshot=$1",
                serde_json::to_vec(&listed).unwrap(),
            ),
            (
                "UPDATE @realm.market_listings SET prize=$1",
                serde_json::to_vec(&offer.prize).unwrap(),
            ),
            (
                "UPDATE @realm.enemy_claims SET loot=$1",
                serde_json::to_vec(&loot).unwrap(),
            ),
        ] {
            db.db
                .execute_raw(db.statement(sql, vec![bytes.into()]))
                .await
                .map_err(|_| ())
                .unwrap();
        }
        let fresh = Store::open(&endpoint(), &db.schema).await.unwrap();
        fresh.reserve_enemy_at(duel, &seats, loot).await.unwrap();
        assert_eq!(
            fresh.enemy_claims().await.unwrap(),
            [EnemyClaim::Fighting {
                encounter: duel,
                loot
            }]
        );
        let settled = next(&listed);
        let updates = [(owner.clone(), settled.clone())];
        fresh
            .settle(duel, Outcome::Aborted, &updates)
            .await
            .unwrap();
        let (returned, empty) = fresh
            .market(&owner, &settled, MarketCommand::Cancel(offer.id))
            .await
            .unwrap();
        assert!(returned.can_give(Item::Beeswax));
        assert!(empty.listings.is_empty());
        db.settle(duel, Outcome::Aborted, &updates).await.unwrap();
        let row = db
            .db
            .query_one_raw(db.statement("SELECT snapshot FROM @realm.characters", vec![]))
            .await
            .map_err(|_| ())
            .unwrap()
            .unwrap();
        assert_eq!(
            column::<Vec<u8>>(&row, "snapshot"),
            record::encode(&returned)
        );
    })
    .await;
}

#[tokio::test]
async fn original_json_receipt_acknowledges_only_the_exact_payout_after_erasure() {
    isolated(|db| async move {
        let player = next(&character());
        let owner = "a".repeat(64);
        let duel = Uuid::now_v7();
        let mut hash = Sha256::new();
        hash.update(b"baylee/realm/settle/v1");
        hash.update(duel.as_bytes());
        hash.update([4]);
        hash.update(owner.as_bytes());
        hash.update(Sha256::digest(serde_json::to_vec(&player).unwrap()));
        db.db
            .execute_raw(db.statement(
                "INSERT INTO @realm.encounters(id,receipt) VALUES ($1,$2)",
                vec![duel.into(), hash.finalize().to_vec().into()],
            ))
            .await
            .map_err(|_| ())
            .unwrap();
        let mut updates = [(owner.clone(), player)];
        db.settle(duel, Outcome::Aborted, &updates).await.unwrap();
        assert_eq!(db.load(&owner).await, Ok(None));
        assert_eq!(
            db.settle(duel, Outcome::Victory, &updates).await,
            Err(Error::Conflict)
        );
        updates[0].1.gold += 1;
        assert_eq!(
            db.settle(duel, Outcome::Aborted, &updates).await,
            Err(Error::Conflict)
        );
    })
    .await;
}
