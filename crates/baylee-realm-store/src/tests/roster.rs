//! Authentication binds this coordinator to an owner. A public UUID is
//! insufficient to claim, overwrite or settle a different character.
use super::{
    Character, ConnectionTrait, Error, Outcome, Store, Uuid, character, endpoint, isolated, next,
};
use baylee_world_protocol::{HERO_LIMIT, Item};

fn named(name: &str) -> Character {
    Character {
        name: name.to_owned(),
        ..character()
    }
}

#[tokio::test]
async fn creation_serializes_name_collisions_and_the_last_vacant_slot() {
    isolated(|db| async move {
        let a = "a".repeat(64);
        let b = "b".repeat(64);
        assert_eq!(db.save(&a, &named("Bad\nname")).await, Err(Error::Invalid));
        let one = named("Éva");
        let two = named("éva");
        let winner = match tokio::join!(db.save(&a, &one), db.save(&a, &two)) {
            (Ok(()), Err(Error::Conflict)) => one,
            (Err(Error::Conflict), Ok(())) => two,
            other => panic!("expected exactly one creation, got {other:?}"),
        };
        assert_eq!(db.save(&b, &winner).await, Err(Error::Conflict));
        let namesake = named(&winner.name);
        db.save(&b, &namesake).await.unwrap();
        let mut roster = vec![winner];
        for n in 2..HERO_LIMIT {
            let c = named(&format!("Hero {n}"));
            db.save(&a, &c).await.unwrap();
            roster.push(c);
        }
        let left = named("West");
        let right = named("East");
        roster.push(
            match tokio::join!(db.save(&a, &left), db.save(&a, &right)) {
                (Ok(()), Err(Error::Conflict)) => left,
                (Err(Error::Conflict), Ok(())) => right,
                other => panic!("expected exactly one last slot, got {other:?}"),
            },
        );
        assert_eq!(db.roster(&a).await, Ok(roster));
        assert_eq!(db.load(&a).await, Err(Error::Conflict));
        assert_eq!(db.roster(&b).await, Ok(vec![namesake]));
    })
    .await;
}

#[tokio::test]
async fn reservations_and_payouts_are_bound_to_the_owners_selected_character() {
    isolated(|db| async move {
        let a = "a".repeat(64);
        let b = "b".repeat(64);
        let first = named("North");
        let second = named("South");
        let other = named("North");
        db.save(&a, &first).await.unwrap();
        db.save(&a, &second).await.unwrap();
        db.save(&b, &other).await.unwrap();
        let duel = Uuid::now_v7();
        assert_eq!(
            db.reserve(duel, std::slice::from_ref(&a)).await,
            Err(Error::Conflict)
        );
        assert_eq!(
            db.reserve_at(duel, &[(a.clone(), other.clone())]).await,
            Err(Error::Conflict)
        );
        let seats = [(a.clone(), second.clone())];
        db.reserve_at(duel, &seats).await.unwrap();
        let resumed = Store::open(&endpoint(), &db.schema).await.unwrap();
        resumed.reserve_at(duel, &seats).await.unwrap();
        assert_eq!(resumed.reserved(&a, duel).await, Ok(Some(second.clone())));
        assert_eq!(resumed.reserved(&b, duel).await, Ok(None));
        for id in [duel, Uuid::now_v7()] {
            assert_eq!(
                db.reserve_at(id, &[(a.clone(), first.clone())]).await,
                Err(Error::Conflict)
            );
        }
        assert_eq!(db.erase(&a).await, Err(Error::Conflict));
        assert_eq!(db.save(&a, &named("West")).await, Err(Error::Conflict));
        assert_eq!(
            db.settle(duel, Outcome::Aborted, &[(a.clone(), next(&first))])
                .await,
            Err(Error::Conflict)
        );
        db.settle(duel, Outcome::Aborted, &[(a.clone(), next(&second))])
            .await
            .unwrap();
        assert_eq!(db.roster(&a).await, Ok(vec![first, next(&second)]));
        db.erase(&a).await.unwrap();
        assert!(db.roster(&a).await.unwrap().is_empty());
        assert_eq!(db.roster(&b).await, Ok(vec![other]));
    })
    .await;
}

#[tokio::test]
async fn trade_advances_only_the_two_selected_characters() {
    isolated(|db| async move {
        let a = "a".repeat(64);
        let b = "b".repeat(64);
        let sibling = named("Stay");
        let mut left = named("Trade");
        let mut right = named("Trade");
        left.inventory.push(Item::Boots);
        right.inventory.push(Item::Charm);
        db.save(&a, &sibling).await.unwrap();
        db.save(&a, &left).await.unwrap();
        db.save(&b, &right).await.unwrap();
        assert_eq!(
            db.exchange((&a, &right), (&b, &left), Item::Charm, Item::Boots)
                .await,
            Err(Error::Conflict)
        );
        let (after_left, after_right) = db
            .exchange((&a, &left), (&b, &right), Item::Boots, Item::Charm)
            .await
            .unwrap();
        assert_eq!(db.roster(&a).await, Ok(vec![sibling, after_left]));
        assert_eq!(db.roster(&b).await, Ok(vec![after_right]));
    })
    .await;
}

#[tokio::test]
async fn migration_preserves_a_legacy_snapshot_even_during_an_encounter() {
    isolated(|db| async move {
        // Recreate version one in this test's private schema, leaving the
        // original digest installed. Seed an old snapshot with no name field.
        let reset = "DROP TABLE @realm.market_listings, @realm.market_purses;
                     DROP TABLE @realm.guild_members, @realm.guilds;
                     DROP TABLE @realm.enemy_claims, @realm.characters, @realm.encounters;
                     DELETE FROM @realm.schema_version WHERE version>1;";
        db.db
            .execute_unprepared(&db.sql(reset))
            .await
            .map_err(|_| ())
            .unwrap();
        db.db
            .execute_unprepared(&db.sql(include_str!("../schema.sql")))
            .await
            .map_err(|_| ())
            .unwrap();
        let owner = "a".repeat(64);
        let duel = Uuid::now_v7();
        let old = next(&named(""));
        let bytes = serde_json::to_vec(&old).unwrap();
        assert!(
            serde_json::from_slice::<serde_json::Value>(&bytes)
                .unwrap()
                .get("name")
                .is_none()
        );
        db.db
            .execute_raw(db.statement(
                "INSERT INTO @realm.encounters(id,members) VALUES ($1,$2)",
                vec![duel.into(), vec![owner.clone()].into()],
            ))
            .await
            .map_err(|_| ())
            .unwrap();
        db.db
            .execute_raw(db.statement(
                "INSERT INTO @realm.characters(owner,id,revision,snapshot,reserved_by)
             VALUES ($1,$2,2,$3,$4)",
                vec![
                    owner.clone().into(),
                    old.id.into(),
                    bytes.into(),
                    duel.into(),
                ],
            ))
            .await
            .map_err(|_| ())
            .unwrap();
        let restarted = Store::open(&endpoint(), &db.schema).await.unwrap();
        assert_eq!(
            restarted.reserved(&owner, duel).await,
            Ok(Some(old.clone()))
        );
        restarted
            .settle(duel, Outcome::Aborted, &[(owner.clone(), next(&old))])
            .await
            .unwrap();
        let new = named("River");
        restarted.save(&owner, &new).await.unwrap();
        assert_eq!(restarted.roster(&owner).await, Ok(vec![next(&old), new]));
    })
    .await;
}
