use super::{Error, character, isolated};
use baylee_world_protocol::{discount, trader_price};

#[tokio::test]
async fn membership_survives_reload_and_follows_the_oldest_remaining_hero() {
    isolated(|db| async move {
        let a = "a".repeat(64);
        let b = "b".repeat(64);
        let founder = character();
        let other = character();
        db.save(&a, &founder).await.unwrap();
        db.save(&b, &other).await.unwrap();
        assert_eq!(
            db.found_guild(&a, other.id, "Rin", "Violet").await,
            Err(Error::Conflict)
        );
        let id = db
            .found_guild(&a, founder.id, "Sol", "Violet")
            .await
            .unwrap();
        assert_eq!(
            db.found_guild(&b, other.id, "Rin", "VIOLET").await,
            Err(Error::Conflict)
        );
        assert_eq!(
            db.join_guild(&b, other.id, "Rin", id, other.id).await,
            Err(Error::Conflict)
        );
        db.join_guild(&b, other.id, "Rin", id, founder.id)
            .await
            .unwrap();
        assert_eq!(db.guild(&a, other.id).await.unwrap(), None);
        let reloaded = super::Store::open(&super::endpoint(), &db.schema)
            .await
            .unwrap();
        let roster = reloaded.guild(&b, other.id).await.unwrap().unwrap();
        assert_eq!(roster.members.len(), 2);
        assert_eq!(roster.members[0].id, founder.id);
        reloaded.db.close().await.map_err(|_| ()).unwrap();
        db.erase(&a).await.unwrap();
        let roster = db.guild(&b, other.id).await.unwrap().unwrap();
        assert_eq!(roster.members.len(), 1);
        assert_eq!(roster.members[0].id, other.id);
        db.leave_guild(&b, other.id, id).await.unwrap();
        let fresh = db.found_guild(&b, other.id, "Rin", "Violet").await.unwrap();
        assert_ne!(id, fresh);
        assert_eq!(db.leave_guild(&b, other.id, id).await, Err(Error::Conflict));
        db.erase(&b).await.unwrap();
        db.save(&a, &founder).await.unwrap();
        db.found_guild(&a, founder.id, "Sol", "Violet")
            .await
            .unwrap();
    })
    .await;
}

#[test]
fn merchants_combine_reputation_and_charisma_and_charge_at_least_one_gold() {
    let mut hero = character();
    assert_eq!(trader_price(&hero, 32), 32);
    assert_eq!(trader_price(&hero, 100), 99);
    hero.completed = (1..=5).collect();
    assert_eq!(discount(&hero), 6);
    hero.victories = 2;
    assert_eq!(trader_price(&hero, 32), 29);
    hero.completed = (1..=15).collect();
    hero.victories = u32::MAX;
    assert_eq!(discount(&hero), 18);
    assert_eq!(trader_price(&hero, 1), 1);
    assert_eq!(trader_price(&hero, u16::MAX), 53083);
}

#[tokio::test]
async fn only_one_invitation_can_take_the_last_place_and_battle_freezes_membership() {
    use baylee_world_protocol::GUILD_LIMIT;
    isolated(|db| async move {
        let owner = "a".repeat(64);
        let keeper = character();
        db.save(&owner, &keeper).await.unwrap();
        let id = db
            .found_guild(&owner, keeper.id, "Sol", "Rangers")
            .await
            .unwrap();
        for index in 2..GUILD_LIMIT {
            let other = format!("{index:064x}");
            let hero = character();
            db.save(&other, &hero).await.unwrap();
            db.join_guild(&other, hero.id, "Rin", id, keeper.id)
                .await
                .unwrap();
        }
        let left = "b".repeat(64);
        let right = "c".repeat(64);
        let (one, two) = (character(), character());
        db.save(&left, &one).await.unwrap();
        db.save(&right, &two).await.unwrap();
        let results = tokio::join!(
            db.join_guild(&left, one.id, "Mira", id, keeper.id),
            db.join_guild(&right, two.id, "Juna", id, keeper.id),
        );
        assert!(matches!(
            results,
            (Ok(()), Err(Error::Capacity)) | (Err(Error::Capacity), Ok(()))
        ));
        db.reserve(uuid::Uuid::now_v7(), std::slice::from_ref(&owner))
            .await
            .unwrap();
        assert_eq!(
            db.leave_guild(&owner, keeper.id, id).await,
            Err(Error::Conflict)
        );
        let roster = db.guild(&owner, keeper.id).await.unwrap().unwrap();
        assert_eq!(roster.members.len(), GUILD_LIMIT);
        assert_eq!(roster.members[0].id, keeper.id);
    })
    .await;
}
